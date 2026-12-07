//! Troca automática de rota Proton quando o servidor para de responder.
//!
//! Diferente do watchdog antigo, este monitor não usa TCP/HTTP/geolocalização:
//! a única prova aceita é o próprio WireGuard (handshake/keepalive no log do
//! `wiresock-client`) e o processo do túnel. Uma rota só é trocada depois de
//! falhas consecutivas, e a troca só é aceita quando a rota nova responde ao
//! handshake. O Discord não é fechado em nenhum momento.

use std::collections::HashSet;
use std::fs;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use chrono::Local;
use tauri::{AppHandle, Manager};

use crate::commands::{push_log, set_status, AppState};
use crate::models::{ProtonServerCandidate, RouteMode, RouteOptimizationResult, TunnelStatus};
use crate::proton::probe::optimize_routes;
use crate::proton::servers::fetch_candidate_servers;
use crate::proton::wireguard::provision_wireguard_config;
use crate::storage::vault::runtime_conf_path;
use crate::wiresock::health::{
    classify_health, read_log_summary, RouteHealth, FAILOVER_HANDSHAKES_SEM_RESPOSTA,
};
use crate::wiresock::manager::{
    find_wiresock_binary, is_process_admin, is_wiresock_running, start_wiresock_tunnel,
    tunnel_log_path,
};

pub const FAILOVER_SAMPLE_INTERVAL: Duration = Duration::from_secs(3);
pub const FAILOVER_FAILURE_THRESHOLD: u32 = 4;
pub const FAILOVER_INITIAL_GRACE: Duration = Duration::from_secs(12);
pub const FAILOVER_ROUTE_READY_TIMEOUT: Duration = Duration::from_secs(20);
const FAILOVER_CANDIDATES_PER_ROUND: usize = 3;
const FAILOVER_PAUSE_AFTER_FAILURE: Duration = Duration::from_secs(120);

#[derive(Debug, Clone)]
pub struct ActiveRoute {
    pub label: String,
    pub endpoint: String,
    pub latency_ms: Option<u64>,
    pub mode: RouteMode,
    pub server_id: Option<String>,
    /// Conteúdo do .conf em uso, usado para voltar à rota anterior se nenhuma
    /// candidata responder.
    pub conf: String,
    pub started_at: String,
}

impl ActiveRoute {
    pub fn active_status(&self) -> TunnelStatus {
        TunnelStatus::Active {
            label: self.label.clone(),
            endpoint: self.endpoint.clone(),
            latency_ms: self.latency_ms,
            mode: self.mode.clone(),
            started_at: self.started_at.clone(),
        }
    }
}

pub struct FailoverHealthTracker {
    started_at: Instant,
    consecutive_failures: u32,
    failure_threshold: u32,
    initial_grace: Duration,
}

pub struct FailoverObservation {
    pub consecutive_failures: u32,
    pub trigger: bool,
    pub in_grace_period: bool,
}

impl FailoverHealthTracker {
    pub fn new(failure_threshold: u32, initial_grace: Duration) -> Self {
        let now = Instant::now();
        Self {
            started_at: now,
            consecutive_failures: 0,
            failure_threshold,
            initial_grace,
        }
    }

    pub fn reset(&mut self, now: Instant) {
        self.started_at = now;
        self.consecutive_failures = 0;
    }

    pub fn observe(&mut self, health: RouteHealth, now: Instant) -> FailoverObservation {
        let in_grace_period = now.duration_since(self.started_at) < self.initial_grace;
        if in_grace_period || health != RouteHealth::Failed {
            if health != RouteHealth::Failed {
                self.consecutive_failures = 0;
            }
        } else {
            self.consecutive_failures += 1;
        }
        FailoverObservation {
            consecutive_failures: self.consecutive_failures,
            trigger: !in_grace_period && self.consecutive_failures >= self.failure_threshold,
            in_grace_period,
        }
    }
}

pub fn spawn_watchdog(app: AppHandle, epoch: u64) {
    tokio::spawn(async move {
        run_watchdog(app, epoch).await;
    });
}

async fn run_watchdog(app: AppHandle, epoch: u64) {
    let state = app.state::<AppState>();
    let mut tracker =
        FailoverHealthTracker::new(FAILOVER_FAILURE_THRESHOLD, FAILOVER_INITIAL_GRACE);
    tracker.reset(Instant::now());
    let mut paused_until: Option<Instant> = None;
    let mut last_logged_failures = 0u32;

    loop {
        tokio::time::sleep(FAILOVER_SAMPLE_INTERVAL).await;
        if state.tunnel_epoch.load(Ordering::SeqCst) != epoch {
            return;
        }

        let route = state.active_route.read().await.clone();
        let Some(route) = route else {
            return;
        };
        if route.mode == RouteMode::ConfFile {
            return;
        }

        let settings = state.settings.read().await.clone();
        if !settings.auto_route_switch {
            continue;
        }
        if paused_until.is_some_and(|until| Instant::now() < until) {
            continue;
        }

        let log_path = state.tunnel_log.read().await.clone();
        let (process_alive, summary) = tokio::task::spawn_blocking(move || {
            let alive = is_wiresock_running();
            let summary = log_path.as_deref().map(read_log_summary);
            (alive, summary)
        })
        .await
        .unwrap_or((true, None));

        let health = classify_health(process_alive, summary.as_ref());
        let observation = tracker.observe(health, Instant::now());

        if observation.consecutive_failures > 0
            && observation.consecutive_failures != last_logged_failures
        {
            push_log(
                &app,
                "warn",
                "AutoRota",
                format!(
                    "Saúde da rota: {:?} ({}/{} amostras de falha).",
                    health,
                    observation.consecutive_failures,
                    FAILOVER_FAILURE_THRESHOLD
                ),
            );
            last_logged_failures = observation.consecutive_failures;
        } else if health != RouteHealth::Failed {
            last_logged_failures = 0;
        }

        if !observation.trigger {
            continue;
        }
        if state
            .failover_in_flight
            .swap(true, Ordering::SeqCst)
        {
            continue;
        }

        push_log(
            &app,
            "warn",
            "AutoRota",
            "Rota atual parou de responder. Trocando sem fechar o Discord...",
        );

        let outcome = attempt_failover(&app, epoch).await;
        state.failover_in_flight.store(false, Ordering::SeqCst);

        if state.tunnel_epoch.load(Ordering::SeqCst) != epoch {
            return;
        }

        match outcome {
            FailoverOutcome::Applied => {
                tracker.reset(Instant::now());
                paused_until = None;
                last_logged_failures = 0;
            }
            FailoverOutcome::Cancelled => return,
            FailoverOutcome::Exhausted => {
                tracker.reset(Instant::now());
                last_logged_failures = 0;
                paused_until = Some(Instant::now() + FAILOVER_PAUSE_AFTER_FAILURE);
                push_log(
                    &app,
                    "warn",
                    "AutoRota",
                    "Nenhuma candidata respondeu. Nova tentativa em 2 minutos.",
                );
            }
        }
    }
}

enum FailoverOutcome {
    Applied,
    Exhausted,
    Cancelled,
}

async fn attempt_failover(app: &AppHandle, epoch: u64) -> FailoverOutcome {
    let state = app.state::<AppState>();
    let Some(current) = state.active_route.read().await.clone() else {
        return FailoverOutcome::Cancelled;
    };
    if state.tunnel_epoch.load(Ordering::SeqCst) != epoch {
        return FailoverOutcome::Cancelled;
    }

    let Some(creds) = state.proton_creds.read().await.clone() else {
        push_log(
            app,
            "warn",
            "AutoRota",
            "Sem sessão Proton para buscar uma nova rota.",
        );
        return FailoverOutcome::Exhausted;
    };
    let settings = state.settings.read().await.clone();
    let Some(binary) = find_wiresock_binary(settings.custom_wiresock_path.as_deref()) else {
        push_log(
            app,
            "error",
            "AutoRota",
            "WireSock não encontrado para aplicar a nova rota.",
        );
        return FailoverOutcome::Exhausted;
    };
    let Ok(out_path) = runtime_conf_path() else {
        return FailoverOutcome::Exhausted;
    };
    let Ok(log_path) = tunnel_log_path() else {
        return FailoverOutcome::Exhausted;
    };
    let admin = is_process_admin();

    if let Some(id) = current.server_id.as_deref() {
        quarantine_route(&state, id).await;
    }

    let quarantined: HashSet<String> = state
        .quarantined_routes
        .read()
        .await
        .iter()
        .cloned()
        .collect();
    let mut pool = {
        let cached = state.last_optimization.read().await.clone();
        cached
            .as_ref()
            .map(|opt| usable_candidates(opt, &quarantined, &current.endpoint))
            .unwrap_or_default()
    };

    if pool.len() < FAILOVER_CANDIDATES_PER_ROUND {
        if state.tunnel_epoch.load(Ordering::SeqCst) != epoch {
            return FailoverOutcome::Cancelled;
        }
        let probe_epoch = state.probe_epoch.fetch_add(1, Ordering::SeqCst) + 1;
        if let Ok(candidates) = fetch_candidate_servers(&state.http, &creds).await {
            if let Some(opt) = optimize_routes(
                candidates,
                Some((&state.probe_epoch, probe_epoch)),
                |_, _, _| {},
            )
            .await
            {
                if state.tunnel_epoch.load(Ordering::SeqCst) != epoch {
                    return FailoverOutcome::Cancelled;
                }
                let extra = usable_candidates(&opt, &quarantined, &current.endpoint);
                for candidate in extra {
                    if !pool.iter().any(|existing| existing.id == candidate.id) {
                        pool.push(candidate);
                    }
                }
                *state.last_optimization.write().await = Some(opt);
            }
        }
    }

    pool.sort_by(|a, b| {
        a.rank_score
            .partial_cmp(&b.rank_score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    pool.truncate(FAILOVER_CANDIDATES_PER_ROUND);

    if pool.is_empty() {
        push_log(
            app,
            "warn",
            "AutoRota",
            "Nenhuma rota Proton alternativa disponível.",
        );
        return restore_previous_route(app, &state, &current, &binary, &out_path, &log_path, epoch)
            .await;
    }

    for candidate in pool {
        if state.tunnel_epoch.load(Ordering::SeqCst) != epoch {
            return FailoverOutcome::Cancelled;
        }

        set_status(
            app,
            &state,
            TunnelStatus::Switching {
                label: format!("Testando {} ({})...", candidate.name, candidate.exit_country),
            },
        )
        .await;

        push_log(
            app,
            "info",
            "AutoRota",
            format!(
                "Testando rota {} ({}) — {}{}.",
                candidate.name,
                candidate.exit_country,
                candidate
                    .latency_ms
                    .map(|ms| format!("{ms}ms"))
                    .unwrap_or_else(|| "latência desconhecida".into()),
                if admin { "" } else { " — confirme o UAC" }
            ),
        );

        let conf = match provision_wireguard_config(&state.http, &creds, &candidate, &settings).await
        {
            Ok(conf) => conf,
            Err(error) => {
                push_log(
                    app,
                    "warn",
                    "AutoRota",
                    format!("Proton recusou a rota {}: {error}", candidate.name),
                );
                quarantine_route(&state, &candidate.id).await;
                continue;
            }
        };

        if fs::write(&out_path, &conf).is_err() {
            push_log(
                app,
                "error",
                "AutoRota",
                "Não foi possível gravar o .conf da nova rota.",
            );
            quarantine_route(&state, &candidate.id).await;
            continue;
        }

        if let Err(error) = start_wiresock_tunnel(
            app,
            &state.tunnel_child,
            &binary,
            &out_path,
            settings.network_lock,
            &log_path,
        )
        .await
        {
            push_log(
                app,
                "warn",
                "AutoRota",
                format!("Rota {} não iniciou: {error}", candidate.name),
            );
            quarantine_route(&state, &candidate.id).await;
            continue;
        }

        if state.tunnel_epoch.load(Ordering::SeqCst) != epoch {
            let _ = crate::wiresock::manager::stop_wiresock_tunnel(
                app,
                &state.tunnel_child,
                Some(&binary),
            )
            .await;
            return FailoverOutcome::Cancelled;
        }

        match wait_for_route_ready(&state, &log_path, epoch).await {
            RouteReady::Ready => {
                let started_at = Local::now().format("%H:%M:%S").to_string();
                let next = ActiveRoute {
                    label: format!("{} ({})", candidate.name, candidate.exit_country),
                    endpoint: format!("{}:51820", candidate.entry_ip),
                    latency_ms: candidate.latency_ms,
                    mode: current.mode.clone(),
                    server_id: Some(candidate.id.clone()),
                    conf,
                    started_at,
                };

                if state.tunnel_epoch.load(Ordering::SeqCst) != epoch {
                    let _ = crate::wiresock::manager::stop_wiresock_tunnel(
                        app,
                        &state.tunnel_child,
                        Some(&binary),
                    )
                    .await;
                    return FailoverOutcome::Cancelled;
                }

                let status = next.active_status();
                *state.active_route.write().await = Some(next);
                set_status(app, &state, status).await;
                push_log(
                    app,
                    "info",
                    "AutoRota",
                    format!(
                        "Rota trocada automaticamente para {} ({}).",
                        candidate.name, candidate.exit_country
                    ),
                );
                return FailoverOutcome::Applied;
            }
            RouteReady::Failed => {
                push_log(
                    app,
                    "warn",
                    "AutoRota",
                    format!("Rota {} não respondeu ao handshake.", candidate.name),
                );
                quarantine_route(&state, &candidate.id).await;
            }
            RouteReady::Cancelled => return FailoverOutcome::Cancelled,
        }
    }

    restore_previous_route(app, &state, &current, &binary, &out_path, &log_path, epoch).await
}

async fn restore_previous_route(
    app: &AppHandle,
    state: &AppState,
    current: &ActiveRoute,
    binary: &std::path::Path,
    out_path: &std::path::Path,
    log_path: &std::path::Path,
    epoch: u64,
) -> FailoverOutcome {
    if state.tunnel_epoch.load(Ordering::SeqCst) != epoch {
        return FailoverOutcome::Cancelled;
    }

    let settings = state.settings.read().await.clone();
    let restored = if !current.conf.trim().is_empty()
        && fs::write(out_path, &current.conf).is_ok()
    {
        start_wiresock_tunnel(
            app,
            &state.tunnel_child,
            binary,
            out_path,
            settings.network_lock,
            log_path,
        )
        .await
        .is_ok()
    } else {
        false
    };

    if state.tunnel_epoch.load(Ordering::SeqCst) != epoch {
        return FailoverOutcome::Cancelled;
    }

    if restored {
        let old = current.clone();
        let status = old.active_status();
        *state.active_route.write().await = Some(old);
        set_status(app, state, status).await;
        push_log(
            app,
            "warn",
            "AutoRota",
            "Rota anterior restaurada. O Discord continua aberto.",
        );
    } else {
        *state.active_route.write().await = None;
        set_status(
            app,
            state,
            TunnelStatus::Error {
                message: "Nenhuma rota Proton respondeu. O Discord continua aberto; tente otimizar a rota."
                    .to_string(),
            },
        )
        .await;
        push_log(
            app,
            "error",
            "AutoRota",
            "Nenhuma rota respondeu e a anterior não pôde ser restaurada.",
        );
    }
    FailoverOutcome::Exhausted
}

enum RouteReady {
    Ready,
    Failed,
    Cancelled,
}

async fn wait_for_route_ready(
    state: &AppState,
    log_path: &std::path::Path,
    epoch: u64,
) -> RouteReady {
    let deadline = Instant::now() + FAILOVER_ROUTE_READY_TIMEOUT;
    while Instant::now() < deadline {
        tokio::time::sleep(Duration::from_secs(1)).await;
        if state.tunnel_epoch.load(Ordering::SeqCst) != epoch {
            return RouteReady::Cancelled;
        }

        let path = log_path.to_path_buf();
        let (alive, summary) = tokio::task::spawn_blocking(move || {
            (is_wiresock_running(), read_log_summary(&path))
        })
        .await
        .unwrap_or((false, Default::default()));

        if !alive {
            return RouteReady::Failed;
        }
        if !summary.ok {
            continue;
        }
        if summary.last_handshake_response_age_s.is_some() {
            return RouteReady::Ready;
        }
        if summary.unanswered_handshakes >= FAILOVER_HANDSHAKES_SEM_RESPOSTA {
            return RouteReady::Failed;
        }
    }
    RouteReady::Failed
}

async fn quarantine_route(state: &AppState, id: &str) {
    if id.trim().is_empty() {
        return;
    }
    let mut quarantine = state.quarantined_routes.write().await;
    if !quarantine.iter().any(|existing| existing == id) {
        quarantine.push(id.to_string());
    }
    if quarantine.len() > 32 {
        let excess = quarantine.len() - 32;
        quarantine.drain(0..excess);
    }
}

fn usable_candidates(
    opt: &RouteOptimizationResult,
    quarantined: &HashSet<String>,
    current_endpoint: &str,
) -> Vec<ProtonServerCandidate> {
    let mut seen = HashSet::new();
    opt.candidates
        .iter()
        .filter(|candidate| !quarantined.contains(&candidate.id))
        .filter(|candidate| format!("{}:51820", candidate.entry_ip) != current_endpoint)
        .filter(|candidate| !candidate.entry_ip.trim().is_empty())
        .filter(|candidate| !candidate.x25519_public_key.trim().is_empty())
        .filter(|candidate| seen.insert(candidate.id.clone()))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{ProtonServerCandidate, RouteOptimizationResult};

    fn server(id: &str, endpoint: &str, rank: f64) -> ProtonServerCandidate {
        ProtonServerCandidate {
            id: id.into(),
            name: id.to_ascii_uppercase(),
            entry_country: "BR".into(),
            exit_country: "BR".into(),
            city: None,
            tier: 0,
            load: 10,
            score: 1.0,
            entry_ip: endpoint.into(),
            exit_ip: endpoint.into(),
            x25519_public_key: "chave".into(),
            latency_ms: Some(20),
            rank_score: rank,
            features: 0,
        }
    }

    #[test]
    fn tracker_needs_threshold_after_grace() {
        let start = Instant::now();
        let mut tracker =
            FailoverHealthTracker::new(FAILOVER_FAILURE_THRESHOLD, FAILOVER_INITIAL_GRACE);
        tracker.reset(start);

        let in_grace = tracker.observe(RouteHealth::Failed, start + Duration::from_secs(2));
        assert!(!in_grace.trigger);

        let mut last = in_grace;
        for sample in 0..FAILOVER_FAILURE_THRESHOLD {
            last = tracker.observe(
                RouteHealth::Failed,
                start + FAILOVER_INITIAL_GRACE + Duration::from_secs(sample as u64),
            );
        }
        assert!(last.trigger);
        assert_eq!(last.consecutive_failures, FAILOVER_FAILURE_THRESHOLD);

        let reset = tracker.observe(
            RouteHealth::Healthy,
            start + FAILOVER_INITIAL_GRACE + Duration::from_secs(10),
        );
        assert!(!reset.trigger);
        assert_eq!(reset.consecutive_failures, 0);
    }

    #[test]
    fn candidates_skip_current_quarantined_and_duplicates() {
        let servers = vec![
            server("a", "1.1.1.1", 10.0),
            server("b", "2.2.2.2", 20.0),
            server("b", "2.2.2.2", 20.0),
            server("c", "3.3.3.3", 30.0),
        ];
        let opt = RouteOptimizationResult {
            best_server: servers[0].clone(),
            candidates: servers,
            probed_count: 4,
            total_available: 4,
            duration_ms: 1,
        };
        let quarantine = HashSet::from(["c".to_string()]);
        let picked = usable_candidates(&opt, &quarantine, "1.1.1.1:51820");
        assert_eq!(picked.len(), 1);
        assert_eq!(picked[0].id, "b");
    }
}

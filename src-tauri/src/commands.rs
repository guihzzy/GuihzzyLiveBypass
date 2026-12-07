use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

use chrono::Local;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State, Url, WebviewUrl, WebviewWindowBuilder};
use tokio::sync::RwLock;

use crate::auto_route::{self, ActiveRoute};
use crate::discord::detector::{
    detect_discord, relaunch_discord_variants, stop_running_discord,
};
use crate::error::AppError;
use crate::models::{
    AppSettings, ConfInspection, DiscordDetection, LogEntry, ProtonLoginOutcome,
    ProtonServerCandidate, ProtonSessionInfo, RouteMode, RouteOptimizationResult, TunnelStatus,
    WireSockStatus,
};
use crate::proton::auth::{
    build_http_client, login_proton, refresh_session, verify_two_factor, PendingTwoFactor,
};
use crate::proton::probe::optimize_routes;
use crate::proton::servers::fetch_candidate_servers;
use crate::proton::wireguard::provision_wireguard_config;
use crate::storage::autostart::apply_windows_autostart;
use crate::storage::vault::{
    clear_proton_session, load_proton_session, load_settings, runtime_conf_path,
    save_proton_session, save_settings, StoredProtonCredentials,
};
use crate::wiresock::config::{inject_discord_split_tunnel, inspect_conf};
use crate::wiresock::manager::{
    find_wiresock_binary, get_wiresock_status, install_wiresock_winget, start_wiresock_tunnel,
    stop_wiresock_tunnel, tunnel_log_path, SharedTunnelChild,
};
use crate::wiresock::panic::restore_internet;

pub struct AppState {
    pub http: reqwest::Client,
    pub settings: RwLock<AppSettings>,
    pub proton_creds: RwLock<Option<StoredProtonCredentials>>,
    pub proton_session: RwLock<Option<ProtonSessionInfo>>,
    pub pending_2fa: RwLock<Option<PendingTwoFactor>>,
    pub last_optimization: RwLock<Option<RouteOptimizationResult>>,
    pub tunnel_status: RwLock<TunnelStatus>,
    pub tunnel_child: SharedTunnelChild,
    pub tunnel_epoch: AtomicU64,
    pub probe_epoch: AtomicU64,
    /// Rota ativa no momento; o monitor de failover só age com isto preenchido.
    pub active_route: RwLock<Option<ActiveRoute>>,
    /// Log do `wiresock-client` da sessão atual (fonte da saúde do túnel).
    pub tunnel_log: RwLock<Option<PathBuf>>,
    pub failover_in_flight: AtomicBool,
    /// Rotas que já falharam nesta sessão e não devem ser testadas de novo.
    pub quarantined_routes: RwLock<Vec<String>>,
}

impl AppState {
    pub fn init() -> Result<Self, AppError> {
        let http = build_http_client()?;
        let settings = load_settings().unwrap_or_default();
        let saved_creds = load_proton_session().ok().flatten();
        let initial_session = saved_creds.as_ref().map(|c| ProtonSessionInfo {
            authenticated: true,
            username: c.username.clone(),
            tier: c.tier,
            plan_name: crate::proton::auth::tier_label(c.tier, None),
        });

        Ok(Self {
            http,
            settings: RwLock::new(settings),
            proton_creds: RwLock::new(saved_creds),
            proton_session: RwLock::new(initial_session),
            pending_2fa: RwLock::new(None),
            last_optimization: RwLock::new(None),
            tunnel_status: RwLock::new(TunnelStatus::Idle),
            tunnel_child: Arc::new(tokio::sync::Mutex::new(None)),
            tunnel_epoch: AtomicU64::new(0),
            probe_epoch: AtomicU64::new(0),
            active_route: RwLock::new(None),
            tunnel_log: RwLock::new(None),
            failover_in_flight: AtomicBool::new(false),
            quarantined_routes: RwLock::new(Vec::new()),
        })
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BootstrapPayload {
    pub status: TunnelStatus,
    pub session: Option<ProtonSessionInfo>,
    pub settings: AppSettings,
    pub wiresock: WireSockStatus,
    pub discord: DiscordDetection,
    pub optimization: Option<RouteOptimizationResult>,
    pub conf_inspection: Option<ConfInspection>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemSnapshot {
    pub wiresock: WireSockStatus,
    pub discord: DiscordDetection,
    pub status: TunnelStatus,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ProbeProgressEvent {
    tested: usize,
    total: usize,
    server: Option<ProtonServerCandidate>,
}

pub(crate) fn push_log(app: &AppHandle, level: &str, source: &str, message: impl Into<String>) {
    let entry = LogEntry {
        timestamp: Local::now().format("%H:%M:%S").to_string(),
        level: level.to_string(),
        source: source.to_string(),
        message: message.into(),
    };
    let _ = app.emit("tunnel-log", entry);
}

pub(crate) async fn set_status(app: &AppHandle, state: &AppState, status: TunnelStatus) {
    {
        let mut guard = state.tunnel_status.write().await;
        *guard = status.clone();
    }
    let _ = app.emit("tunnel-status", status);
}

#[tauri::command]
pub async fn get_bootstrap_state(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<BootstrapPayload, String> {
    let settings = state.settings.read().await.clone();
    let wiresock = get_wiresock_status(&settings);
    let discord = detect_discord();

    // Try refreshing saved session silently if available
    let stored = state.proton_creds.read().await.clone();
    if let Some(creds) = stored {
        match refresh_session(&state.http, &creds).await {
            Ok((updated, session)) => {
                let _ = save_proton_session(&updated);
                *state.proton_creds.write().await = Some(updated);
                *state.proton_session.write().await = Some(session);
                push_log(&app, "info", "Proton", "Sessão Proton restaurada com sucesso.");
            }
            Err(err) => {
                push_log(
                    &app,
                    "warn",
                    "Proton",
                    format!("Sessão salva não pôde ser renovada automaticamente: {err}"),
                );
            }
        }
    }

    let conf_inspection = settings
        .saved_conf_path
        .as_deref()
        .and_then(|p| inspect_conf(Path::new(p), &settings).ok());

    let session = state.proton_session.read().await.clone();
    let status = state.tunnel_status.read().await.clone();
    let optimization = state.last_optimization.read().await.clone();

    Ok(BootstrapPayload {
        status,
        session,
        settings,
        wiresock,
        discord,
        optimization,
        conf_inspection,
    })
}

#[tauri::command]
pub async fn proton_login(
    app: AppHandle,
    state: State<'_, AppState>,
    username: String,
    password: String,
    hv_token: Option<String>,
    hv_type: Option<String>,
) -> Result<ProtonLoginOutcome, String> {
    push_log(
        &app,
        "info",
        "Proton",
        format!("Autenticando via SRP-6a para '{}'...", username.trim()),
    );

    let (outcome, pending_opt, stored_opt) = login_proton(
        &state.http,
        &username,
        &password,
        hv_token.as_deref(),
        hv_type.as_deref(),
    )
    .await
    .map_err(|e| {
        push_log(&app, "error", "Proton", e.to_string());
        e.to_string()
    })?;

    if let Some(pending) = pending_opt {
        *state.pending_2fa.write().await = Some(pending);
        push_log(
            &app,
            "info",
            "Proton",
            "Conta exige código 2FA para concluir login.",
        );
    }

    if let Some(stored) = stored_opt {
        save_proton_session(&stored).map_err(|e| e.to_string())?;
        *state.proton_creds.write().await = Some(stored);
    }

    match &outcome {
        ProtonLoginOutcome::Authenticated { session } => {
            *state.proton_session.write().await = Some(session.clone());
            *state.pending_2fa.write().await = None;
            push_log(
                &app,
                "info",
                "Proton",
                format!("Conectado como {} ({}).", session.username, session.plan_name),
            );
        }
        ProtonLoginOutcome::RequiresHumanVerification { .. } => {
            push_log(
                &app,
                "warn",
                "Proton",
                "Proton solicitou verificação humana (CAPTCHA 9001). Complete na janela exibida ou use um arquivo .conf.",
            );
        }
        ProtonLoginOutcome::RequiresTwoFactor { .. } => {}
    }

    Ok(outcome)
}

#[tauri::command]
pub async fn open_proton_captcha_window(
    app: AppHandle,
    url: String,
    challenge_token: String,
) -> Result<(), String> {
    if let Some(existing) = app.get_webview_window("proton-captcha") {
        let _ = existing.close();
    }

    let parsed = Url::parse(&url).map_err(|e| format!("URL de verificação inválida: {e}"))?;
    let host_ok = parsed
        .host_str()
        .is_some_and(|h| h == "proton.me" || h.ends_with(".proton.me"));
    if parsed.scheme() != "https" || !host_ok {
        return Err("URL de CAPTCHA fora do domínio oficial Proton.".to_string());
    }

    let init_script = r#"
      window.addEventListener("message", function (event) {
        try {
          var d = event.data;
          if (!d) return;
          if ((d.type === "pm_captcha" || d.type === "proton_captcha") && typeof d.token === "string" && d.token.length > 0) {
            window.location.href = "https://gh-hv.local/?token=" + encodeURIComponent(d.token);
          } else if (d.type === "HUMAN_VERIFICATION_SUCCESS" && d.payload && typeof d.payload.token === "string") {
            window.location.href = "https://gh-hv.local/?token=" + encodeURIComponent(d.payload.token);
          }
        } catch (_) {}
      });
    "#;

    let app_handle = app.clone();
    let expected_prefix = if challenge_token.is_empty() {
        String::new()
    } else {
        format!("{challenge_token}:")
    };

    WebviewWindowBuilder::new(&app, "proton-captcha", WebviewUrl::External(parsed))
        .title("Verificação Proton — GuihzzyLiveBypass")
        .inner_size(460.0, 560.0)
        .resizable(false)
        .center()
        .initialization_script(init_script)
        .on_navigation(move |nav_url| {
            if nav_url.host_str() == Some("gh-hv.local") {
                if let Some((_, tok)) = nav_url.query_pairs().find(|(k, _)| k == "token") {
                    let token_str = tok.to_string();
                    if expected_prefix.is_empty() || token_str.starts_with(&expected_prefix) {
                        let _ = app_handle.emit("proton-captcha-solved", token_str);
                        if let Some(win) = app_handle.get_webview_window("proton-captcha") {
                            let _ = win.close();
                        }
                    }
                }
                return false;
            }
            true
        })
        .build()
        .map_err(|e| format!("Não foi possível abrir janela de CAPTCHA: {e}"))?;

    Ok(())
}

#[tauri::command]
pub async fn proton_submit_2fa(
    app: AppHandle,
    state: State<'_, AppState>,
    code: String,
) -> Result<ProtonSessionInfo, String> {
    let pending = state
        .pending_2fa
        .read()
        .await
        .clone()
        .ok_or_else(|| "Nenhuma autenticação 2FA pendente.".to_string())?;

    let (session, stored) = verify_two_factor(&state.http, &pending, &code)
        .await
        .map_err(|e| {
            push_log(&app, "error", "Proton", e.to_string());
            e.to_string()
        })?;

    save_proton_session(&stored).map_err(|e| e.to_string())?;
    *state.proton_creds.write().await = Some(stored);
    *state.proton_session.write().await = Some(session.clone());
    *state.pending_2fa.write().await = None;

    push_log(
        &app,
        "info",
        "Proton",
        format!("2FA validado. Sessão ativa ({}).", session.plan_name),
    );
    Ok(session)
}

#[tauri::command]
pub async fn proton_logout(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    clear_proton_session().map_err(|e| e.to_string())?;
    *state.proton_creds.write().await = None;
    *state.proton_session.write().await = None;
    *state.pending_2fa.write().await = None;
    *state.last_optimization.write().await = None;
    push_log(&app, "info", "Proton", "Sessão Proton desconectada e removida do cofre.");
    Ok(())
}

#[tauri::command]
pub async fn refresh_proton_plan(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<ProtonSessionInfo, String> {
    let mut creds = state
        .proton_creds
        .read()
        .await
        .clone()
        .ok_or_else(|| "Nenhuma conta Proton conectada.".to_string())?;

    let (tier, plan_name) =
        crate::proton::auth::fetch_vpn_tier(&state.http, &creds.uid, &creds.access_token)
            .await
            .map_err(|e| e.to_string())?;

    creds.tier = tier;
    let _ = save_proton_session(&creds);
    *state.proton_creds.write().await = Some(creds.clone());

    let updated = ProtonSessionInfo {
        authenticated: true,
        username: creds.username,
        tier,
        plan_name,
    };
    *state.proton_session.write().await = Some(updated.clone());
    push_log(
        &app,
        "info",
        "Proton",
        format!("Plano atualizado: {}.", updated.plan_name),
    );
    Ok(updated)
}

#[tauri::command]
pub async fn optimize_proton_routes(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<RouteOptimizationResult, String> {
    let creds = state
        .proton_creds
        .read()
        .await
        .clone()
        .ok_or_else(|| "Conecte sua conta Proton antes de buscar rotas.".to_string())?;

    push_log(
        &app,
        "info",
        "Optimizer",
        "Consultando lista de servidores lógicos no Proton VPN...",
    );

    let candidates = fetch_candidate_servers(&state.http, &creds)
        .await
        .map_err(|e| {
            push_log(&app, "error", "Optimizer", e.to_string());
            e.to_string()
        })?;

    let epoch = state.probe_epoch.fetch_add(1, Ordering::SeqCst) + 1;
    let total = candidates.len();
    push_log(
        &app,
        "info",
        "Optimizer",
        format!("{total} servidores elegíveis encontrados. Medindo latência em paralelo..."),
    );

    let app_clone = app.clone();
    let result = optimize_routes(
        candidates,
        Some((&state.probe_epoch, epoch)),
        move |tested, total_probe, server| {
            let _ = app_clone.emit(
                "probe-progress",
                ProbeProgressEvent {
                    tested,
                    total: total_probe,
                    server: Some(server.clone()),
                },
            );
        },
    )
    .await
    .ok_or_else(|| "Otimização cancelada ou nenhum servidor disponível.".to_string())?;

    push_log(
        &app,
        "info",
        "Optimizer",
        format!(
            "Melhor rota: {} ({}) — {} | Carga {}% (avaliado em {}ms)",
            result.best_server.name,
            result.best_server.exit_country,
            result
                .best_server
                .latency_ms
                .map(|m| format!("{m}ms"))
                .unwrap_or_else(|| "sem resposta TCP".into()),
            result.best_server.load,
            result.duration_ms
        ),
    );

    *state.last_optimization.write().await = Some(result.clone());
    Ok(result)
}

#[tauri::command]
pub async fn cancel_route_optimization(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    state.probe_epoch.fetch_add(1, Ordering::SeqCst);
    push_log(&app, "warn", "Optimizer", "Teste de rotas cancelado pelo usuário.");
    Ok(())
}

#[tauri::command]
pub async fn inspect_conf_file(
    app: AppHandle,
    state: State<'_, AppState>,
    path: String,
) -> Result<ConfInspection, String> {
    let mut settings = state.settings.read().await.clone();
    let inspection = inspect_conf(Path::new(&path), &settings).map_err(|e| e.to_string())?;

    settings.saved_conf_path = Some(path.clone());
    save_settings(&settings).map_err(|e| e.to_string())?;
    *state.settings.write().await = settings;

    push_log(
        &app,
        "info",
        "Config",
        format!(
            "Arquivo .conf '{}' carregado (Endpoint: {}).",
            inspection.file_name, inspection.endpoint
        ),
    );
    Ok(inspection)
}

#[tauri::command]
pub async fn clear_conf_file(state: State<'_, AppState>) -> Result<(), String> {
    let mut settings = state.settings.write().await;
    settings.saved_conf_path = None;
    save_settings(&settings).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn start_bypass(
    app: AppHandle,
    state: State<'_, AppState>,
    mode: RouteMode,
    server_id: Option<String>,
    conf_path: Option<String>,
) -> Result<TunnelStatus, String> {
    // Nova época antes de qualquer await: invalida monitor antigo e qualquer
    // troca de rota em andamento.
    let epoch = state.tunnel_epoch.fetch_add(1, Ordering::SeqCst) + 1;
    *state.active_route.write().await = None;
    *state.tunnel_log.write().await = None;
    *state.quarantined_routes.write().await = Vec::new();
    state.failover_in_flight.store(false, Ordering::SeqCst);

    let settings = state.settings.read().await.clone();
    let binary = find_wiresock_binary(settings.custom_wiresock_path.as_deref())
        .ok_or_else(|| AppError::WireSockNotFound.to_string())?;

    set_status(
        &app,
        &state,
        TunnelStatus::Connecting {
            label: "Preparando rota WireSock...".to_string(),
        },
    )
    .await;

    let (final_conf, label, endpoint, latency_ms, active_server_id) = match mode {
        RouteMode::ConfFile => {
            let target = conf_path
                .or_else(|| settings.saved_conf_path.clone())
                .ok_or_else(|| "Selecione um arquivo .conf primeiro.".to_string())?;

            let info = inspect_conf(Path::new(&target), &settings).map_err(|e| e.to_string())?;
            let raw = fs::read_to_string(&target).map_err(|e| e.to_string())?;
            let injected =
                inject_discord_split_tunnel(&raw, &settings).map_err(|e| e.to_string())?;

            (injected, info.file_name, info.endpoint, None, None)
        }
        RouteMode::ProtonAuto | RouteMode::ProtonManual => {
            let creds = state
                .proton_creds
                .read()
                .await
                .clone()
                .ok_or_else(|| "Conecte sua conta Proton para iniciar.".to_string())?;

            let optimization = if let Some(cached) = state.last_optimization.read().await.clone() {
                cached
            } else {
                set_status(
                    &app,
                    &state,
                    TunnelStatus::Probing {
                        tested: 0,
                        total: 1,
                    },
                )
                .await;
                let candidates = fetch_candidate_servers(&state.http, &creds)
                    .await
                    .map_err(|e| e.to_string())?;
                let app_clone = app.clone();
                let res = optimize_routes(candidates, None, move |tested, total, server| {
                    let _ = app_clone.emit(
                        "probe-progress",
                        ProbeProgressEvent {
                            tested,
                            total,
                            server: Some(server.clone()),
                        },
                    );
                })
                .await
                .ok_or_else(|| "Nenhum servidor Proton disponível.".to_string())?;
                *state.last_optimization.write().await = Some(res.clone());
                res
            };

            let chosen = if matches!(mode, RouteMode::ProtonManual) {
                if let Some(ref target_id) = server_id {
                    optimization
                        .candidates
                        .iter()
                        .find(|s| &s.id == target_id)
                        .cloned()
                        .unwrap_or_else(|| optimization.best_server.clone())
                } else {
                    optimization.best_server.clone()
                }
            } else {
                optimization.best_server.clone()
            };

            set_status(
                &app,
                &state,
                TunnelStatus::Connecting {
                    label: format!("Registrando chave em {}...", chosen.name),
                },
            )
            .await;

            let conf = provision_wireguard_config(&state.http, &creds, &chosen, &settings)
                .await
                .map_err(|e| e.to_string())?;

            let endpoint = format!("{}:51820", chosen.entry_ip);
            let label = format!("{} ({})", chosen.name, chosen.exit_country);
            (
                conf,
                label,
                endpoint,
                chosen.latency_ms,
                Some(chosen.id.clone()),
            )
        }
    };

    let out_path = runtime_conf_path().map_err(|e| e.to_string())?;
    fs::write(&out_path, &final_conf).map_err(|e| e.to_string())?;

    // O log nasce truncado a cada ativação; qualquer handshake lido dali é
    // necessariamente da rota que acabou de subir.
    let log_path = tunnel_log_path().map_err(|e| e.to_string())?;
    let _ = fs::remove_file(&log_path);
    *state.tunnel_log.write().await = Some(log_path.clone());

    let stopped_discord = tokio::task::spawn_blocking({
        let allowed = settings.allowed_apps.clone();
        move || stop_running_discord(&allowed)
    })
    .await
    .unwrap_or_default();

    if !stopped_discord.is_empty() {
        push_log(
            &app,
            "info",
            "Discord",
            format!(
                "Fechando {} para reiniciar já dentro do túnel WireSock...",
                stopped_discord.join(", ")
            ),
        );
    }

    if let Err(err) = start_wiresock_tunnel(
        &app,
        &state.tunnel_child,
        &binary,
        &out_path,
        settings.network_lock,
        &log_path,
    )
    .await
    {
        if !stopped_discord.is_empty() {
            let _ = tokio::task::spawn_blocking(move || relaunch_discord_variants(&stopped_discord)).await;
        }
        let msg = err.to_string();
        set_status(
            &app,
            &state,
            TunnelStatus::Error {
                message: msg.clone(),
            },
        )
        .await;
        return Err(msg);
    }

    // Wait 2.0s settle window (matching GoLiveBypass TUNNEL_STARTUP_SETTLE_MS) so
    // WireSock's WFP filter is ready before launching Discord directly.
    tokio::time::sleep(std::time::Duration::from_millis(2000)).await;
    let launch_targets = if stopped_discord.is_empty() {
        vec!["Discord".to_string()]
    } else {
        stopped_discord
    };
    let relaunched = tokio::task::spawn_blocking(move || {
        relaunch_discord_variants(&launch_targets)
    })
    .await
    .unwrap_or_default();
    if !relaunched.is_empty() {
        push_log(
            &app,
            "info",
            "Discord",
            format!(
                "{} aberto dentro do túnel WireSock.",
                relaunched.join(", ")
            ),
        );
    } else {
        push_log(
            &app,
            "warn",
            "Discord",
            "Túnel ativo, mas não foi possível reabrir o Discord automaticamente. Abra o Discord manualmente.",
        );
    }

    // O usuário pode ter clicado em parar durante o UAC/settle. Nesse caso não
    // anunciamos uma rota ativa nem deixamos um túnel órfão.
    if state.tunnel_epoch.load(Ordering::SeqCst) != epoch {
        let _ = stop_wiresock_tunnel(&app, &state.tunnel_child, Some(&binary)).await;
        set_status(&app, &state, TunnelStatus::Idle).await;
        return Ok(TunnelStatus::Idle);
    }

    let started_at = Local::now().format("%H:%M:%S").to_string();
    let active_route = ActiveRoute {
        label: label.clone(),
        endpoint: endpoint.clone(),
        latency_ms,
        mode: mode.clone(),
        server_id: active_server_id,
        conf: final_conf,
        started_at: started_at.clone(),
    };
    *state.active_route.write().await = Some(active_route);

    let active_status = TunnelStatus::Active {
        label,
        endpoint,
        latency_ms,
        mode: mode.clone(),
        started_at,
    };
    set_status(&app, &state, active_status.clone()).await;

    if !matches!(mode, RouteMode::ConfFile) {
        // O monitor nasce sempre para rotas Proton e lê a preferência a cada
        // amostra; ligar/desligar a opção nas configurações passa a valer na hora.
        auto_route::spawn_watchdog(app.clone(), epoch);
    }

    Ok(active_status)
}

#[tauri::command]
pub async fn stop_bypass(app: AppHandle, state: State<'_, AppState>) -> Result<TunnelStatus, String> {
    // Responde na hora: o usuário vê "Parando..." mesmo se o processo elevado
    // demorar a morrer. A época nova cancela start/failover em andamento.
    state.tunnel_epoch.fetch_add(1, Ordering::SeqCst);
    set_status(
        &app,
        &state,
        TunnelStatus::Stopping {
            label: "Encerrando túnel WireSock...".to_string(),
        },
    )
    .await;

    *state.active_route.write().await = None;
    *state.quarantined_routes.write().await = Vec::new();
    state.failover_in_flight.store(false, Ordering::SeqCst);

    let settings = state.settings.read().await.clone();
    let binary = find_wiresock_binary(settings.custom_wiresock_path.as_deref());

    let result = stop_wiresock_tunnel(&app, &state.tunnel_child, binary.as_deref()).await;
    *state.tunnel_log.write().await = None;

    let status = match result {
        Ok(()) => TunnelStatus::Idle,
        Err(error) => TunnelStatus::Error {
            message: error.to_string(),
        },
    };
    set_status(&app, &state, status.clone()).await;
    Ok(status)
}

#[tauri::command]
pub async fn panic_restore_internet(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Vec<String>, String> {
    state.tunnel_epoch.fetch_add(1, Ordering::SeqCst);
    set_status(
        &app,
        &state,
        TunnelStatus::Stopping {
            label: "Restaurando a rede...".to_string(),
        },
    )
    .await;
    *state.active_route.write().await = None;
    *state.tunnel_log.write().await = None;
    state.failover_in_flight.store(false, Ordering::SeqCst);

    let settings = state.settings.read().await.clone();
    {
        let mut guard = state.tunnel_child.lock().await;
        if let Some(mut child) = guard.take() {
            let _ = child.start_kill();
            let _ = tokio::time::timeout(std::time::Duration::from_secs(3), child.wait()).await;
        }
    }

    let actions = match restore_internet(&settings).await {
        Ok(actions) => actions,
        Err(error) => {
            let message = error.to_string();
            set_status(
                &app,
                &state,
                TunnelStatus::Error {
                    message: message.clone(),
                },
            )
            .await;
            return Err(message);
        }
    };
    for step in &actions {
        push_log(&app, "info", "Restaurar", step);
    }

    set_status(&app, &state, TunnelStatus::Idle).await;
    Ok(actions)
}

#[tauri::command]
pub async fn install_wiresock(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<WireSockStatus, String> {
    install_wiresock_winget(&app)
        .await
        .map_err(|e| e.to_string())?;
    let settings = state.settings.read().await.clone();
    Ok(get_wiresock_status(&settings))
}

#[tauri::command]
pub async fn refresh_system_status(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<SystemSnapshot, String> {
    let settings = state.settings.read().await.clone();
    let wiresock = get_wiresock_status(&settings);
    let discord = detect_discord();

    let mut current = state.tunnel_status.read().await.clone();
    let running = wiresock.running;
    if matches!(current, TunnelStatus::Active { .. }) && !running {
        current = TunnelStatus::Idle;
        set_status(&app, &state, TunnelStatus::Idle).await;
        push_log(
            &app,
            "warn",
            "WireSock",
            "Processo WireSock foi encerrado externamente.",
        );
    } else if matches!(current, TunnelStatus::Stopping { .. }) && !running {
        // O stop já deveria ter feito isto; cobre um comando interrompido.
        current = TunnelStatus::Idle;
        set_status(&app, &state, TunnelStatus::Idle).await;
    } else if matches!(current, TunnelStatus::Error { .. })
        && !running
        && state.active_route.read().await.is_none()
    {
        // A limpeza demorou mais que o tempo do próprio comando (UAC aceito
        // depois) ou um start falhou: sem processo e sem rota, o estado é Idle.
        current = TunnelStatus::Idle;
        set_status(&app, &state, TunnelStatus::Idle).await;
    }

    Ok(SystemSnapshot {
        wiresock,
        discord,
        status: current,
    })
}

#[tauri::command]
pub async fn save_app_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: AppSettings,
) -> Result<AppSettings, String> {
    let prev_autostart = state.settings.read().await.start_with_windows;
    if prev_autostart != settings.start_with_windows {
        apply_windows_autostart(settings.start_with_windows).map_err(|e| e.to_string())?;
    }
    save_settings(&settings).map_err(|e| e.to_string())?;
    *state.settings.write().await = settings.clone();
    let _ = app.emit("settings-updated", &settings);
    push_log(&app, "info", "Ajustes", "Configurações salvas.");
    Ok(settings)
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrayStatePayload {
    pub status: TunnelStatus,
    pub settings: AppSettings,
}

#[tauri::command]
pub async fn get_tray_state(state: State<'_, AppState>) -> Result<TrayStatePayload, String> {
    let status = state.tunnel_status.read().await.clone();
    let settings = state.settings.read().await.clone();
    Ok(TrayStatePayload { status, settings })
}

#[tauri::command]
pub async fn show_main_window(app: AppHandle) -> Result<(), String> {
    if let Some(tray) = app.get_webview_window("tray-menu") {
        let _ = tray.hide();
    }
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
    }
    Ok(())
}

#[tauri::command]
pub async fn quit_app(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    if let Some(tray) = app.get_webview_window("tray-menu") {
        let _ = tray.hide();
    }
    state.tunnel_epoch.fetch_add(1, Ordering::SeqCst);
    state.probe_epoch.fetch_add(1, Ordering::SeqCst);
    let custom = state.settings.read().await.custom_wiresock_path.clone();
    let bin = find_wiresock_binary(custom.as_deref());
    let _ = stop_wiresock_tunnel(&app, &state.tunnel_child, bin.as_deref()).await;
    app.exit(0);
    Ok(())
}

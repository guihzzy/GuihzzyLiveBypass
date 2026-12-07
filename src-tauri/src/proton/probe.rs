use std::collections::HashMap;
use std::net::SocketAddr;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

use tokio::net::TcpStream;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

use crate::models::{ProtonServerCandidate, RouteOptimizationResult};

const MAX_PROBE_SERVERS: usize = 64;
const PROBE_CONCURRENCY: usize = 28;
const PROBE_TIMEOUT_MS: u64 = 900;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Ranks routes primarily by measured latency (matching GoLiveBypass SpeedCandidates),
/// keeping load as a tiebreaker and penalizing near-saturated (>= 85% load) servers.
pub fn compute_rank_score(latency_ms: Option<u64>, load: i32, proton_score: f64) -> f64 {
    let clamped_load = load.clamp(0, 100) as f64;
    let saturation_penalty = if load >= 85 { 350.0 } else { 0.0 };
    match latency_ms {
        Some(ms) => {
            (ms as f64) + saturation_penalty + (clamped_load * 0.15) + (proton_score.max(0.0) * 0.5)
        }
        None => 10_000.0 + clamped_load + proton_score.max(0.0),
    }
}

async fn measure_tcp_port(ip: &str, port: u16) -> Option<u64> {
    let addr: SocketAddr = format!("{ip}:{port}").parse().ok()?;
    let start = Instant::now();
    let res = tokio::time::timeout(
        Duration::from_millis(PROBE_TIMEOUT_MS),
        TcpStream::connect(addr),
    )
    .await;

    match res {
        Ok(Ok(_stream)) => Some(start.elapsed().as_millis().max(1) as u64),
        Ok(Err(e)) if e.kind() == std::io::ErrorKind::ConnectionRefused => {
            Some(start.elapsed().as_millis().max(1) as u64)
        }
        _ => None,
    }
}

fn measure_icmp_blocking(ip: &str) -> Option<u64> {
    let mut cmd = Command::new("ping");
    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd.args(["-n", "1", "-w", "600", ip]);
    let out = cmd.output().ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout).to_ascii_lowercase();
    if text.contains("<1ms") {
        return Some(1);
    }
    for marker in ["time=", "tempo="] {
        if let Some(pos) = text.find(marker) {
            let rest = &text[pos + marker.len()..];
            let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
            if let Ok(ms) = digits.parse::<u64>() {
                return Some(ms.max(1));
            }
        }
    }
    None
}

async fn measure_server_rtt(ip: &str) -> Option<u64> {
    if let Some(ms) = measure_tcp_port(ip, 443).await {
        return Some(ms);
    }
    if let Some(ms) = measure_tcp_port(ip, 80).await {
        return Some(ms);
    }
    let ip_owned = ip.to_string();
    tokio::task::spawn_blocking(move || measure_icmp_blocking(&ip_owned))
        .await
        .ok()
        .flatten()
}

/// Mirrors GoLiveBypass `regionalCandidates`: picks up to 2 lowest-load servers
/// per `(exit_country, city)` so all geographic hubs (US East/Miami, CL, CA, EU)
/// are represented fairly instead of letting one country dominate.
fn select_regional_candidates(
    all: &[ProtonServerCandidate],
    limit: usize,
) -> Vec<ProtonServerCandidate> {
    let mut first_pass = Vec::new();
    let mut second_pass = Vec::new();
    let mut counts: HashMap<(String, String), usize> = HashMap::new();

    for server in all {
        let country = server.exit_country.to_ascii_uppercase();
        let city = server
            .city
            .as_deref()
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        let key = (country, city);
        let entry = counts.entry(key).or_insert(0);
        match *entry {
            0 => first_pass.push(server.clone()),
            1 => second_pass.push(server.clone()),
            _ => {}
        }
        *entry += 1;
    }

    let mut picked = Vec::with_capacity(limit.min(first_pass.len() + second_pass.len()));
    for srv in first_pass.into_iter().chain(second_pass) {
        if picked.len() >= limit {
            break;
        }
        picked.push(srv);
    }

    if picked.len() < limit {
        for srv in all {
            if picked.len() >= limit {
                break;
            }
            if !picked.iter().any(|p| p.id == srv.id) {
                picked.push(srv.clone());
            }
        }
    }

    picked
}

pub async fn optimize_routes<F>(
    all_candidates: Vec<ProtonServerCandidate>,
    epoch_counter: Option<(&AtomicU64, u64)>,
    on_progress: F,
) -> Option<RouteOptimizationResult>
where
    F: Fn(usize, usize, &ProtonServerCandidate) + Send + Sync + 'static,
{
    if all_candidates.is_empty() {
        return None;
    }

    let total_available = all_candidates.len();
    let sample = select_regional_candidates(&all_candidates, MAX_PROBE_SERVERS);
    let total_to_probe = sample.len();
    let start = Instant::now();

    let semaphore = Arc::new(Semaphore::new(PROBE_CONCURRENCY));
    let mut set = JoinSet::new();

    for mut server in sample {
        let permit_sem = Arc::clone(&semaphore);
        set.spawn(async move {
            let _permit = permit_sem.acquire().await;
            let latency = measure_server_rtt(&server.entry_ip).await;
            server.latency_ms = latency;
            server.rank_score = compute_rank_score(latency, server.load, server.score);
            server
        });
    }

    let mut probed = Vec::with_capacity(total_to_probe);
    let mut tested = 0usize;
    while let Some(res) = set.join_next().await {
        if let Some((counter, expected)) = epoch_counter {
            if counter.load(Ordering::SeqCst) != expected {
                set.abort_all();
                return None;
            }
        }
        tested += 1;
        if let Ok(server) = res {
            on_progress(tested, total_to_probe, &server);
            probed.push(server);
        }
    }

    probed.sort_by(|a, b| {
        a.rank_score
            .partial_cmp(&b.rank_score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let best = probed.first()?.clone();
    Some(RouteOptimizationResult {
        best_server: best,
        candidates: probed,
        probed_count: total_to_probe,
        total_available,
        duration_ms: start.elapsed().as_millis() as u64,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rank_prefers_lowest_latency_even_when_eu_has_slightly_lower_load() {
        let us_miami = compute_rank_score(Some(115), 45, 1.0);
        let nl_amsterdam = compute_rank_score(Some(255), 31, 1.0);
        let overloaded_us = compute_rank_score(Some(110), 96, 1.0);
        let unreachable = compute_rank_score(None, 5, 0.2);

        assert!(us_miami < nl_amsterdam);
        assert!(nl_amsterdam < overloaded_us);
        assert!(overloaded_us < unreachable);
    }

    #[test]
    fn regional_candidates_covers_all_cities_and_countries_before_duplicates() {
        let servers = vec![
            ProtonServerCandidate {
                id: "nl-1".into(),
                name: "NL-FREE#1".into(),
                entry_country: "NL".into(),
                exit_country: "NL".into(),
                city: Some("Amsterdam".into()),
                tier: 0,
                load: 10,
                score: 1.0,
                entry_ip: "1.1.1.1".into(),
                exit_ip: "1.1.1.1".into(),
                x25519_public_key: "key".into(),
                latency_ms: None,
                rank_score: 0.0,
                features: 0,
            },
            ProtonServerCandidate {
                id: "nl-2".into(),
                name: "NL-FREE#2".into(),
                entry_country: "NL".into(),
                exit_country: "NL".into(),
                city: Some("Amsterdam".into()),
                tier: 0,
                load: 12,
                score: 1.0,
                entry_ip: "1.1.1.2".into(),
                exit_ip: "1.1.1.2".into(),
                x25519_public_key: "key".into(),
                latency_ms: None,
                rank_score: 0.0,
                features: 0,
            },
            ProtonServerCandidate {
                id: "us-mia".into(),
                name: "US-FREE#10".into(),
                entry_country: "US".into(),
                exit_country: "US".into(),
                city: Some("Miami".into()),
                tier: 0,
                load: 40,
                score: 1.0,
                entry_ip: "2.2.2.2".into(),
                exit_ip: "2.2.2.2".into(),
                x25519_public_key: "key".into(),
                latency_ms: None,
                rank_score: 0.0,
                features: 0,
            },
        ];

        let sample = select_regional_candidates(&servers, 2);
        assert_eq!(sample.len(), 2);
        assert!(sample.iter().any(|s| s.id == "nl-1"));
        assert!(sample.iter().any(|s| s.id == "us-mia"));
    }
}

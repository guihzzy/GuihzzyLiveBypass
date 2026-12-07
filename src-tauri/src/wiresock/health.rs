//! Saúde do túnel lida do log do próprio `wiresock-client`.
//!
//! No modo direto não existe `wg.exe` nem CLI de status. O `wiresock-client` com
//! `-log-level info` grava uma linha por handshake enviado/respondido e por
//! keepalive. É esse arquivo que responde "o servidor parou de responder?" sem
//! sondar HTTP/IP/geolocalização e sem tocar no Discord.

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use chrono::{Local, NaiveDateTime, TimeZone};

/// Keepalive dos perfis é 25 s; seis intervalos sem nenhuma linha já indicam
/// processo/log parado, não apenas ociosidade.
pub const WIRESOCK_LOG_PARADO_S: i64 = 60;
/// WireGuard repete o handshake a cada 5 s sem resposta. Seis tentativas
/// seguidas são ~30 s com o servidor mudo — folga para um soluço de rede.
pub const FAILOVER_HANDSHAKES_SEM_RESPOSTA: usize = 6;
/// Handshake sem resposta por três minutos já é evidência suficiente.
pub const FAILOVER_STALE_HANDSHAKE_S: i64 = 180;

const HANDSHAKE_PENDENTE_S: i64 = 5;
const JANELA_SEM_RESPOSTA_S: i64 = 120;
const TAIL_BYTES: u64 = 96 * 1024;
const HEAD_BYTES: u64 = 8 * 1024;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WireSockLogSummary {
    pub ok: bool,
    /// Segundos desde a última linha com horário.
    pub last_line_age_s: Option<i64>,
    /// Segundos desde a última linha "Tunnel has started".
    pub tunnel_age_s: Option<i64>,
    /// Segundos desde a última resposta de handshake.
    pub last_handshake_response_age_s: Option<i64>,
    /// Handshakes enviados depois da última resposta que já passaram da janela
    /// de resposta, dentro dos últimos dois minutos.
    pub unanswered_handshakes: usize,
    pub keepalive_ok: usize,
    pub keepalive_failures: usize,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteHealth {
    Healthy,
    Failed,
    Unknown,
}

fn local_from_naive(naive: NaiveDateTime) -> Option<i64> {
    Local
        .from_local_datetime(&naive)
        .single()
        .or_else(|| Local.from_local_datetime(&naive).earliest())
        .map(|dt| dt.timestamp())
}

fn line_timestamp(line: &str) -> Option<i64> {
    let raw = line.get(0..19)?;
    let naive = NaiveDateTime::parse_from_str(raw, "%Y-%m-%d %H:%M:%S").ok()?;
    local_from_naive(naive)
}

/// `2026-12-07 12:00:00 {"log_level":"info","message":"..."}` — devolve o
/// nível e a mensagem, ou o texto cru quando a linha não é JSON.
fn line_message(line: &str) -> (String, String) {
    let rest = line.get(19..).unwrap_or("").trim();
    if let Ok(value) = serde_json::from_str::<serde_json::Value>(rest) {
        if let Some(message) = value.get("message").and_then(|m| m.as_str()) {
            let level = value
                .get("log_level")
                .and_then(|l| l.as_str())
                .unwrap_or("info")
                .to_ascii_lowercase();
            return (level, message.to_string());
        }
    }
    ("info".to_string(), rest.to_string())
}

struct LogScan {
    last_line: Option<i64>,
    tunnel_started: Option<i64>,
    last_response: Option<i64>,
    sends: Vec<i64>,
    keepalive_ok: usize,
    keepalive_failures: usize,
}

impl Default for LogScan {
    fn default() -> Self {
        Self {
            last_line: None,
            tunnel_started: None,
            last_response: None,
            sends: Vec::new(),
            keepalive_ok: 0,
            keepalive_failures: 0,
        }
    }
}

impl LogScan {
    fn push(&mut self, when: i64, message: &str) {
        self.last_line = Some(self.last_line.map_or(when, |current| current.max(when)));
        let lower = message.to_ascii_lowercase();
        if lower.contains("tunnel has started") {
            self.tunnel_started = Some(self.tunnel_started.map_or(when, |current| current.max(when)));
        } else if lower.contains("handshake response received") {
            self.last_response = Some(self.last_response.map_or(when, |current| current.max(when)));
        } else if lower.contains("handshake initiation sent") {
            self.sends.push(when);
        } else if lower.contains("keepalive") {
            if lower.contains("success") {
                self.keepalive_ok += 1;
            } else if lower.contains("fail") || lower.contains("error") || lower.contains("timeout") {
                self.keepalive_failures += 1;
            }
        }
    }
}

fn scan_lines(text: &str, scan: &mut LogScan) {
    for line in text.split(['\n', '\r']) {
        let line = line.trim_end();
        if line.len() < 19 {
            continue;
        }
        let Some(when) = line_timestamp(line) else {
            continue;
        };
        let (_, message) = line_message(line);
        scan.push(when, &message);
    }
}

/// `head` é o começo do arquivo (onde fica o "Tunnel has started" de sessões
/// longas) e `tail` é o trecho recente, usado para as decisões.
pub fn summarize_log_text(head: &str, tail: &str, now_ts: i64) -> WireSockLogSummary {
    let mut scan = LogScan::default();
    // Só procura o início do túnel no cabeçalho; contar as linhas recentes ali
    // dobraria as mesmas linhas quando o arquivo é menor que o trecho lido.
    for line in head.split(['\n', '\r']) {
        if line.len() < 19 {
            continue;
        }
        let Some(when) = line_timestamp(line) else {
            continue;
        };
        let (_, message) = line_message(line);
        if message.to_ascii_lowercase().contains("tunnel has started") {
            scan.tunnel_started = Some(scan.tunnel_started.map_or(when, |current| current.max(when)));
        }
    }
    scan_lines(tail, &mut scan);

    if scan.last_line.is_none() {
        return WireSockLogSummary {
            ok: false,
            error: Some("log sem linhas com horário".to_string()),
            ..Default::default()
        };
    }

    let pending_before = now_ts - HANDSHAKE_PENDENTE_S;
    let window_start = now_ts - JANELA_SEM_RESPOSTA_S;
    let unanswered = scan
        .sends
        .iter()
        .filter(|when| **when <= pending_before && **when >= window_start)
        .filter(|when| scan.last_response.is_none_or(|response| **when > response))
        .count();

    let age = |when: Option<i64>| when.map(|value| (now_ts - value).max(0));

    WireSockLogSummary {
        ok: true,
        last_line_age_s: age(scan.last_line),
        tunnel_age_s: age(scan.tunnel_started),
        last_handshake_response_age_s: age(scan.last_response),
        unanswered_handshakes: unanswered,
        keepalive_ok: scan.keepalive_ok,
        keepalive_failures: scan.keepalive_failures,
        error: None,
    }
}

fn read_span(file: &mut File, start: u64, len: u64) -> Result<String, std::io::Error> {
    if len == 0 {
        return Ok(String::new());
    }
    file.seek(SeekFrom::Start(start))?;
    let mut buffer = vec![0u8; len as usize];
    let mut read = 0usize;
    while read < buffer.len() {
        let count = file.read(&mut buffer[read..])?;
        if count == 0 {
            break;
        }
        read += count;
    }
    buffer.truncate(read);
    Ok(String::from_utf8_lossy(&buffer).to_string())
}

pub fn read_log_summary(path: &Path) -> WireSockLogSummary {
    let now_ts = Local::now().timestamp();
    let mut file = match File::open(path) {
        Ok(file) => file,
        Err(error) => {
            return WireSockLogSummary {
                ok: false,
                error: Some(error.to_string()),
                ..Default::default()
            };
        }
    };
    let size = match file.metadata() {
        Ok(metadata) => metadata.len(),
        Err(error) => {
            return WireSockLogSummary {
                ok: false,
                error: Some(error.to_string()),
                ..Default::default()
            };
        }
    };

    let head = match read_span(&mut file, 0, size.min(HEAD_BYTES)) {
        Ok(text) => text,
        Err(error) => {
            return WireSockLogSummary {
                ok: false,
                error: Some(error.to_string()),
                ..Default::default()
            };
        }
    };

    let tail = if size <= TAIL_BYTES {
        read_span(&mut file, 0, size)
    } else {
        read_span(&mut file, size - TAIL_BYTES, TAIL_BYTES).map(|text| {
            // Descarta a primeira linha possivelmente cortada no meio.
            text.split_once('\n').map_or(String::new(), |(_, rest)| rest.to_string())
        })
    };

    match tail {
        Ok(tail) => summarize_log_text(&head, &tail, now_ts),
        Err(error) => WireSockLogSummary {
            ok: false,
            error: Some(error.to_string()),
            ..Default::default()
        },
    }
}

/// Só o túnel ativo da rota decide a troca. Falha explícita exige processo
/// morto, log parado ou log fresco com handshakes seguidos sem resposta.
/// Ausência de log não é motivo para trocar uma rota que está funcionando.
pub fn classify_health(process_alive: bool, log: Option<&WireSockLogSummary>) -> RouteHealth {
    if !process_alive {
        return RouteHealth::Failed;
    }
    let Some(log) = log else {
        return RouteHealth::Unknown;
    };
    if !log.ok {
        return RouteHealth::Unknown;
    }
    let Some(last_line_age) = log.last_line_age_s else {
        return RouteHealth::Unknown;
    };
    if last_line_age > WIRESOCK_LOG_PARADO_S {
        return RouteHealth::Failed;
    }
    if log.unanswered_handshakes >= FAILOVER_HANDSHAKES_SEM_RESPOSTA {
        return RouteHealth::Failed;
    }
    match log.last_handshake_response_age_s {
        Some(response_age) => {
            let tunnel_age = log.tunnel_age_s.unwrap_or(0);
            if response_age > FAILOVER_STALE_HANDSHAKE_S && tunnel_age > FAILOVER_STALE_HANDSHAKE_S {
                return RouteHealth::Failed;
            }
        }
        None => {
            if log.tunnel_age_s.is_some_and(|age| age > FAILOVER_STALE_HANDSHAKE_S) {
                return RouteHealth::Failed;
            }
        }
    }
    RouteHealth::Healthy
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(ts: &str, message: &str) -> String {
        format!("{ts} {{\"log_level\":\"info\",\"message\":\"{message}\"}}")
    }

    fn now() -> i64 {
        Local
            .with_ymd_and_hms(2026, 12, 7, 12, 0, 0)
            .single()
            .unwrap()
            .timestamp()
    }

    #[test]
    fn six_unanswered_handshakes_are_a_failure() {
        let mut lines = vec![line("2026-12-07 11:59:10", "Tunnel has started")];
        for index in 0..6 {
            let second = 12 + index * 5;
            lines.push(line(
                &format!("2026-12-07 11:59:{second:02}"),
                "Handshake initiation sent",
            ));
        }
        lines.push(line("2026-12-07 11:59:58", "Keepalive sent"));
        let summary = summarize_log_text("", &lines.join("\n"), now());
        assert!(summary.ok);
        assert_eq!(summary.unanswered_handshakes, 6);
        assert_eq!(classify_health(true, Some(&summary)), RouteHealth::Failed);
    }

    #[test]
    fn handshake_response_keeps_route_healthy() {
        let lines = [
            line("2026-12-07 11:58:00", "Tunnel has started"),
            line("2026-12-07 11:59:20", "Handshake initiation sent"),
            line("2026-12-07 11:59:21", "Handshake response received"),
            line("2026-12-07 11:59:55", "Keepalive sent"),
        ]
        .join("\n");
        let summary = summarize_log_text("", &lines, now());
        assert_eq!(summary.unanswered_handshakes, 0);
        assert_eq!(summary.last_handshake_response_age_s, Some(39));
        assert_eq!(classify_health(true, Some(&summary)), RouteHealth::Healthy);
    }

    #[test]
    fn stale_log_is_a_failure_not_just_idle() {
        let lines = [
            line("2026-12-07 11:58:00", "Tunnel has started"),
            line("2026-12-07 11:58:30", "Handshake response received"),
        ]
        .join("\n");
        let summary = summarize_log_text("", &lines, now());
        assert_eq!(summary.last_line_age_s, Some(90));
        assert_eq!(classify_health(true, Some(&summary)), RouteHealth::Failed);
    }

    #[test]
    fn missing_log_never_triggers_a_route_switch_by_itself() {
        assert_eq!(classify_health(true, None), RouteHealth::Unknown);
        assert_eq!(classify_health(false, None), RouteHealth::Failed);
        let broken = WireSockLogSummary {
            ok: false,
            error: Some("arquivo ausente".into()),
            ..Default::default()
        };
        assert_eq!(
            classify_health(true, Some(&broken)),
            RouteHealth::Unknown
        );
    }

    #[test]
    fn tunnel_start_found_in_head_for_long_sessions() {
        let head = line("2026-12-07 11:00:00", "Tunnel has started");
        let tail = line("2026-12-07 11:59:55", "Keepalive sent");
        let summary = summarize_log_text(&head, &tail, now());
        assert_eq!(summary.tunnel_age_s, Some(3600));
        assert_eq!(summary.last_line_age_s, Some(5));
    }

    #[test]
    fn old_handshake_with_dead_log_is_failure() {
        let lines = [
            line("2026-12-07 11:50:00", "Tunnel has started"),
            line("2026-12-07 11:50:02", "Handshake response received"),
            line("2026-12-07 11:59:58", "Keepalive sent"),
        ]
        .join("\n");
        let summary = summarize_log_text("", &lines, now());
        assert_eq!(classify_health(true, Some(&summary)), RouteHealth::Failed);
    }
}

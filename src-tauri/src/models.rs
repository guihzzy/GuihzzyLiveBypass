use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum RouteMode {
    ProtonAuto,
    ProtonManual,
    ConfFile,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum TunnelStatus {
    Idle,
    Probing {
        tested: usize,
        total: usize,
    },
    Connecting {
        label: String,
    },
    /// Uma rota ativa está sendo testada/trocada pelo failover. Continua
    /// clicável para o usuário poder parar o bypass durante a troca.
    Switching {
        label: String,
    },
    Stopping {
        label: String,
    },
    Active {
        label: String,
        endpoint: String,
        latency_ms: Option<u64>,
        mode: RouteMode,
        started_at: String,
    },
    Error {
        message: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProtonSessionInfo {
    pub authenticated: bool,
    pub username: String,
    pub tier: i32,
    pub plan_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ProtonLoginOutcome {
    Authenticated { session: ProtonSessionInfo },
    RequiresTwoFactor { username: String },
    RequiresHumanVerification {
        username: String,
        verification_url: String,
        challenge_token: String,
        methods: Vec<String>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProtonServerCandidate {
    pub id: String,
    pub name: String,
    pub entry_country: String,
    pub exit_country: String,
    pub city: Option<String>,
    pub tier: i32,
    pub load: i32,
    pub score: f64,
    pub entry_ip: String,
    pub exit_ip: String,
    pub x25519_public_key: String,
    pub latency_ms: Option<u64>,
    pub rank_score: f64,
    pub features: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RouteOptimizationResult {
    pub best_server: ProtonServerCandidate,
    pub candidates: Vec<ProtonServerCandidate>,
    pub probed_count: usize,
    pub total_available: usize,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WireSockStatus {
    pub installed: bool,
    pub binary_path: Option<String>,
    pub version: Option<String>,
    pub is_admin: bool,
    pub running: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiscordDetection {
    pub running_processes: Vec<String>,
    pub installed_variants: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfInspection {
    pub file_name: String,
    pub file_path: String,
    pub endpoint: String,
    pub address: String,
    pub dns: Option<String>,
    pub has_allowed_apps: bool,
    pub effective_allowed_apps: Vec<String>,
}

fn default_true() -> bool {
    true
}

fn default_keepalive() -> u16 {
    25
}

fn default_allowed_apps() -> Vec<String> {
    vec![
        "Discord".to_string(),
        "DiscordPTB".to_string(),
        "DiscordCanary".to_string(),
        "DiscordDevelopment".to_string(),
    ]
}

fn default_route_mode() -> RouteMode {
    RouteMode::ProtonAuto
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    #[serde(default = "default_allowed_apps")]
    pub allowed_apps: Vec<String>,
    #[serde(default)]
    pub custom_wiresock_path: Option<String>,
    #[serde(default)]
    pub network_lock: bool,
    #[serde(default = "default_keepalive")]
    pub persistent_keepalive: u16,
    #[serde(default)]
    pub dns_override: Option<String>,
    #[serde(default = "default_route_mode")]
    pub preferred_mode: RouteMode,
    #[serde(default)]
    pub selected_server_id: Option<String>,
    #[serde(default)]
    pub saved_conf_path: Option<String>,
    #[serde(default)]
    pub start_with_windows: bool,
    #[serde(default)]
    pub compact_window: bool,
    #[serde(default = "default_true")]
    pub background_animations: bool,
    #[serde(default)]
    pub developer_mode: bool,
    #[serde(default = "default_true")]
    pub auto_route_switch: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            allowed_apps: default_allowed_apps(),
            custom_wiresock_path: None,
            network_lock: false,
            persistent_keepalive: default_keepalive(),
            dns_override: None,
            preferred_mode: default_route_mode(),
            selected_server_id: None,
            saved_conf_path: None,
            start_with_windows: false,
            compact_window: false,
            background_animations: true,
            developer_mode: false,
            auto_route_switch: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogEntry {
    pub timestamp: String,
    pub level: String,
    pub source: String,
    pub message: String,
}

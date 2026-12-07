use reqwest::Client;
use serde::Deserialize;

use crate::error::AppError;
use crate::models::ProtonServerCandidate;
use crate::proton::auth::{api_url, auth_headers, decode_json_response};
use crate::storage::vault::StoredProtonCredentials;

#[derive(Debug, Deserialize)]
struct LogicalsResp {
    #[serde(rename = "Code", default)]
    code: i64,
    #[serde(rename = "Error", default)]
    error: Option<String>,
    #[serde(rename = "LogicalServers", default)]
    logical_servers: Vec<LogicalServerDto>,
}

#[derive(Debug, Deserialize)]
struct LogicalServerDto {
    #[serde(rename = "ID", default)]
    id: String,
    #[serde(rename = "Name", default)]
    name: String,
    #[serde(rename = "EntryCountry", default)]
    entry_country: String,
    #[serde(rename = "ExitCountry", default)]
    exit_country: String,
    #[serde(rename = "City", default)]
    city: Option<String>,
    #[serde(rename = "Tier", default)]
    tier: i32,
    #[serde(rename = "Load", default)]
    load: i32,
    #[serde(rename = "Score", default)]
    score: f64,
    #[serde(rename = "Status", default)]
    status: i32,
    #[serde(rename = "Features", default)]
    features: i32,
    #[serde(rename = "Servers", default)]
    servers: Vec<PhysicalServerDto>,
}

#[derive(Debug, Deserialize)]
struct PhysicalServerDto {
    #[serde(rename = "EntryIP", default)]
    entry_ip: String,
    #[serde(rename = "ExitIP", default)]
    exit_ip: String,
    #[serde(rename = "X25519PublicKey", default)]
    x25519_public_key: Option<String>,
    #[serde(rename = "Status", default)]
    status: i32,
}

pub async fn fetch_candidate_servers(
    client: &Client,
    creds: &StoredProtonCredentials,
) -> Result<Vec<ProtonServerCandidate>, AppError> {
    let headers = auth_headers(&creds.uid, &creds.access_token)?;
    let http_resp = client
        .get(api_url("/vpn/v1/logicals"))
        .headers(headers)
        .send()
        .await?;
    let resp: LogicalsResp = decode_json_response(http_resp, "vpn/v1/logicals").await?;

    if resp.code != 1000 {
        return Err(AppError::ProtonApi {
            code: resp.code,
            message: resp
                .error
                .unwrap_or_else(|| "Falha ao listar servidores Proton".into()),
        });
    }

    let mut candidates = Vec::new();
    for logical in resp.logical_servers {
        if logical.status != 1 || logical.tier > creds.tier {
            continue;
        }
        // Exclude Brazilian exits automatically (Discord GoLive blocks BR IPs)
        if logical.exit_country.eq_ignore_ascii_case("BR") {
            continue;
        }
        // Skip Secure Core (feature bit 1) for lower latency
        if (logical.features & 1) != 0 {
            continue;
        }

        if let Some(physical) = logical.servers.into_iter().find(|s| {
            s.status == 1
                && !s.entry_ip.trim().is_empty()
                && s.x25519_public_key
                    .as_deref()
                    .is_some_and(|k| !k.trim().is_empty())
        }) {
            candidates.push(ProtonServerCandidate {
                id: logical.id,
                name: logical.name,
                entry_country: logical.entry_country,
                exit_country: logical.exit_country,
                city: logical.city,
                tier: logical.tier,
                load: logical.load,
                score: logical.score,
                entry_ip: physical.entry_ip,
                exit_ip: physical.exit_ip,
                x25519_public_key: physical.x25519_public_key.unwrap_or_default(),
                latency_ms: None,
                rank_score: logical.score + (logical.load as f64 * 0.5),
                features: logical.features,
            });
        }
    }

    if candidates.is_empty() {
        return Err(AppError::Config(
            "Nenhum servidor WireGuard Proton disponível para o seu plano no momento.".into(),
        ));
    }

    // Prefer lowest Load first (70% capacity weight in GoLiveBypass), then Score
    candidates.sort_by(|a, b| {
        a.load
            .cmp(&b.load)
            .then_with(|| {
                a.score
                    .partial_cmp(&b.score)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
    });

    Ok(candidates)
}

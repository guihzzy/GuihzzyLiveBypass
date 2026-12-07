use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use ed25519_dalek::SigningKey;
use rand::rngs::OsRng;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha512};

use crate::error::AppError;
use crate::models::{AppSettings, ProtonServerCandidate};
use crate::proton::auth::{api_url, auth_headers, decode_json_response};
use crate::storage::vault::StoredProtonCredentials;
use crate::wiresock::config::format_allowed_apps_line;

const ED25519_SPKI_PREFIX: [u8; 12] = [
    0x30, 0x2a, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x03, 0x21, 0x00,
];

#[derive(Debug, Serialize)]
struct CertFeatures {
    #[serde(rename = "NetShieldLevel")]
    net_shield_level: i32,
    #[serde(rename = "RandomNAT")]
    random_nat: bool,
    #[serde(rename = "PortForwarding")]
    port_forwarding: bool,
    #[serde(rename = "SplitTCP")]
    split_tcp: bool,
}

#[derive(Debug, Serialize)]
struct CertRequest<'a> {
    #[serde(rename = "ClientPublicKey")]
    client_public_key: &'a str,
    #[serde(rename = "ClientPublicKeyMode")]
    client_public_key_mode: &'a str,
    #[serde(rename = "Duration")]
    duration: &'a str,
    #[serde(rename = "Features")]
    features: CertFeatures,
    #[serde(rename = "Mode")]
    mode: &'a str,
    #[serde(rename = "DeviceName")]
    device_name: &'a str,
}

#[derive(Debug, Deserialize)]
struct CertResponse {
    #[serde(rename = "Code", default)]
    code: i64,
    #[serde(rename = "Error", default)]
    error: Option<String>,
    #[serde(rename = "Certificate", default)]
    certificate: Option<String>,
}

pub fn ed25519_to_spki_pem(signing_key: &SigningKey) -> String {
    let mut der = Vec::with_capacity(44);
    der.extend_from_slice(&ED25519_SPKI_PREFIX);
    der.extend_from_slice(signing_key.verifying_key().as_bytes());
    let b64 = BASE64.encode(der);
    format!("-----BEGIN PUBLIC KEY-----\n{b64}\n-----END PUBLIC KEY-----")
}

pub fn ed25519_secret_to_x25519_b64(signing_key: &SigningKey) -> String {
    let hash = Sha512::digest(signing_key.to_bytes());
    let mut scalar = [0u8; 32];
    scalar.copy_from_slice(&hash[..32]);
    scalar[0] &= 248;
    scalar[31] &= 127;
    scalar[31] |= 64;
    BASE64.encode(scalar)
}

pub fn build_proton_wireguard_conf(
    wg_private_key_b64: &str,
    server: &ProtonServerCandidate,
    settings: &AppSettings,
) -> String {
    let dns_line = settings
        .dns_override
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|d| format!("DNS = {d}\r\n"))
        .unwrap_or_default();

    let allowed_apps = format_allowed_apps_line(&settings.allowed_apps);
    let keepalive = settings.persistent_keepalive.min(25).max(10);

    format!(
        "# Gerado por GuihzzyLiveBypass (Proton: {name} - {country})\r\n\
[Interface]\r\n\
PrivateKey = {wg_private_key_b64}\r\n\
Address = 10.2.0.2/32\r\n\
{dns_line}\r\n\
[Peer]\r\n\
PublicKey = {peer_pub}\r\n\
AllowedIPs = 0.0.0.0/0, ::/0\r\n\
Endpoint = {entry_ip}:51820\r\n\
PersistentKeepalive = {keepalive}\r\n\
{allowed_apps}\r\n",
        name = server.name,
        country = server.exit_country,
        peer_pub = server.x25519_public_key.trim(),
        entry_ip = server.entry_ip.trim(),
    )
}

pub async fn provision_wireguard_config(
    client: &Client,
    creds: &StoredProtonCredentials,
    server: &ProtonServerCandidate,
    settings: &AppSettings,
) -> Result<String, AppError> {
    let signing_key = SigningKey::generate(&mut OsRng);
    let pem = ed25519_to_spki_pem(&signing_key);

    let headers = auth_headers(&creds.uid, &creds.access_token)?;
    let http_resp = client
        .post(api_url("/vpn/v1/certificate"))
        .headers(headers)
        .json(&CertRequest {
            client_public_key: &pem,
            client_public_key_mode: "EC",
            duration: "10080m",
            features: CertFeatures {
                net_shield_level: 0,
                random_nat: true,
                port_forwarding: false,
                split_tcp: true,
            },
            mode: "persistent",
            device_name: "GuihzzyLiveBypass",
        })
        .send()
        .await?;
    let resp: CertResponse = decode_json_response(http_resp, "vpn/v1/certificate").await?;

    if resp.code != 1000 {
        return Err(AppError::ProtonApi {
            code: resp.code,
            message: resp
                .error
                .unwrap_or_else(|| "Falha ao registrar chave WireGuard no Proton".into()),
        });
    }

    if resp.certificate.as_deref().unwrap_or("").is_empty() {
        return Err(AppError::Config(
            "Proton não retornou certificado WireGuard válido.".into(),
        ));
    }

    let wg_private = ed25519_secret_to_x25519_b64(&signing_key);
    Ok(build_proton_wireguard_conf(&wg_private, server, settings))
}

#[cfg(test)]
mod tests {
    use super::*;
    use x25519_dalek::{PublicKey, StaticSecret};

    #[test]
    fn ed25519_to_x25519_matches_montgomery_pubkey() {
        let signing_key = SigningKey::generate(&mut OsRng);
        let x25519_priv_b64 = ed25519_secret_to_x25519_b64(&signing_key);
        let priv_bytes: [u8; 32] = BASE64.decode(x25519_priv_b64).unwrap().try_into().unwrap();

        let static_secret = StaticSecret::from(priv_bytes);
        let derived_pub = PublicKey::from(&static_secret);
        let expected_montgomery = signing_key.verifying_key().to_montgomery();

        assert_eq!(derived_pub.as_bytes(), expected_montgomery.as_bytes());
    }

    #[test]
    fn spki_pem_has_expected_header_and_length() {
        let signing_key = SigningKey::generate(&mut OsRng);
        let pem = ed25519_to_spki_pem(&signing_key);
        assert!(pem.starts_with("-----BEGIN PUBLIC KEY-----\n"));
        assert!(pem.ends_with("\n-----END PUBLIC KEY-----"));
        let middle = pem.lines().nth(1).expect("base64 line present");
        let der = BASE64.decode(middle).unwrap();
        assert_eq!(der.len(), 44);
    }

    #[test]
    fn builds_valid_proton_conf_with_discord_split_tunnel() {
        let server = ProtonServerCandidate {
            id: "srv-us".into(),
            name: "US-FREE#10".into(),
            entry_country: "US".into(),
            exit_country: "US".into(),
            city: Some("New York".into()),
            tier: 0,
            load: 12,
            score: 0.9,
            entry_ip: "203.0.113.5".into(),
            exit_ip: "203.0.113.6".into(),
            x25519_public_key: "serverPubKeyBase64=".into(),
            latency_ms: Some(15),
            rank_score: 0.25,
            features: 0,
        };
        let conf = build_proton_wireguard_conf("clientPrivB64=", &server, &AppSettings::default());
        assert!(conf.contains("PrivateKey = clientPrivB64="));
        assert!(conf.contains("Endpoint = 203.0.113.5:51820"));
        assert!(conf.contains("PublicKey = serverPubKeyBase64="));
        assert!(conf.contains("#@ws:AllowedApps = "));
        assert!(conf.contains("Discord.exe"));
        assert!(!conf.contains("DNS = "));
    }
}

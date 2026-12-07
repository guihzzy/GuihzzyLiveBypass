use proton_srp::{RPGPVerifier, SRPAuth, SRPProofB64, SrpHashVersion};
use reqwest::{header, Client};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::AppError;
use crate::models::{ProtonLoginOutcome, ProtonSessionInfo};
use crate::storage::vault::StoredProtonCredentials;

const PROTON_API_BASE: &str = "https://vpn-api.proton.me";
const APP_VERSION: &str = "linux-vpn-gui@6.1.2+x86-64";

#[derive(Debug, Clone)]
pub struct PendingTwoFactor {
    pub uid: String,
    pub access_token: String,
    pub refresh_token: String,
    pub username: String,
}

#[derive(Debug, Deserialize)]
struct ProtonBaseResp {
    #[serde(rename = "Code", default)]
    code: i64,
    #[serde(rename = "Error", default)]
    error: Option<String>,
}

#[derive(Debug, Serialize)]
struct AuthInfoReq<'a> {
    #[serde(rename = "Username")]
    username: &'a str,
}

#[derive(Debug, Deserialize)]
struct AuthInfoResp {
    #[serde(rename = "Code", default)]
    code: i64,
    #[serde(rename = "Error", default)]
    error: Option<String>,
    #[serde(rename = "Modulus", default)]
    modulus: String,
    #[serde(rename = "ServerEphemeral", default)]
    server_ephemeral: String,
    #[serde(rename = "Version", default)]
    version: i32,
    #[serde(rename = "Salt", default)]
    salt: String,
    #[serde(rename = "SRPSession", default)]
    srp_session: String,
}

#[derive(Debug, Serialize)]
struct AuthLoginReq<'a> {
    #[serde(rename = "Username")]
    username: &'a str,
    #[serde(rename = "ClientEphemeral")]
    client_ephemeral: &'a str,
    #[serde(rename = "ClientProof")]
    client_proof: &'a str,
    #[serde(rename = "SRPSession")]
    srp_session: &'a str,
}

#[derive(Debug, Deserialize)]
struct AuthLoginResp {
    #[serde(rename = "Code", default)]
    code: i64,
    #[serde(rename = "Error", default)]
    error: Option<String>,
    #[serde(rename = "UID", default)]
    uid: String,
    #[serde(rename = "AccessToken", default)]
    access_token: String,
    #[serde(rename = "RefreshToken", default)]
    refresh_token: String,
    #[serde(rename = "2FA", default)]
    two_fa: Option<Value>,
    #[serde(rename = "TwoFactor", default)]
    two_factor: Option<Value>,
    #[serde(rename = "Scopes", default)]
    scopes: Vec<String>,
    #[serde(rename = "Details", default)]
    details: Option<Value>,
}

#[derive(Debug, Serialize)]
struct TwoFactorReq<'a> {
    #[serde(rename = "TwoFactorCode")]
    two_factor_code: &'a str,
}

#[derive(Debug, Serialize)]
struct RefreshReq<'a> {
    #[serde(rename = "ResponseType")]
    response_type: &'a str,
    #[serde(rename = "GrantType")]
    grant_type: &'a str,
    #[serde(rename = "RefreshToken")]
    refresh_token: &'a str,
    #[serde(rename = "RedirectURI")]
    redirect_uri: &'a str,
}

#[derive(Debug, Deserialize)]
struct RefreshResp {
    #[serde(rename = "Code", default)]
    code: i64,
    #[serde(rename = "Error", default)]
    error: Option<String>,
    #[serde(rename = "AccessToken", default)]
    access_token: String,
    #[serde(rename = "RefreshToken", default)]
    refresh_token: String,
}

#[derive(Debug, Deserialize)]
struct VpnInfoResp {
    #[serde(rename = "Code", default)]
    code: i64,
    #[serde(rename = "VPN", default)]
    vpn: Option<Value>,
}

pub async fn decode_json_response<T: DeserializeOwned>(
    resp: reqwest::Response,
    operation: &str,
) -> Result<T, AppError> {
    let status = resp.status();
    let body = resp.text().await?;
    serde_json::from_str::<T>(&body).map_err(|err| {
        let preview: String = body.chars().take(180).collect();
        AppError::Config(format!(
            "Resposta inesperada em {operation} (HTTP {}): {err} | trecho: {preview}",
            status.as_u16()
        ))
    })
}

pub fn build_http_client() -> Result<Client, AppError> {
    let mut headers = header::HeaderMap::new();
    headers.insert(
        "x-pm-appversion",
        header::HeaderValue::from_static(APP_VERSION),
    );
    headers.insert(
        header::ACCEPT,
        header::HeaderValue::from_static("application/json"),
    );

    let client = Client::builder()
        .default_headers(headers)
        .timeout(std::time::Duration::from_secs(20))
        .user_agent("ProtonVPN/6.1.2 (Linux; ubuntu/26.04)")
        .build()?;
    Ok(client)
}

pub fn api_url(path: &str) -> String {
    format!("{PROTON_API_BASE}{path}")
}

pub fn auth_headers(uid: &str, access_token: &str) -> Result<header::HeaderMap, AppError> {
    let mut map = header::HeaderMap::new();
    map.insert(
        "x-pm-uid",
        header::HeaderValue::from_str(uid).map_err(|e| AppError::Config(e.to_string()))?,
    );
    map.insert(
        header::AUTHORIZATION,
        header::HeaderValue::from_str(&format!("Bearer {access_token}"))
            .map_err(|e| AppError::Config(e.to_string()))?,
    );
    Ok(map)
}

pub fn tier_label(tier: i32, plan_title: Option<&str>) -> String {
    if let Some(title) = plan_title {
        if !title.trim().is_empty() {
            return title.to_string();
        }
    }
    match tier {
        0 => "Proton VPN Free".to_string(),
        1 => "Proton VPN Basic".to_string(),
        2 => "Proton VPN Plus".to_string(),
        _ => format!("Proton Tier {tier}"),
    }
}

fn map_srp_version(version: i32) -> Result<SrpHashVersion, AppError> {
    match version {
        4 => Ok(SrpHashVersion::V4),
        3 => Ok(SrpHashVersion::V3),
        2 => Ok(SrpHashVersion::V2),
        1 => Ok(SrpHashVersion::V1),
        0 => Ok(SrpHashVersion::V0),
        other => Err(AppError::Srp(format!(
            "Versão SRP não suportada pelo servidor: {other}"
        ))),
    }
}

pub async fn fetch_vpn_tier(
    client: &Client,
    uid: &str,
    access_token: &str,
) -> Result<(i32, String), AppError> {
    let headers = auth_headers(uid, access_token)?;
    let resp = client
        .get(api_url("/vpn/v2"))
        .headers(headers)
        .send()
        .await?;

    if !resp.status().is_success() {
        return Ok((0, "Proton VPN Free".to_string()));
    }

    let parsed: VpnInfoResp = decode_json_response(resp, "vpn_tier").await?;
    if parsed.code != 1000 {
        return Ok((0, "Proton VPN Free".to_string()));
    }

    if let Some(Value::Object(vpn_obj)) = parsed.vpn {
        let max_tier = vpn_obj
            .get("MaxTier")
            .and_then(|v| v.as_i64())
            .unwrap_or(0) as i32;
        let plan_title = vpn_obj
            .get("PlanTitle")
            .and_then(|v| v.as_str())
            .or_else(|| vpn_obj.get("PlanName").and_then(|v| v.as_str()));
        Ok((max_tier, tier_label(max_tier, plan_title)))
    } else {
        Ok((0, "Proton VPN Free".to_string()))
    }
}

fn value_indicates_2fa(val: &Option<Value>) -> bool {
    match val {
        Some(Value::Object(obj)) => {
            obj.get("Enabled")
                .and_then(|v| v.as_i64())
                .is_some_and(|n| n != 0)
        }
        _ => false,
    }
}

pub async fn login_proton(
    client: &Client,
    username: &str,
    password: &str,
    hv_token: Option<&str>,
    hv_type: Option<&str>,
) -> Result<(ProtonLoginOutcome, Option<PendingTwoFactor>, Option<StoredProtonCredentials>), AppError>
{
    let clean_user = username.trim();
    if clean_user.is_empty() || password.is_empty() {
        return Err(AppError::Config(
            "Informe usuário/e-mail e senha da conta Proton.".into(),
        ));
    }

    let info_http = client
        .post(api_url("/auth/info"))
        .json(&AuthInfoReq {
            username: clean_user,
        })
        .send()
        .await?;
    let info_resp: AuthInfoResp = decode_json_response(info_http, "auth/info").await?;

    if info_resp.code != 1000 {
        return Err(AppError::ProtonApi {
            code: info_resp.code,
            message: info_resp
                .error
                .unwrap_or_else(|| "Falha ao obter desafio SRP".into()),
        });
    }

    let hash_version = map_srp_version(info_resp.version)?;
    let verifier = RPGPVerifier::default();

    let srp_auth = SRPAuth::new(
        &verifier,
        None,
        password,
        hash_version,
        &info_resp.salt,
        &info_resp.modulus,
        &info_resp.server_ephemeral,
    )
    .map_err(|e| AppError::Srp(format!("{e:?}")))?;

    let proofs: SRPProofB64 = srp_auth
        .generate_proofs()
        .map_err(|e| AppError::Srp(format!("{e:?}")))?
        .into();

    let mut login_req = client.post(api_url("/auth")).json(&AuthLoginReq {
        username: clean_user,
        client_ephemeral: &proofs.client_ephemeral,
        client_proof: &proofs.client_proof,
        srp_session: &info_resp.srp_session,
    });

    if let (Some(tok), Some(kind)) = (
        hv_token.map(str::trim).filter(|s| !s.is_empty()),
        hv_type.map(str::trim).filter(|s| !s.is_empty()),
    ) {
        login_req = login_req
            .header("x-pm-human-verification-token", tok)
            .header("x-pm-human-verification-token-type", kind);
    }

    let login_http = login_req.send().await?;
    let login_resp: AuthLoginResp = decode_json_response(login_http, "auth").await?;

    if login_resp.code == 9001 {
        let mut challenge_token = String::new();
        let mut methods = vec!["captcha".to_string()];
        let mut web_url: Option<String> = None;

        if let Some(Value::Object(map)) = login_resp.details {
            if let Some(tok) = map.get("HumanVerificationToken").and_then(|v| v.as_str()) {
                challenge_token = tok.to_string();
            }
            if let Some(arr) = map.get("HumanVerificationMethods").and_then(|v| v.as_array()) {
                let parsed: Vec<String> = arr
                    .iter()
                    .filter_map(|v| v.as_str().map(str::to_string))
                    .collect();
                if !parsed.is_empty() {
                    methods = parsed;
                }
            }
            if let Some(u) = map.get("WebUrl").and_then(|v| v.as_str()) {
                if !u.trim().is_empty() {
                    web_url = Some(u.to_string());
                }
            }
        }

        let verification_url = web_url.unwrap_or_else(|| {
            format!("{PROTON_API_BASE}/core/v4/captcha?Token={challenge_token}")
        });

        return Ok((
            ProtonLoginOutcome::RequiresHumanVerification {
                username: clean_user.to_string(),
                verification_url,
                challenge_token,
                methods,
            },
            None,
            None,
        ));
    }

    if login_resp.code != 1000 {
        return Err(AppError::ProtonApi {
            code: login_resp.code,
            message: login_resp
                .error
                .unwrap_or_else(|| "Usuário ou senha inválidos".into()),
        });
    }

    let needs_2fa = value_indicates_2fa(&login_resp.two_fa)
        || value_indicates_2fa(&login_resp.two_factor)
        || (login_resp.scopes.iter().any(|s| s == "twofactor")
            && !login_resp.scopes.iter().any(|s| s == "vpn"));

    if needs_2fa {
        let pending = PendingTwoFactor {
            uid: login_resp.uid,
            access_token: login_resp.access_token,
            refresh_token: login_resp.refresh_token,
            username: clean_user.to_string(),
        };
        return Ok((
            ProtonLoginOutcome::RequiresTwoFactor {
                username: clean_user.to_string(),
            },
            Some(pending),
            None,
        ));
    }

    let (tier, plan_name) =
        fetch_vpn_tier(client, &login_resp.uid, &login_resp.access_token).await?;

    let stored = StoredProtonCredentials {
        uid: login_resp.uid,
        access_token: login_resp.access_token,
        refresh_token: login_resp.refresh_token,
        username: clean_user.to_string(),
        tier,
    };

    let session = ProtonSessionInfo {
        authenticated: true,
        username: clean_user.to_string(),
        tier,
        plan_name,
    };

    Ok((
        ProtonLoginOutcome::Authenticated { session },
        None,
        Some(stored),
    ))
}

pub async fn verify_two_factor(
    client: &Client,
    pending: &PendingTwoFactor,
    totp_code: &str,
) -> Result<(ProtonSessionInfo, StoredProtonCredentials), AppError> {
    let clean_code = totp_code.trim();
    if clean_code.is_empty() {
        return Err(AppError::Config("Digite o código 2FA de 6 dígitos.".into()));
    }

    let headers = auth_headers(&pending.uid, &pending.access_token)?;
    let http_resp = client
        .post(api_url("/auth/2fa"))
        .headers(headers)
        .json(&TwoFactorReq {
            two_factor_code: clean_code,
        })
        .send()
        .await?;
    let resp: ProtonBaseResp = decode_json_response(http_resp, "auth/2fa").await?;

    if resp.code != 1000 {
        return Err(AppError::ProtonApi {
            code: resp.code,
            message: resp
                .error
                .unwrap_or_else(|| "Código 2FA inválido".into()),
        });
    }

    let (tier, plan_name) =
        fetch_vpn_tier(client, &pending.uid, &pending.access_token).await?;

    let stored = StoredProtonCredentials {
        uid: pending.uid.clone(),
        access_token: pending.access_token.clone(),
        refresh_token: pending.refresh_token.clone(),
        username: pending.username.clone(),
        tier,
    };

    let session = ProtonSessionInfo {
        authenticated: true,
        username: pending.username.clone(),
        tier,
        plan_name,
    };

    Ok((session, stored))
}

pub async fn refresh_session(
    client: &Client,
    creds: &StoredProtonCredentials,
) -> Result<(StoredProtonCredentials, ProtonSessionInfo), AppError> {
    let mut map = header::HeaderMap::new();
    map.insert(
        "x-pm-uid",
        header::HeaderValue::from_str(&creds.uid).map_err(|e| AppError::Config(e.to_string()))?,
    );

    let http_resp = client
        .post(api_url("/auth/refresh"))
        .headers(map)
        .json(&RefreshReq {
            response_type: "token",
            grant_type: "refresh_token",
            refresh_token: &creds.refresh_token,
            redirect_uri: "https://protonvpn.com",
        })
        .send()
        .await?;
    let resp: RefreshResp = decode_json_response(http_resp, "auth/refresh").await?;

    if resp.code != 1000 {
        return Err(AppError::ProtonApi {
            code: resp.code,
            message: resp
                .error
                .unwrap_or_else(|| "Sessão Proton expirada".into()),
        });
    }

    let (tier, plan_name) = fetch_vpn_tier(client, &creds.uid, &resp.access_token).await?;

    let updated = StoredProtonCredentials {
        uid: creds.uid.clone(),
        access_token: resp.access_token,
        refresh_token: resp.refresh_token,
        username: creds.username.clone(),
        tier,
    };

    let session = ProtonSessionInfo {
        authenticated: true,
        username: updated.username.clone(),
        tier,
        plan_name,
    };

    Ok((updated, session))
}

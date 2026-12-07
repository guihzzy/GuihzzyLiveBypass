use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use crate::discord::detector::build_allowed_apps_targets;
use crate::error::AppError;
use crate::models::{AppSettings, ConfInspection};

pub fn normalize_app_list(apps: &[String]) -> Vec<String> {
    let mut set = BTreeSet::new();
    for app in apps {
        let trimmed = app.trim();
        if trimmed.is_empty() {
            continue;
        }
        let cleaned = trimmed
            .strip_suffix(".exe")
            .or_else(|| trimmed.strip_suffix(".EXE"))
            .unwrap_or(trimmed)
            .trim();
        if !cleaned.is_empty() {
            set.insert(cleaned.to_string());
        }
    }

    if set.is_empty() {
        return vec![
            "Discord".to_string(),
            "DiscordPTB".to_string(),
            "DiscordCanary".to_string(),
            "DiscordDevelopment".to_string(),
        ];
    }

    set.into_iter().collect()
}

pub fn format_allowed_apps_line(apps: &[String]) -> String {
    let targets = build_allowed_apps_targets(apps);
    format!("#@ws:AllowedApps = {}", targets.join(", "))
}

fn extract_kv(line: &str) -> Option<(&str, &str)> {
    let trimmed = line.trim();
    if trimmed.is_empty()
        || trimmed.starts_with('#')
        || trimmed.starts_with(';')
        || trimmed.starts_with('[')
    {
        return None;
    }
    let (k, v) = trimmed.split_once('=')?;
    Some((k.trim(), v.trim()))
}

pub fn inspect_conf(path: &Path, settings: &AppSettings) -> Result<ConfInspection, AppError> {
    let raw = fs::read_to_string(path)
        .map_err(|e| AppError::Config(format!("Não foi possível ler o arquivo .conf: {e}")))?;

    let mut has_interface = false;
    let mut has_peer = false;
    let mut private_key = None;
    let mut address = None;
    let mut dns = None;
    let mut public_key = None;
    let mut endpoint = None;
    let mut has_allowed_apps = false;
    let mut section = String::new();

    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.eq_ignore_ascii_case("[Interface]") {
            has_interface = true;
            section = "interface".to_string();
            continue;
        }
        if trimmed.eq_ignore_ascii_case("[Peer]") {
            has_peer = true;
            section = "peer".to_string();
            continue;
        }
        if trimmed.starts_with('[') {
            section.clear();
            continue;
        }

        let lower_trim = trimmed.to_ascii_lowercase();
        if lower_trim.starts_with("allowedapps") || lower_trim.starts_with("#@ws:allowedapps") {
            has_allowed_apps = true;
        }

        if let Some((k, v)) = extract_kv(trimmed) {
            let kl = k.to_ascii_lowercase();
            match (section.as_str(), kl.as_str()) {
                ("interface", "privatekey") => private_key = Some(v.to_string()),
                ("interface", "address") => address = Some(v.to_string()),
                ("interface", "dns") => dns = Some(v.to_string()),
                ("peer", "publickey") => public_key = Some(v.to_string()),
                ("peer", "endpoint") => endpoint = Some(v.to_string()),
                _ => {}
            }
        }
    }

    if !has_interface || !has_peer {
        return Err(AppError::Config(
            "Arquivo .conf inválido: faltam seções [Interface] ou [Peer].".into(),
        ));
    }

    if private_key.is_none() || public_key.is_none() {
        return Err(AppError::Config(
            "Arquivo .conf inválido: PrivateKey ou PublicKey ausente.".into(),
        ));
    }

    let endpoint_val = endpoint.ok_or_else(|| {
        AppError::Config("Arquivo .conf inválido: Endpoint do servidor ausente.".into())
    })?;

    let file_name = path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "config.conf".to_string());

    Ok(ConfInspection {
        file_name,
        file_path: path.to_string_lossy().to_string(),
        endpoint: endpoint_val,
        address: address.unwrap_or_else(|| "10.2.0.2/32".to_string()),
        dns,
        has_allowed_apps,
        effective_allowed_apps: normalize_app_list(&settings.allowed_apps),
    })
}

pub fn inject_discord_split_tunnel(
    raw_conf: &str,
    settings: &AppSettings,
) -> Result<String, AppError> {
    let mut has_interface = false;
    let mut has_peer = false;
    let mut current_section = String::new();
    let mut injected_in_peer = false;
    let mut out_lines: Vec<String> = Vec::new();
    let allowed_line = format_allowed_apps_line(&settings.allowed_apps);
    let keepalive_line = format!(
        "PersistentKeepalive = {}",
        settings.persistent_keepalive.clamp(10, 120)
    );

    let custom_dns = settings
        .dns_override
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());

    for line in raw_conf.lines() {
        let trimmed = line.trim();
        let lower = trimmed.to_ascii_lowercase();

        // Strip conflicting WireSock/hook directives so split-tunneling isolates strictly Discord
        if lower.starts_with("allowedapps")
            || lower.starts_with("disallowedapps")
            || lower.starts_with("#@ws:allowedapps")
            || lower.starts_with("#@ws:disallowedapps")
            || lower.starts_with("preup")
            || lower.starts_with("postup")
            || lower.starts_with("predown")
            || lower.starts_with("postdown")
            || lower.starts_with("saveconfig")
        {
            continue;
        }

        if trimmed.eq_ignore_ascii_case("[Interface]") {
            has_interface = true;
            current_section = "interface".to_string();
            out_lines.push("[Interface]".to_string());
            continue;
        }

        if trimmed.eq_ignore_ascii_case("[Peer]") {
            if current_section == "peer" {
                out_lines.push(allowed_line.clone());
                out_lines.push(keepalive_line.clone());
            }
            has_peer = true;
            current_section = "peer".to_string();
            injected_in_peer = false;
            out_lines.push("[Peer]".to_string());
            continue;
        }

        if trimmed.starts_with('[') {
            if current_section == "peer" && !injected_in_peer {
                out_lines.push(allowed_line.clone());
                out_lines.push(keepalive_line.clone());
                injected_in_peer = true;
            }
            current_section.clear();
            out_lines.push(line.to_string());
            continue;
        }

        if current_section == "peer" {
            if let Some((k, _)) = extract_kv(trimmed) {
                // O keepalive é reescrito no fim do [Peer] com o valor dos ajustes:
                // um 0 no arquivo deixaria a rota muda e invisível para o failover.
                if k.eq_ignore_ascii_case("persistentkeepalive") {
                    continue;
                }
            }
        }

        // Omit DNS by default in split-tunnel mode so Windows keeps using the host adapter DNS
        if current_section == "interface" {
            if let Some((k, _)) = extract_kv(trimmed) {
                if k.eq_ignore_ascii_case("dns") {
                    if let Some(dns_val) = custom_dns {
                        out_lines.push(format!("DNS = {dns_val}"));
                    }
                    continue;
                }
            }
        }

        out_lines.push(line.to_string());
    }

    if current_section == "peer" && !injected_in_peer {
        out_lines.push(allowed_line);
        out_lines.push(keepalive_line);
    }

    if !has_interface || !has_peer {
        return Err(AppError::Config(
            "Configuração WireGuard inválida: requer [Interface] e [Peer].".into(),
        ));
    }

    Ok(format!("{}\r\n", out_lines.join("\r\n")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn injects_allowed_apps_and_strips_dns_and_disallowed() {
        let sample = "\
[Interface]
PrivateKey = abc123=
Address = 10.2.0.2/32
DNS = 10.2.0.1

[Peer]
PublicKey = def456=
AllowedIPs = 0.0.0.0/0, ::/0
DisallowedApps = chrome
#@ws:AllowedApps = notepad
Endpoint = 185.159.156.10:51820
";
        let settings = AppSettings {
            allowed_apps: vec!["Discord.exe".into(), "Vesktop".into()],
            dns_override: None,
            ..Default::default()
        };

        let result = inject_discord_split_tunnel(sample, &settings).unwrap();
        assert!(!result.contains("DisallowedApps"));
        assert!(!result.contains("notepad"));
        assert!(!result.contains("DNS = 10.2.0.1"));
        assert!(result.contains("#@ws:AllowedApps = "));
        assert!(result.contains("Discord.exe"));
        assert!(result.contains("Vesktop.exe"));
    }

    #[test]
    fn rejects_invalid_conf_without_peer() {
        let invalid = "[Interface]\nPrivateKey = abc=\n";
        let err = inject_discord_split_tunnel(invalid, &AppSettings::default()).unwrap_err();
        assert!(err.to_string().contains("inválida"));
    }

    #[test]
    fn normalizes_and_dedupes_allowed_apps_with_fallback() {
        let deduped = normalize_app_list(&[
            "Discord.exe".into(),
            " Discord ".into(),
            "DiscordCanary.EXE".into(),
            "".into(),
        ]);
        assert_eq!(deduped, vec!["Discord", "DiscordCanary"]);

        let fallback = normalize_app_list(&[]);
        assert_eq!(
            fallback,
            vec![
                "Discord",
                "DiscordPTB",
                "DiscordCanary",
                "DiscordDevelopment"
            ]
        );
    }

    #[test]
    fn inspects_valid_conf_file_and_detects_endpoint() {
        let tmp_dir = std::env::temp_dir();
        let file_path = tmp_dir.join("guihzzy_test_sample.conf");
        let content = "\
[Interface]
PrivateKey = privkey123=
Address = 10.2.0.2/32
DNS = 10.2.0.1

[Peer]
PublicKey = pubkey456=
Endpoint = 198.51.100.12:51820
AllowedIPs = 0.0.0.0/0
";
        std::fs::write(&file_path, content).unwrap();
        let inspected = inspect_conf(&file_path, &AppSettings::default()).unwrap();
        let _ = std::fs::remove_file(&file_path);

        assert_eq!(inspected.endpoint, "198.51.100.12:51820");
        assert_eq!(inspected.address, "10.2.0.2/32");
        assert_eq!(inspected.dns.as_deref(), Some("10.2.0.1"));
        assert!(!inspected.has_allowed_apps);
        assert!(inspected.effective_allowed_apps.contains(&"Discord".to_string()));
    }
}

use std::fs;
use std::process::Command;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

use crate::error::AppError;
use crate::models::AppSettings;
use crate::storage::vault::runtime_conf_path;
use crate::wiresock::manager::{find_wiresock_binary, is_process_admin, is_wiresock_running};

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub async fn restore_internet(settings: &AppSettings) -> Result<Vec<String>, AppError> {
    let custom_path = settings.custom_wiresock_path.clone();
    let bin_path = find_wiresock_binary(custom_path.as_deref());

    let steps = tokio::task::spawn_blocking(move || {
        let mut actions = Vec::new();

        if is_wiresock_running() {
            let mut kill = Command::new("taskkill");
            #[cfg(target_os = "windows")]
            kill.creation_flags(CREATE_NO_WINDOW);
            kill.args(["/F", "/IM", "wiresock-client.exe"]);
            let ok = kill.output().is_ok_and(|o| o.status.success());
            if !ok && is_wiresock_running() {
                let mut ps = Command::new("powershell");
                #[cfg(target_os = "windows")]
                ps.creation_flags(CREATE_NO_WINDOW);
                ps.args([
                    "-NoProfile",
                    "-Command",
                    "Start-Process taskkill -Verb RunAs -WindowStyle Hidden -Wait -ArgumentList '/F /IM wiresock-client.exe'",
                ]);
                let _ = ps.status();
            }
            actions.push("Processos wiresock-client.exe encerrados".to_string());
        } else {
            actions.push("Nenhum processo WireSock ativo encontrado".to_string());
        }

        if let Some(bin) = bin_path {
            if is_process_admin() {
                let mut reset_lock = Command::new(&bin);
                #[cfg(target_os = "windows")]
                reset_lock.creation_flags(CREATE_NO_WINDOW);
                reset_lock.arg("reset-network-lock");
                let _ = reset_lock.output();

                let mut uninstall = Command::new(&bin);
                #[cfg(target_os = "windows")]
                uninstall.creation_flags(CREATE_NO_WINDOW);
                uninstall.arg("uninstall");
                let _ = uninstall.output();
            } else {
                let escaped = bin.to_string_lossy().replace('\'', "''");
                let script = format!(
                    "Start-Process -FilePath '{escaped}' -Verb RunAs -WindowStyle Hidden -Wait -ArgumentList 'reset-network-lock'"
                );
                let mut ps = Command::new("powershell");
                #[cfg(target_os = "windows")]
                ps.creation_flags(CREATE_NO_WINDOW);
                ps.args(["-NoProfile", "-Command", &script]);
                let _ = ps.status();
            }
            actions.push("Trava de rede e serviço WireSock limpos (reset-network-lock)".to_string());
        }

        if let Ok(temp_conf) = runtime_conf_path() {
            if temp_conf.exists() {
                let _ = fs::remove_file(&temp_conf);
                actions.push("Arquivo .conf temporário removido".to_string());
            }
        }

        let mut flush = Command::new("ipconfig");
        #[cfg(target_os = "windows")]
        flush.creation_flags(CREATE_NO_WINDOW);
        flush.arg("/flushdns");
        if flush.output().is_ok_and(|o| o.status.success()) {
            actions.push("Cache DNS do Windows limpo (ipconfig /flushdns)".to_string());
        }

        actions
    })
    .await
    .map_err(|e| AppError::WireSockExecution(e.to_string()))?;

    Ok(steps)
}

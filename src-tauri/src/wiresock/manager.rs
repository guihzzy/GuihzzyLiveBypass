use std::fs;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::Duration;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

use chrono::Local;
use sysinfo::System;
use tauri::{AppHandle, Emitter};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Child;
use tokio::sync::Mutex;

use crate::error::AppError;
use crate::models::{AppSettings, LogEntry, WireSockStatus};
use crate::storage::vault::app_data_dir;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub type SharedTunnelChild = Arc<Mutex<Option<Child>>>;

/// Log compartilhado entre o processo filho (modo direto) e o worker elevado.
/// É truncado a cada ativação para que uma resposta de handshake antiga não
/// valide uma rota nova.
pub fn tunnel_log_path() -> Result<PathBuf, AppError> {
    Ok(app_data_dir()?.join("wiresock-tunnel.log"))
}

fn tunnel_error_log_path(log_path: &Path) -> PathBuf {
    log_path.with_extension("err.log")
}

async fn take_tracked_child(child_slot: &SharedTunnelChild) -> Option<Child> {
    let mut guard = child_slot.lock().await;
    guard.take()
}

async fn kill_tracked_child(child_slot: &SharedTunnelChild) {
    if let Some(mut child) = take_tracked_child(child_slot).await {
        let _ = child.start_kill();
        let _ = tokio::time::timeout(Duration::from_secs(3), child.wait()).await;
    }
}

fn emit_log(app: &AppHandle, level: &str, source: &str, message: impl Into<String>) {
    let entry = LogEntry {
        timestamp: Local::now().format("%H:%M:%S").to_string(),
        level: level.to_string(),
        source: source.to_string(),
        message: message.into(),
    };
    let _ = app.emit("tunnel-log", entry);
}

pub fn find_wiresock_binary(custom_path: Option<&str>) -> Option<PathBuf> {
    if let Some(custom) = custom_path.map(str::trim).filter(|s| !s.is_empty()) {
        let p = PathBuf::from(custom);
        if p.is_file() {
            return Some(p);
        }
    }

    let standard_candidates = [
        r"C:\Program Files\WireSock Secure Connect\sdk\wiresock-client.exe",
        r"C:\Program Files\WireSock Secure Connect\bin\wiresock-client.exe",
        r"C:\Program Files\WireSock VPN Client\bin\wiresock-client.exe",
        r"C:\Program Files (x86)\WireSock Secure Connect\sdk\wiresock-client.exe",
        r"C:\Program Files (x86)\WireSock Secure Connect\bin\wiresock-client.exe",
        r"C:\Program Files (x86)\WireSock VPN Client\bin\wiresock-client.exe",
    ];

    for cand in standard_candidates {
        let p = PathBuf::from(cand);
        if p.is_file() {
            return Some(p);
        }
    }

    for root in [r"C:\Program Files", r"C:\Program Files (x86)"] {
        if let Ok(entries) = fs::read_dir(root) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
                if name.contains("wiresock") {
                    let base = entry.path();
                    for rel in [
                        "sdk\\wiresock-client.exe",
                        "bin\\wiresock-client.exe",
                        "wiresock-client.exe",
                    ] {
                        let candidate = base.join(rel);
                        if candidate.is_file() {
                            return Some(candidate);
                        }
                    }
                }
            }
        }
    }

    if let Some(paths) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&paths) {
            let candidate = dir.join("wiresock-client.exe");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }

    None
}

pub fn is_process_admin() -> bool {
    #[cfg(target_os = "windows")]
    {
        let mut cmd = Command::new("whoami");
        cmd.arg("/groups").creation_flags(CREATE_NO_WINDOW);
        if let Ok(output) = cmd.output() {
            let text = String::from_utf8_lossy(&output.stdout);
            return text.contains("S-1-16-12288") || text.contains("S-1-16-16384");
        }
        false
    }
    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}

pub fn is_wiresock_running() -> bool {
    let mut sys = System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    sys.processes().values().any(|proc_info| {
        proc_info
            .name()
            .to_string_lossy()
            .to_ascii_lowercase()
            .contains("wiresock-client")
    })
}

fn read_wiresock_version(binary: &Path) -> Option<String> {
    let mut cmd = Command::new(binary);
    cmd.arg("-v");
    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);

    if let Ok(out) = cmd.output() {
        let combined = format!(
            "{} {}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        let first = combined
            .lines()
            .map(str::trim)
            .find(|l| !l.is_empty() && !l.to_ascii_lowercase().contains("unknown parameter"));
        if let Some(line) = first {
            return Some(line.to_string());
        }
    }
    Some("3.8.2".to_string())
}

pub fn get_wiresock_status(settings: &AppSettings) -> WireSockStatus {
    let binary = find_wiresock_binary(settings.custom_wiresock_path.as_deref());
    let version = binary.as_deref().and_then(read_wiresock_version);

    WireSockStatus {
        installed: binary.is_some(),
        binary_path: binary.map(|p| p.to_string_lossy().to_string()),
        version,
        is_admin: is_process_admin(),
        running: is_wiresock_running(),
    }
}

pub async fn install_wiresock_winget(app: &AppHandle) -> Result<(), AppError> {
    emit_log(
        app,
        "info",
        "WireSock",
        "Iniciando instalação assistida via winget (NTKERNEL.WireSockVPNClientCLI)...",
    );

    let status = tokio::task::spawn_blocking(|| {
        let mut cmd = Command::new("powershell");
        #[cfg(target_os = "windows")]
        cmd.creation_flags(CREATE_NO_WINDOW);
        cmd.args([
            "-NoProfile",
            "-Command",
            "Start-Process winget -Verb RunAs -WindowStyle Hidden -Wait -ArgumentList 'install -e --id NTKERNEL.WireSockVPNClientCLI --silent --accept-package-agreements --accept-source-agreements'",
        ]);
        cmd.status()
    })
    .await
    .map_err(|e| AppError::WireSockExecution(e.to_string()))??;

    if !status.success() {
        return Err(AppError::WireSockExecution(
            "A instalação via winget foi cancelada ou retornou erro.".into(),
        ));
    }

    emit_log(
        app,
        "info",
        "WireSock",
        "Instalação concluída. Verificando binário wiresock-client.exe...",
    );
    Ok(())
}

fn ps_literal(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

pub async fn start_wiresock_tunnel(
    app: &AppHandle,
    child_slot: &SharedTunnelChild,
    binary: &Path,
    conf_path: &Path,
    network_lock: bool,
    log_path: &Path,
) -> Result<(), AppError> {
    // No modo elevado conseguimos encerrar o processo antigo sem um novo prompt.
    // Sem elevação, o worker elevado (que já vai pedir UAC) mata o processo; pedir
    // UAC aqui antes só duplicaria o prompt a cada troca de rota.
    let admin = is_process_admin();
    if admin {
        stop_wiresock_tunnel(app, child_slot, Some(binary)).await?;
    } else {
        kill_tracked_child(child_slot).await;
    }

    let conf_str = conf_path.to_string_lossy().to_string();
    let bin_str = binary.to_string_lossy().to_string();
    let lock_mode = if network_lock { "enabled" } else { "disabled" };

    let _ = fs::remove_file(log_path);
    let error_log_path = tunnel_error_log_path(log_path);
    let _ = fs::remove_file(&error_log_path);

    if admin {
        let stdout_file = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(log_path)?;
        let stderr_file = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&error_log_path)?;

        let mut cmd = tokio::process::Command::new(binary);
        cmd.arg("run")
            .arg("-config")
            .arg(&conf_str)
            .arg("-log-level")
            .arg("info")
            .arg("-network-lock")
            .arg(lock_mode);

        #[cfg(target_os = "windows")]
        cmd.creation_flags(CREATE_NO_WINDOW);

        cmd.stdout(Stdio::piped()).stderr(Stdio::piped());

        let mut child = cmd.spawn().map_err(|e| {
            AppError::WireSockExecution(format!("Falha ao iniciar wiresock-client: {e}"))
        })?;

        if let Some(stdout) = child.stdout.take() {
            let app_clone = app.clone();
            tokio::spawn(async move {
                let mut file = stdout_file;
                let mut lines = BufReader::new(stdout).lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    if line.trim().is_empty() {
                        continue;
                    }
                    let _ = writeln!(file, "{line}");
                    let _ = file.flush();
                    emit_log(&app_clone, "info", "WireSock", line);
                }
            });
        }

        if let Some(stderr) = child.stderr.take() {
            let app_clone = app.clone();
            tokio::spawn(async move {
                let mut file = stderr_file;
                let mut lines = BufReader::new(stderr).lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    if line.trim().is_empty() {
                        continue;
                    }
                    let _ = writeln!(file, "{line}");
                    let _ = file.flush();
                    emit_log(&app_clone, "warn", "WireSock", line);
                }
            });
        }

        // Wait 2.0s settle window and verify process didn't crash immediately
        tokio::time::sleep(std::time::Duration::from_millis(2000)).await;
        if let Ok(Some(exit)) = child.try_wait() {
            return Err(AppError::WireSockExecution(format!(
                "wiresock-client.exe encerrou imediatamente (código {:?}). Verifique o .conf ou os logs.",
                exit.code()
            )));
        }

        let mut guard = child_slot.lock().await;
        *guard = Some(child);
        emit_log(
            app,
            "info",
            "WireSock",
            format!("Túnel direto ativo (-network-lock {lock_mode})."),
        );
        return Ok(());
    }

    // Non-admin path: launch elevated PowerShell worker that captures stdout/stderr and
    // confirms wiresock-client.exe stayed alive after 2.5s (matching GoLiveBypass architecture).
    let data_dir = app_data_dir()?;
    let script_path = data_dir.join("ws-activate.ps1");
    let result_path = data_dir.join("ws-result.txt");
    let stdout_path = log_path.to_path_buf();
    let stderr_path = tunnel_error_log_path(log_path);

    let _ = fs::remove_file(&result_path);
    let _ = fs::remove_file(&stdout_path);
    let _ = fs::remove_file(&stderr_path);

    let ps_script = format!(
        "\u{FEFF}$ErrorActionPreference = 'Stop'\r\n\
$bin = {bin_lit}\r\n\
$conf = {conf_lit}\r\n\
$resultPath = {res_lit}\r\n\
$resultTmp = $resultPath + '.tmp'\r\n\
$stdoutPath = {out_lit}\r\n\
$stderrPath = {err_lit}\r\n\
try {{\r\n\
  Get-Process -Name 'wiresock-client' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue\r\n\
  Start-Sleep -Milliseconds 400\r\n\
  $wsArgs = @('run', '-config', ('\"' + $conf + '\"'), '-log-level', 'info', '-network-lock', '{lock_mode}')\r\n\
  $child = Start-Process -FilePath $bin -ArgumentList $wsArgs -RedirectStandardOutput $stdoutPath -RedirectStandardError $stderrPath -WindowStyle Hidden -PassThru -ErrorAction Stop\r\n\
  $handle = $child.Handle\r\n\
  Start-Sleep -Milliseconds 2500\r\n\
  $child.Refresh()\r\n\
  if ($child.HasExited) {{\r\n\
    $child.WaitForExit()\r\n\
    $outTxt = if (Test-Path $stdoutPath) {{ (Get-Content $stdoutPath -Raw) }} else {{ '' }}\r\n\
    $errTxt = if (Test-Path $stderrPath) {{ (Get-Content $stderrPath -Raw) }} else {{ '' }}\r\n\
    [IO.File]::WriteAllText($resultTmp, \"DIRECT_EXITED: code=$($child.ExitCode) stdout=$outTxt stderr=$errTxt\", [Text.UTF8Encoding]::new($false))\r\n\
    Move-Item -Force $resultTmp $resultPath\r\n\
    exit 1\r\n\
  }}\r\n\
  [IO.File]::WriteAllText($resultTmp, \"DIRECT_RUNNING: pid=$($child.Id)\", [Text.UTF8Encoding]::new($false))\r\n\
  Move-Item -Force $resultTmp $resultPath\r\n\
  exit 0\r\n\
}} catch {{\r\n\
  [IO.File]::WriteAllText($resultTmp, \"DIRECT_FAILED: $($_.Exception.Message)\", [Text.UTF8Encoding]::new($false))\r\n\
  Move-Item -Force $resultTmp $resultPath\r\n\
  exit 1\r\n\
}}\r\n",
        bin_lit = ps_literal(&bin_str),
        conf_lit = ps_literal(&conf_str),
        res_lit = ps_literal(&result_path.to_string_lossy()),
        out_lit = ps_literal(&stdout_path.to_string_lossy()),
        err_lit = ps_literal(&stderr_path.to_string_lossy()),
    );

    fs::write(&script_path, ps_script.as_bytes())?;

    emit_log(
        app,
        "info",
        "WireSock",
        "Solicitando elevação UAC para iniciar o driver WireSock (apenas Discord)...",
    );

    // IMPORTANT: Do NOT pass `-Wait` to `Start-Process -Verb RunAs`. When `ws-activate.ps1` spawns
    // long-lived `wiresock-client.exe`, `-Wait` can block indefinitely waiting on inherited handles.
    // `Start-Process -Verb RunAs` still blocks until the user accepts or declines UAC, then returns
    // immediately so we can poll `ws-result.txt` written after the 2.5s stability check.
    let script_arg = script_path.to_string_lossy().to_string();
    let launch = tokio::time::timeout(
        std::time::Duration::from_secs(30),
        tokio::task::spawn_blocking(move || {
            let escaped = script_arg.replace('\'', "''");
            let cmd_str = format!(
                "try {{ Start-Process powershell.exe -Verb RunAs -WindowStyle Hidden -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-File','{escaped}' -ErrorAction Stop | Out-Null; exit 0 }} catch {{ exit 2 }}"
            );
            let mut cmd = Command::new("powershell");
            #[cfg(target_os = "windows")]
            cmd.creation_flags(CREATE_NO_WINDOW);
            cmd.args(["-NoProfile", "-Command", &cmd_str]);
            cmd.status()
        }),
    )
    .await
    .map_err(|_| {
        AppError::WireSockExecution(
            "O Windows não respondeu à elevação (UAC em 30 s). O túnel não foi trocado.".to_string(),
        )
    })?;

    let launch_status = launch
        .map_err(|e| AppError::WireSockExecution(e.to_string()))?
        .map_err(|e| AppError::WireSockExecution(e.to_string()))?;

    if !launch_status.success() {
        let detail = fs::read_to_string(&result_path).unwrap_or_default();
        let msg = if detail.trim().is_empty() {
            "Elevação UAC recusada ou falha ao iniciar worker WireSock.".to_string()
        } else {
            detail.trim().to_string()
        };
        emit_log(app, "error", "WireSock", &msg);
        return Err(AppError::WireSockExecution(msg));
    }

    let mut result_text = String::new();
    for _ in 0..75 {
        if let Ok(content) = fs::read_to_string(&result_path) {
            if !content.trim().is_empty() {
                result_text = content;
                break;
            }
        }
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    }

    if !result_text.starts_with("DIRECT_RUNNING") || !is_wiresock_running() {
        let err_msg = if result_text.trim().is_empty() {
            "Tempo esgotado aguardando confirmação do driver WireSock após elevação UAC.".to_string()
        } else {
            result_text.trim().to_string()
        };
        emit_log(app, "error", "WireSock", &err_msg);
        return Err(AppError::WireSockExecution(err_msg));
    }

    emit_log(
        app,
        "info",
        "WireSock",
        format!("WireSock ativo ({})!", result_text.trim()),
    );

    // Emit initial captured WireSock stdout lines so user can verify handshake in Relatório
    if let Ok(initial_out) = fs::read_to_string(&stdout_path) {
        for line in initial_out.lines().take(20) {
            if !line.trim().is_empty() {
                emit_log(app, "info", "WireSock", line.trim());
            }
        }
    }

    Ok(())
}

/// Encerra o túnel com tempo limitado. O antigo `Start-Process -Wait` esperava o
/// UAC sem limite e deixava o botão "parar" travado quando ninguém via o prompt.
pub async fn stop_wiresock_tunnel(
    app: &AppHandle,
    child_slot: &SharedTunnelChild,
    _binary: Option<&Path>,
) -> Result<(), AppError> {
    kill_tracked_child(child_slot).await;

    if !is_wiresock_running() {
        return Ok(());
    }

    // Primeiro tenta sem elevação; é o caso de um túnel iniciado pelo próprio app
    // sem UAC ou de um processo já sem privilégio.
    let _ = tokio::task::spawn_blocking(|| {
        let mut kill_cmd = Command::new("taskkill");
        #[cfg(target_os = "windows")]
        kill_cmd.creation_flags(CREATE_NO_WINDOW);
        kill_cmd.args(["/F", "/IM", "wiresock-client.exe"]);
        kill_cmd.output()
    })
    .await;

    if !is_wiresock_running() {
        emit_log(app, "info", "WireSock", "Túnel WireSock interrompido.");
        return Ok(());
    }

    if !is_process_admin() {
        emit_log(
            app,
            "warn",
            "WireSock",
            "O WireSock está elevado. Pedi ao Windows para encerrá-lo; confirme o UAC se ele aparecer.",
        );
        // Não espera o UAC: se ninguém confirmar, o comando ainda termina e a UI
        // mostra um estado claro em vez de ficar presa em "Parando...".
        launch_elevated_taskkill();
    }

    for _ in 0..6 {
        if !is_wiresock_running() {
            emit_log(app, "info", "WireSock", "Túnel WireSock interrompido.");
            return Ok(());
        }
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    }

    if is_wiresock_running() {
        return Err(AppError::WireSockExecution(
            "O WireSock ainda está ativo. Confirme a elevação do Windows (UAC) ou use Restaurar internet."
                .to_string(),
        ));
    }

    emit_log(app, "info", "WireSock", "Túnel WireSock interrompido.");
    Ok(())
}

fn launch_elevated_taskkill() {
    std::thread::spawn(|| {
        let mut ps = Command::new("powershell");
        #[cfg(target_os = "windows")]
        ps.creation_flags(CREATE_NO_WINDOW);
        ps.args([
            "-NoProfile",
            "-Command",
            "Start-Process taskkill -Verb RunAs -WindowStyle Hidden -ArgumentList '/F /IM wiresock-client.exe'",
        ]);
        let _ = ps.status();
    });
}

use std::process::Command;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

use crate::error::AppError;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const RUN_REG_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
const VALUE_NAME: &str = "GuihzzyLiveBypass";

pub fn format_autostart_command(exe_path: &str) -> String {
    format!("\"{exe_path}\" --minimized")
}

pub fn apply_windows_autostart(enabled: bool) -> Result<(), AppError> {
    #[cfg(target_os = "windows")]
    {
        if enabled {
            let exe = std::env::current_exe()?;
            let cmd_value = format_autostart_command(&exe.to_string_lossy());
            let mut cmd = Command::new("reg");
            cmd.creation_flags(CREATE_NO_WINDOW).args([
                "add",
                RUN_REG_KEY,
                "/v",
                VALUE_NAME,
                "/t",
                "REG_SZ",
                "/d",
                &cmd_value,
                "/f",
            ]);
            let out = cmd.output()?;
            if !out.status.success() {
                return Err(AppError::Config(
                    "Não foi possível registrar inicialização automática no Registro do Windows."
                        .into(),
                ));
            }
        } else {
            let mut cmd = Command::new("reg");
            cmd.creation_flags(CREATE_NO_WINDOW).args([
                "delete",
                RUN_REG_KEY,
                "/v",
                VALUE_NAME,
                "/f",
            ]);
            // Ignore non-zero exit if key didn't exist
            let _ = cmd.output();
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_quoted_minimized_autostart_command() {
        let cmd = format_autostart_command(r"C:\Program Files\GuihzzyLiveBypass\app.exe");
        assert_eq!(cmd, r#""C:\Program Files\GuihzzyLiveBypass\app.exe" --minimized"#);
    }
}

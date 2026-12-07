use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

use sysinfo::System;

use crate::models::DiscordDetection;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

const KNOWN_VARIANTS: [(&str, &str); 5] = [
    ("Discord", "Discord"),
    ("DiscordPTB", "DiscordPTB"),
    ("DiscordCanary", "DiscordCanary"),
    ("DiscordDevelopment", "DiscordDevelopment"),
    ("Vesktop", "Vesktop"),
];

#[derive(Debug, Clone)]
pub struct DiscordInstall {
    pub flavour: String,
    pub exe_path: PathBuf,
    pub app_dir: PathBuf,
    pub root_dir: PathBuf,
    pub root_exe_path: Option<PathBuf>,
    pub update_exe_path: Option<PathBuf>,
}

fn parse_app_version(dir: &Path) -> Vec<u64> {
    dir.file_name()
        .and_then(|n| n.to_str())
        .and_then(|n| n.strip_prefix("app-"))
        .map(|ver| {
            ver.split('.')
                .filter_map(|part| part.parse::<u64>().ok())
                .collect()
        })
        .unwrap_or_default()
}

pub fn find_latest_install_in_root(root: &Path, flavour: &str) -> Option<DiscordInstall> {
    if !root.exists() {
        return None;
    }

    let root_exe = root.join(format!("{flavour}.exe"));
    let update_candidate = root.join("Update.exe");

    // Squirrel / modern Discord keeps versioned `app-X.Y.Z/<Flavour>.exe` alongside a root
    // updater stub (`<Flavour>.exe` / `Update.exe`). Always prefer the newest `app-*` binary.
    let mut app_dirs: Vec<PathBuf> = fs::read_dir(root)
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.is_dir()
                && p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with("app-"))
                && p.join(format!("{flavour}.exe")).is_file()
        })
        .collect();

    app_dirs.sort_by(|a, b| {
        parse_app_version(a)
            .cmp(&parse_app_version(b))
            .then_with(|| a.cmp(b))
    });

    if let Some(best_dir) = app_dirs.pop() {
        let exe_path = best_dir.join(format!("{flavour}.exe"));
        return Some(DiscordInstall {
            flavour: flavour.to_string(),
            exe_path,
            app_dir: best_dir,
            root_dir: root.to_path_buf(),
            root_exe_path: root_exe.is_file().then_some(root_exe),
            update_exe_path: update_candidate.is_file().then_some(update_candidate),
        });
    }

    if root_exe.is_file() {
        return Some(DiscordInstall {
            flavour: flavour.to_string(),
            exe_path: root_exe,
            app_dir: root.to_path_buf(),
            root_dir: root.to_path_buf(),
            root_exe_path: None,
            update_exe_path: update_candidate.is_file().then_some(update_candidate),
        });
    }

    None
}

pub fn discover_discord_installs() -> Vec<DiscordInstall> {
    let mut installs = Vec::new();
    let Some(local_app_data) = dirs::data_local_dir() else {
        return installs;
    };

    for (flavour, folder) in KNOWN_VARIANTS {
        let candidates = [
            local_app_data.join(folder),
            local_app_data.join("Programs").join(folder),
        ];
        for root in candidates {
            if let Some(inst) = find_latest_install_in_root(&root, flavour) {
                installs.push(inst);
                break;
            }
        }
    }

    installs
}

pub fn build_allowed_apps_targets(configured_apps: &[String]) -> Vec<String> {
    let mut set = BTreeSet::new();
    let installs = discover_discord_installs();

    for app in configured_apps {
        let trimmed = app.trim();
        if trimmed.is_empty() {
            continue;
        }
        let base = trimmed
            .strip_suffix(".exe")
            .or_else(|| trimmed.strip_suffix(".EXE"))
            .unwrap_or(trimmed);

        set.insert(format!("{base}.exe"));
        set.insert(base.to_string());

        for inst in &installs {
            if inst.flavour.eq_ignore_ascii_case(base) {
                set.insert(inst.exe_path.to_string_lossy().to_string());
                set.insert(inst.app_dir.to_string_lossy().to_string());
                set.insert(inst.root_dir.to_string_lossy().to_string());
                if let Some(ref root_exe) = inst.root_exe_path {
                    set.insert(root_exe.to_string_lossy().to_string());
                }
                if let Some(ref upd) = inst.update_exe_path {
                    set.insert(upd.to_string_lossy().to_string());
                }
            }
        }
    }

    if set.is_empty() {
        set.insert("Discord.exe".to_string());
        set.insert("Discord".to_string());
    }

    set.into_iter().collect()
}

pub fn detect_discord() -> DiscordDetection {
    let mut sys = System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);

    let mut running = BTreeSet::new();
    for process in sys.processes().values() {
        let name = process.name().to_string_lossy();
        let lower = name.to_ascii_lowercase();
        for (proc_base, _) in KNOWN_VARIANTS {
            let target = format!("{}.exe", proc_base.to_ascii_lowercase());
            if lower == target || lower == proc_base.to_ascii_lowercase() {
                running.insert(proc_base.to_string());
            }
        }
    }

    let installed = discover_discord_installs()
        .into_iter()
        .map(|i| i.flavour)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();

    DiscordDetection {
        running_processes: running.into_iter().collect(),
        installed_variants: installed,
    }
}

fn kill_discord_updaters() {
    let mut sys = System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);

    for (pid, proc_info) in sys.processes() {
        let name = proc_info.name().to_string_lossy().to_ascii_lowercase();
        if name == "update.exe" {
            let is_discord_updater = proc_info
                .exe()
                .map(|p| p.to_string_lossy().to_ascii_lowercase().contains("discord"))
                .unwrap_or(false);
            if is_discord_updater {
                let mut cmd = Command::new("taskkill");
                #[cfg(target_os = "windows")]
                cmd.creation_flags(CREATE_NO_WINDOW);
                cmd.args(["/F", "/T", "/PID", &pid.as_u32().to_string()]);
                let _ = cmd.output();
            }
        }
    }
}

pub fn stop_running_discord(allowed_apps: &[String]) -> Vec<String> {
    let detection = detect_discord();
    let mut stopped = Vec::new();

    for proc_name in detection.running_processes {
        let is_allowed = allowed_apps.iter().any(|a| {
            let clean = a
                .trim()
                .strip_suffix(".exe")
                .or_else(|| a.trim().strip_suffix(".EXE"))
                .unwrap_or(a.trim());
            clean.eq_ignore_ascii_case(&proc_name)
        });
        if !is_allowed {
            continue;
        }

        let mut cmd = Command::new("taskkill");
        #[cfg(target_os = "windows")]
        cmd.creation_flags(CREATE_NO_WINDOW);
        cmd.args(["/F", "/T", "/IM", &format!("{proc_name}.exe")]);
        if cmd.output().is_ok_and(|o| o.status.success()) {
            stopped.push(proc_name);
        }
    }

    kill_discord_updaters();

    // Give Squirrel/Electron helper processes a moment to exit completely
    for _ in 0..12 {
        let still_up = detect_discord().running_processes;
        if still_up
            .iter()
            .all(|p| !stopped.iter().any(|s| s.eq_ignore_ascii_case(p)))
        {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
        kill_discord_updaters();
    }

    stopped
}

fn is_variant_running(variant: &str) -> bool {
    detect_discord()
        .running_processes
        .iter()
        .any(|p| p.eq_ignore_ascii_case(variant))
}

fn spawn_and_verify_variant(
    exe: &Path,
    args: &[String],
    cwd: &Path,
    variant: &str,
) -> bool {
    let mut cmd = Command::new(exe);
    cmd.args(args)
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    // Important: Do NOT pass CREATE_NO_WINDOW or DETACHED_PROCESS when launching GUI Electron apps
    // on Windows; either can suppress window creation or cause Squirrel helpers to exit early.
    let Ok(mut child) = cmd.spawn() else {
        return false;
    };

    for _ in 0..14 {
        std::thread::sleep(std::time::Duration::from_millis(150));
        if is_variant_running(variant) {
            return true;
        }
        if let Ok(Some(_)) = child.try_wait() {
            // Updater wrappers (`Discord.exe` root stub / `Update.exe`) exit 0 right after spawning
            // the `app-*/Discord.exe` child; wait briefly for the child process to appear.
            for _ in 0..10 {
                std::thread::sleep(std::time::Duration::from_millis(150));
                if is_variant_running(variant) {
                    return true;
                }
            }
            return false;
        }
    }

    is_variant_running(variant)
}

pub fn relaunch_discord_variants(variants: &[String]) -> Vec<String> {
    let mut launched = Vec::new();
    let installs = discover_discord_installs();

    for variant in variants {
        if let Some(inst) = installs
            .iter()
            .find(|i| i.flavour.eq_ignore_ascii_case(variant))
        {
            // 1) Direct versioned binary (`app-X.Y.Z/Discord.exe`) enters WireSock split-tunnel immediately.
            if spawn_and_verify_variant(&inst.exe_path, &[], &inst.app_dir, variant) {
                launched.push(variant.clone());
                continue;
            }

            // 2) Root updater launcher (`%LocalAppData%\Discord\Discord.exe`).
            if let Some(ref root_exe) = inst.root_exe_path {
                if spawn_and_verify_variant(root_exe, &[], &inst.root_dir, variant) {
                    launched.push(variant.clone());
                    continue;
                }
            }

            // 3) Squirrel Update.exe `--processStart <Flavour>.exe`.
            if let Some(ref update_exe) = inst.update_exe_path {
                let args = vec!["--processStart".to_string(), format!("{variant}.exe")];
                if spawn_and_verify_variant(update_exe, &args, &inst.root_dir, variant) {
                    launched.push(variant.clone());
                    continue;
                }
            }
        } else if let Some(local_app_data) = dirs::data_local_dir() {
            let root = local_app_data.join(variant);
            let update_exe = root.join("Update.exe");
            if update_exe.is_file() {
                let args = vec!["--processStart".to_string(), format!("{variant}.exe")];
                if spawn_and_verify_variant(&update_exe, &args, &root, variant) {
                    launched.push(variant.clone());
                }
            }
        }
    }

    launched
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_latest_install_prefers_newest_versioned_app_dir_over_root_stub() {
        let base = std::env::temp_dir().join(format!("golive-discord-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);

        let old_dir = base.join("app-1.0.999");
        let new_dir = base.join("app-1.0.10000");
        fs::create_dir_all(&old_dir).unwrap();
        fs::create_dir_all(&new_dir).unwrap();

        fs::write(base.join("Discord.exe"), b"stub").unwrap();
        fs::write(base.join("Update.exe"), b"updater").unwrap();
        fs::write(old_dir.join("Discord.exe"), b"old").unwrap();
        fs::write(new_dir.join("Discord.exe"), b"new").unwrap();

        let install = find_latest_install_in_root(&base, "Discord")
            .expect("should detect versioned Discord install");

        assert_eq!(install.app_dir, new_dir);
        assert_eq!(install.exe_path, new_dir.join("Discord.exe"));
        assert_eq!(install.root_exe_path, Some(base.join("Discord.exe")));
        assert_eq!(install.update_exe_path, Some(base.join("Update.exe")));

        let _ = fs::remove_dir_all(&base);
    }
}

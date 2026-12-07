use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::models::AppSettings;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredProtonCredentials {
    pub uid: String,
    pub access_token: String,
    pub refresh_token: String,
    pub username: String,
    pub tier: i32,
}

pub fn app_data_dir() -> Result<PathBuf, AppError> {
    let base = dirs::config_dir()
        .or_else(dirs::data_local_dir)
        .ok_or_else(|| AppError::Config("Diretório AppData indisponível".into()))?;
    let dir = base.join("GuihzzyLiveBypass");
    if !dir.exists() {
        fs::create_dir_all(&dir)?;
    }
    Ok(dir)
}

pub fn runtime_conf_path() -> Result<PathBuf, AppError> {
    Ok(app_data_dir()?.join("active-discord-bypass.conf"))
}

fn settings_path() -> Result<PathBuf, AppError> {
    Ok(app_data_dir()?.join("settings.json"))
}

fn proton_session_path() -> Result<PathBuf, AppError> {
    Ok(app_data_dir()?.join("proton-session.dpapi"))
}

pub fn load_settings() -> Result<AppSettings, AppError> {
    let path = settings_path()?;
    if !path.exists() {
        return Ok(AppSettings::default());
    }
    let raw = fs::read_to_string(&path)?;
    match serde_json::from_str::<AppSettings>(&raw) {
        Ok(settings) => Ok(settings),
        Err(_) => Ok(AppSettings::default()),
    }
}

pub fn save_settings(settings: &AppSettings) -> Result<(), AppError> {
    let path = settings_path()?;
    let json = serde_json::to_string_pretty(settings)?;
    fs::write(path, json)?;
    Ok(())
}

#[cfg(windows)]
mod dpapi {
    use std::ffi::c_void;
    use std::ptr;

    use crate::error::AppError;

    #[repr(C)]
    struct DataBlob {
        cb_data: u32,
        pb_data: *mut u8,
    }

    const CRYPTPROTECT_UI_FORBIDDEN: u32 = 0x1;

    #[link(name = "crypt32")]
    extern "system" {
        fn CryptProtectData(
            p_data_in: *const DataBlob,
            sz_data_descr: *const u16,
            p_optional_entropy: *const DataBlob,
            pv_reserved: *mut c_void,
            p_prompt_struct: *mut c_void,
            dw_flags: u32,
            p_data_out: *mut DataBlob,
        ) -> i32;

        fn CryptUnprotectData(
            p_data_in: *const DataBlob,
            ppsz_data_descr: *mut *mut u16,
            p_optional_entropy: *const DataBlob,
            pv_reserved: *mut c_void,
            p_prompt_struct: *mut c_void,
            dw_flags: u32,
            p_data_out: *mut DataBlob,
        ) -> i32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn LocalFree(h_mem: *mut c_void) -> *mut c_void;
    }

    pub fn protect(plaintext: &[u8]) -> Result<Vec<u8>, AppError> {
        let in_blob = DataBlob {
            cb_data: u32::try_from(plaintext.len())
                .map_err(|_| AppError::Vault("Sessão excede o tamanho máximo suportado.".into()))?,
            pb_data: plaintext.as_ptr() as *mut u8,
        };
        let mut out_blob = DataBlob {
            cb_data: 0,
            pb_data: ptr::null_mut(),
        };

        // SAFETY: `in_blob` points to valid memory for the duration of this synchronous Win32 call,
        // and any allocated `out_blob.pb_data` is freed below with `LocalFree`.
        let ok = unsafe {
            CryptProtectData(
                &in_blob,
                ptr::null(),
                ptr::null(),
                ptr::null_mut(),
                ptr::null_mut(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out_blob,
            )
        };

        if ok == 0 {
            return Err(AppError::Vault(format!(
                "Falha ao proteger sessão no cofre Windows (DPAPI): {}",
                std::io::Error::last_os_error()
            )));
        }

        let protected = if out_blob.pb_data.is_null() || out_blob.cb_data == 0 {
            Vec::new()
        } else {
            // SAFETY: `CryptProtectData` succeeded and guarantees `out_blob` is valid for `cb_data` bytes.
            let bytes = unsafe {
                std::slice::from_raw_parts(out_blob.pb_data, out_blob.cb_data as usize).to_vec()
            };
            unsafe {
                LocalFree(out_blob.pb_data as *mut c_void);
            }
            bytes
        };

        Ok(protected)
    }

    pub fn unprotect(ciphertext: &[u8]) -> Result<Vec<u8>, AppError> {
        let in_blob = DataBlob {
            cb_data: u32::try_from(ciphertext.len())
                .map_err(|_| AppError::Vault("Arquivo de sessão inválido.".into()))?,
            pb_data: ciphertext.as_ptr() as *mut u8,
        };
        let mut out_blob = DataBlob {
            cb_data: 0,
            pb_data: ptr::null_mut(),
        };

        // SAFETY: `in_blob` points to valid memory for the duration of this synchronous Win32 call,
        // and any allocated `out_blob.pb_data` is freed below with `LocalFree`.
        let ok = unsafe {
            CryptUnprotectData(
                &in_blob,
                ptr::null_mut(),
                ptr::null(),
                ptr::null_mut(),
                ptr::null_mut(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out_blob,
            )
        };

        if ok == 0 {
            return Err(AppError::Vault(format!(
                "Falha ao descriptografar sessão no cofre Windows (DPAPI): {}",
                std::io::Error::last_os_error()
            )));
        }

        let plaintext = if out_blob.pb_data.is_null() || out_blob.cb_data == 0 {
            Vec::new()
        } else {
            // SAFETY: `CryptUnprotectData` succeeded and guarantees `out_blob` is valid for `cb_data` bytes.
            let bytes = unsafe {
                std::slice::from_raw_parts(out_blob.pb_data, out_blob.cb_data as usize).to_vec()
            };
            unsafe {
                LocalFree(out_blob.pb_data as *mut c_void);
            }
            bytes
        };

        Ok(plaintext)
    }
}

#[cfg(not(windows))]
mod dpapi {
    use crate::error::AppError;

    pub fn protect(plaintext: &[u8]) -> Result<Vec<u8>, AppError> {
        Ok(plaintext.to_vec())
    }

    pub fn unprotect(ciphertext: &[u8]) -> Result<Vec<u8>, AppError> {
        Ok(ciphertext.to_vec())
    }
}

pub fn save_proton_session_to(
    path: &Path,
    creds: &StoredProtonCredentials,
) -> Result<(), AppError> {
    if let Some(parent) = path.parent() {
        if !parent.exists() {
            fs::create_dir_all(parent)?;
        }
    }
    let payload = serde_json::to_vec(creds)?;
    let encrypted = dpapi::protect(&payload)?;
    let tmp_path = path.with_extension("dpapi.tmp");
    fs::write(&tmp_path, encrypted)?;
    fs::rename(&tmp_path, path)?;
    Ok(())
}

pub fn load_proton_session_from(
    path: &Path,
) -> Result<Option<StoredProtonCredentials>, AppError> {
    if !path.exists() {
        return Ok(None);
    }
    let encrypted = fs::read(path)?;
    if encrypted.is_empty() {
        return Ok(None);
    }
    let decrypted = dpapi::unprotect(&encrypted)?;
    let parsed = serde_json::from_slice::<StoredProtonCredentials>(&decrypted)?;
    Ok(Some(parsed))
}

pub fn clear_proton_session_at(path: &Path) -> Result<(), AppError> {
    if path.exists() {
        fs::remove_file(path)?;
    }
    let tmp_path = path.with_extension("dpapi.tmp");
    if tmp_path.exists() {
        let _ = fs::remove_file(tmp_path);
    }
    Ok(())
}

pub fn save_proton_session(creds: &StoredProtonCredentials) -> Result<(), AppError> {
    let path = proton_session_path()?;
    save_proton_session_to(&path, creds)
}

pub fn load_proton_session() -> Result<Option<StoredProtonCredentials>, AppError> {
    let path = proton_session_path()?;
    load_proton_session_from(&path)
}

pub fn clear_proton_session() -> Result<(), AppError> {
    let path = proton_session_path()?;
    clear_proton_session_at(&path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dpapi_roundtrip_persists_large_proton_tokens_and_clears() {
        let temp_dir = std::env::temp_dir().join(format!(
            "golive-vault-test-{}",
            std::process::id()
        ));
        let path = temp_dir.join("proton-session.dpapi");
        let _ = clear_proton_session_at(&path);

        let creds = StoredProtonCredentials {
            uid: "uid-1234567890".to_string(),
            access_token: "jwt-".to_string() + &"a".repeat(3200),
            refresh_token: "ref-".to_string() + &"b".repeat(256),
            username: "guilherme@example.com".to_string(),
            tier: 2,
        };

        save_proton_session_to(&path, &creds).expect("save should succeed");
        let raw_on_disk = fs::read(&path).expect("encrypted blob should exist on disk");
        assert!(
            !raw_on_disk
                .windows(creds.access_token.len())
                .any(|w| w == creds.access_token.as_bytes()),
            "session file on Windows must be DPAPI encrypted, not plaintext"
        );

        let loaded = load_proton_session_from(&path)
            .expect("load should succeed")
            .expect("session should be present");
        assert_eq!(loaded, creds);

        clear_proton_session_at(&path).expect("clear should succeed");
        assert_eq!(load_proton_session_from(&path).expect("load after clear"), None);
        let _ = fs::remove_dir_all(&temp_dir);
    }
}

use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

use serde::{Deserialize, Serialize};
use windows::{
    Win32::{
        Foundation::{HLOCAL, LocalFree},
        Security::Cryptography::{
            CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
        },
    },
    core::PCWSTR,
};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct TokenEntry {
    pub id: String,
    pub name: String,
    pub value: String,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Vault {
    pub active_id: Option<String>,
    pub tokens: Vec<TokenEntry>,
}

impl Vault {
    pub fn active(&self) -> Option<&TokenEntry> {
        self.active_id
            .as_ref()
            .and_then(|id| self.tokens.iter().find(|token| &token.id == id))
            .or_else(|| self.tokens.first())
    }

    pub fn set_active(&mut self, id: &str) {
        if self.tokens.iter().any(|token| token.id == id) {
            self.active_id = Some(id.to_owned());
        }
    }

    pub fn add(&mut self, name: String, value: String) -> String {
        let id = new_token_id();
        self.tokens.push(TokenEntry {
            id: id.clone(),
            name,
            value,
        });
        self.active_id = Some(id.clone());
        id
    }

    pub fn remove(&mut self, id: &str) {
        self.tokens.retain(|token| token.id != id);
        if self.active_id.as_deref() == Some(id) {
            self.active_id = self.tokens.first().map(|token| token.id.clone());
        }
    }
}

static TOKEN_COUNTER: AtomicU64 = AtomicU64::new(0);

fn new_token_id() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or_default();
    format!(
        "{nanos:x}-{:x}",
        TOKEN_COUNTER.fetch_add(1, Ordering::Relaxed)
    )
}

pub struct VaultStore {
    path: PathBuf,
}

impl Default for VaultStore {
    fn default() -> Self {
        Self::new()
    }
}

impl VaultStore {
    pub fn new() -> Self {
        Self::at(crate::settings::config_dir().join("tokens.dat"))
    }

    pub fn at(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn load(&self) -> (Vault, Option<String>) {
        if !self.path.is_file() {
            return (Vault::default(), None);
        }
        let bytes = match fs::read(&self.path) {
            Ok(bytes) => bytes,
            Err(error) => {
                return (
                    Vault::default(),
                    Some(format!("Token 文件读取失败：{error}")),
                );
            }
        };
        let plain = match unprotect(&bytes) {
            Ok(plain) => plain,
            Err(error) => {
                return (
                    Vault::default(),
                    Some(self.backup(&format!(
                        "Token 文件无法用当前 Windows 用户解密，已备份原文件：{error}"
                    ))),
                );
            }
        };
        match serde_json::from_slice::<Vault>(&plain) {
            Ok(mut vault) => {
                if vault.active().is_none() {
                    vault.active_id = None;
                }
                (vault, None)
            }
            Err(error) => (
                Vault::default(),
                Some(self.backup(&format!("Token 文件内容损坏，已备份原文件：{error}"))),
            ),
        }
    }

    fn backup(&self, message: &str) -> String {
        let stamp = time::OffsetDateTime::now_utc().unix_timestamp();
        let backup = self.path.with_extension(format!("dat.bak-{stamp}"));
        let result = fs::rename(&self.path, &backup);
        match result {
            Ok(()) => format!("{message}（{}）", backup.display()),
            Err(error) => format!("{message}；备份失败：{error}"),
        }
    }

    pub fn save(&self, vault: &Vault) -> anyhow::Result<()> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_vec(vault)?;
        let cipher = protect(&json)?;
        let temp = self.path.with_extension("dat.tmp");
        fs::write(&temp, cipher)?;
        fs::rename(&temp, &self.path)?;
        Ok(())
    }
}

fn protect(data: &[u8]) -> anyhow::Result<Vec<u8>> {
    let input = CRYPT_INTEGER_BLOB {
        cbData: data.len() as u32,
        pbData: data.as_ptr() as *mut u8,
    };
    let mut output = CRYPT_INTEGER_BLOB::default();
    unsafe {
        CryptProtectData(
            &input,
            PCWSTR::null(),
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut output,
        )?;
    }
    let bytes =
        unsafe { std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec() };
    unsafe {
        let _ = LocalFree(Some(HLOCAL(output.pbData as *mut core::ffi::c_void)));
    }
    Ok(bytes)
}

fn unprotect(data: &[u8]) -> anyhow::Result<Vec<u8>> {
    let input = CRYPT_INTEGER_BLOB {
        cbData: data.len() as u32,
        pbData: data.as_ptr() as *mut u8,
    };
    let mut output = CRYPT_INTEGER_BLOB::default();
    unsafe {
        CryptUnprotectData(
            &input,
            None,
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut output,
        )?;
    }
    let bytes =
        unsafe { std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec() };
    unsafe {
        let _ = LocalFree(Some(HLOCAL(output.pbData as *mut core::ffi::c_void)));
    }
    Ok(bytes)
}

pub fn write_temp_vault(path: &Path, vault: &Vault) -> anyhow::Result<()> {
    let store = VaultStore::at(path.to_owned());
    store.save(vault)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dpapi_round_trips_arbitrary_bytes() {
        let plain = b"hello github token \x00\xff";
        let cipher = protect(plain).unwrap();
        assert_ne!(cipher, plain);
        assert_eq!(unprotect(&cipher).unwrap(), plain);
    }

    #[test]
    fn vault_round_trips_through_dpapi() {
        let path =
            std::env::temp_dir().join(format!("github-fork-sync-vault-{}.dat", std::process::id()));
        let store = VaultStore::at(path.clone());
        let mut vault = Vault::default();
        let id = vault.add("work".into(), "ghp_1234567890abcdef".into());
        vault.set_active(&id);
        store.save(&vault).unwrap();
        let (loaded, warning) = store.load();
        assert!(warning.is_none());
        assert_eq!(loaded.tokens.len(), 1);
        assert_eq!(loaded.active().unwrap().name, "work");
        let _ = fs::remove_file(path);
    }

    #[test]
    fn deleting_the_active_token_selects_the_next_one() {
        let mut vault = Vault::default();
        let first = vault.add("a".into(), "1".into());
        let second = vault.add("b".into(), "2".into());
        vault.set_active(&second);
        vault.remove(&second);
        assert_eq!(vault.active_id.as_deref(), Some(first.as_str()));
        assert_eq!(vault.tokens.len(), 1);
    }
}

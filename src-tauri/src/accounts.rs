use md5::{Digest, Md5};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::util;

#[derive(Clone, Serialize, Deserialize)]
pub struct Account {
    #[serde(rename = "type")]
    pub kind: String,
    pub username: String,
    pub uuid: String,
    #[serde(default)]
    pub access_token: String,
    #[serde(default)]
    pub refresh_token: Option<String>,
    #[serde(default)]
    pub xuid: Option<String>,
    #[serde(default)]
    pub expires_at: u64,
}

fn account_path() -> PathBuf {
    util::data_root().join("account.json")
}

pub fn load_current() -> Result<Option<Account>, String> {
    let path = account_path();
    if !path.exists() {
        return Ok(None);
    }
    let raw = std::fs::read_to_string(&path)
        .map_err(|e| format!("Hesap bilgisi okunamadı ({}): {e}", path.display()))?;
    Ok(serde_json::from_str(&raw).ok())
}

pub fn save_current(account: &Account) -> Result<(), String> {
    util::ensure_dir(&util::data_root())?;
    let raw = serde_json::to_string_pretty(account)
        .map_err(|e| format!("Hesap bilgisi serileştirilemedi: {e}"))?;
    std::fs::write(account_path(), raw).map_err(|e| format!("Hesap bilgisi yazılamadı: {e}"))
}

pub fn clear() -> Result<(), String> {
    let path = account_path();
    if path.exists() {
        std::fs::remove_file(path).map_err(|e| format!("Hesap bilgisi silinemedi: {e}"))?;
    }
    Ok(())
}

pub fn offline_uuid(username: &str) -> String {
    let mut bytes: [u8; 16] = Md5::digest(format!("OfflinePlayer:{username}").as_bytes()).into();
    bytes[6] = (bytes[6] & 0x0f) | 0x30;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    uuid::Uuid::from_bytes(bytes).to_string()
}

pub fn offline_account(username: &str) -> Account {
    Account {
        kind: "offline".to_string(),
        username: username.to_string(),
        uuid: offline_uuid(username),
        access_token: "0".to_string(),
        refresh_token: None,
        xuid: None,
        expires_at: 0,
    }
}

pub fn is_valid_username(username: &str) -> bool {
    let len = username.chars().count();
    (3..=16).contains(&len)
        && username
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_')
}

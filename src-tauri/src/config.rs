use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::util;

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LauncherConfig {
    pub launcher_name: String,
    pub server_address: String,
    pub minecraft_version: String,
    pub loader: String,
    pub loader_version: String,
    pub modpack_url: String,
    pub news_url: String,
    pub update_url: String,
    pub microsoft_client_id: String,
    pub server_status_url: String,
    pub ram_mb: u32,
    pub java_path: String,
    pub game_dir: String,
}

impl Default for LauncherConfig {
    fn default() -> Self {
        Self {
            launcher_name: "Ply Launcher".to_string(),
            server_address: "acted-tumor.tun.ply.gg".to_string(),
            minecraft_version: "1.21.1".to_string(),
            loader: "neoforge".to_string(),
            loader_version: "21.1.243".to_string(),
            modpack_url: "bundled:create-fly-high".to_string(),
            news_url: String::new(),
            update_url: String::new(),
            microsoft_client_id: String::new(),
            server_status_url: "https://api.mcsrvstat.us/3/".to_string(),
            ram_mb: 3072,
            java_path: String::new(),
            game_dir: String::new(),
        }
    }
}

pub fn config_path() -> PathBuf {
    util::data_root().join("config.json")
}

pub fn load_config() -> Result<LauncherConfig, String> {
    let path = config_path();
    if !path.exists() {
        return Ok(LauncherConfig::default());
    }
    let raw = std::fs::read_to_string(&path)
        .map_err(|e| format!("Ayarlar okunamadı ({}): {e}", path.display()))?;
    let raw = raw.trim_start_matches('\u{feff}');
    Ok(serde_json::from_str(raw).unwrap_or_default())
}

pub fn save_config_to_disk(config: &LauncherConfig) -> Result<(), String> {
    util::ensure_dir(&util::data_root())?;
    let raw = serde_json::to_string_pretty(config)
        .map_err(|e| format!("Ayarlar serileştirilemedi: {e}"))?;
    std::fs::write(config_path(), raw).map_err(|e| format!("Ayarlar yazılamadı: {e}"))
}

pub fn game_dir(config: &LauncherConfig) -> Result<PathBuf, String> {
    let dir = if config.game_dir.trim().is_empty() {
        util::data_root().join("game")
    } else {
        PathBuf::from(config.game_dir.trim())
    };
    util::ensure_dir(&dir)?;
    Ok(dir)
}

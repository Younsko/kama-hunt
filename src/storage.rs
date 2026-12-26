use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

pub const DEFAULT_DBI_API_URL: &str = "https://api.dofusbatteriesincluded.fr";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub always_on_top: bool,
    pub auto_copy_travel: bool,
    pub live_worldgraph_check: bool,
    pub api_base_url: String,
    pub overlay_opacity: f32,
    pub dock_margin_px: f32,
    pub custom_clues_path: Option<String>,
    #[serde(default = "default_win_w")]
    pub window_width: f32,
    #[serde(default = "default_win_h")]
    pub window_height: f32,
}

fn default_win_w() -> f32 {
    356.0
}

fn default_win_h() -> f32 {
    520.0
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            always_on_top: true,
            auto_copy_travel: true,
            live_worldgraph_check: true,
            api_base_url: DEFAULT_DBI_API_URL.to_string(),
            overlay_opacity: 0.96,
            dock_margin_px: 12.0,
            custom_clues_path: None,
            window_width: default_win_w(),
            window_height: default_win_h(),
        }
    }
}

pub fn data_dir() -> PathBuf {
    if let Some(proj) = ProjectDirs::from("fr", "kamahunt", "kama-hunt") {
        let dir = proj.data_local_dir().to_path_buf();
        let _ = fs::create_dir_all(&dir);
        dir
    } else {
        let dir = PathBuf::from(".kama-hunt");
        let _ = fs::create_dir_all(&dir);
        dir
    }
}

pub fn clues_cache_path() -> PathBuf {
    data_dir().join("clues_cache.json")
}

pub fn custom_clues_path() -> PathBuf {
    data_dir().join("custom_clues.json")
}

pub fn sessions_path() -> PathBuf {
    data_dir().join("sessions.json")
}

pub fn settings_path() -> PathBuf {
    data_dir().join("settings.json")
}

pub fn load_settings() -> AppSettings {
    let path = settings_path();
    fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_settings(settings: &AppSettings) {
    let path = settings_path();
    if let Ok(json) = serde_json::to_string_pretty(settings) {
        let _ = fs::write(path, json);
    }
}

//! Everything the app remembers, in one `settings.json`.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Saved {
    pub settings: Settings,
    pub projects: Vec<SavedProject>,
}

/// An empty folder means "use the default".
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub dist_root: String,
    pub target_dir: String,
    pub quick: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedProject {
    pub path: String,
    pub last_run: Option<LastRun>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct LastRun {
    pub ok: bool,
    pub artifact: Option<String>,
}

impl Saved {
    pub fn read(handle: &AppHandle) -> Result<Self, String> {
        let file = file(handle)?;
        if !file.exists() {
            return Ok(Self::default());
        }
        let text = fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        serde_json::from_str(&text).map_err(|e| format!("{}: {e}", file.display()))
    }

    pub fn write(&self, handle: &AppHandle) -> Result<(), String> {
        let file = file(handle)?;
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        fs::create_dir_all(file.parent().expect("settings.json is in a folder"))
            .and_then(|()| fs::write(&file, text))
            .map_err(|e| format!("couldn't save {}: {e}", file.display()))
    }
}

fn file(handle: &AppHandle) -> Result<PathBuf, String> {
    let dir = handle.path().app_config_dir().map_err(|e| e.to_string())?;
    Ok(dir.join("settings.json"))
}

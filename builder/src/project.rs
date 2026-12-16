use crate::shell::{self, WebApp};
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

/// Read fresh from the folder each time, so it never goes stale.
pub struct Project {
    pub name: String,
    pub version: String,
    pub branch: String,
    /// Set when there's no Tauri in the project, so it needs wrapping.
    pub web: Option<WebApp>,
}

impl Project {
    pub fn read(folder: &Path) -> Result<Self, String> {
        let package = json(&folder.join("package.json")).unwrap_or_default();
        let text = |value: &Value| value.as_str().map(str::to_string);
        let branch = fs::read_to_string(folder.join(".git").join("HEAD"))
            .ok()
            .and_then(|head| Some(head.trim().strip_prefix("ref: refs/heads/")?.to_string()))
            .unwrap_or_default();

        let config = folder.join("src-tauri").join("tauri.conf.json");
        if config.is_file() {
            let config = json(&config)?;
            return Ok(Self {
                name: text(&config["productName"])
                    .or_else(|| text(&package["name"]))
                    .unwrap_or_else(|| folder_name(folder)),
                // Tauri also accepts a path to a package.json here.
                version: text(&config["version"])
                    .filter(|version| !version.ends_with(".json"))
                    .or_else(|| text(&package["version"]))
                    .unwrap_or_default(),
                branch,
                web: None,
            });
        }

        let html = fs::read_to_string(folder.join("index.html"));
        if package["scripts"]["build"].is_null() || html.is_err() {
            return Err(format!("No Tauri or Vite project in {}", folder.display()));
        }
        let id = text(&package["name"]).unwrap_or_else(|| folder_name(folder));
        let web = WebApp {
            name: shell::title(&html.unwrap_or_default()).unwrap_or_else(|| id.clone()),
            version: text(&package["version"]).unwrap_or_else(|| "0.1.0".into()),
            package: id,
        };
        Ok(Self {
            name: web.name.clone(),
            version: web.version.clone(),
            branch,
            web: Some(web),
        })
    }
}

pub fn folder_name(folder: &Path) -> String {
    folder
        .file_name()
        .map_or_else(|| "project".into(), |name| name.to_string_lossy().into())
}

fn json(path: &Path) -> Result<Value, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

/// Accepts what people paste: quotes from "Copy as path", and WSL's `/mnt/d/app`.
pub fn parse_path(path: &str) -> PathBuf {
    let path = path.trim().trim_matches('"');
    if cfg!(windows) {
        windows_path(path)
    } else {
        PathBuf::from(path)
    }
}

fn windows_path(path: &str) -> PathBuf {
    if let Some(rest) = path.strip_prefix("/mnt/") {
        let (drive, tail) = rest.split_once('/').unwrap_or((rest, ""));
        if drive.len() == 1 && drive.chars().all(|c| c.is_ascii_alphabetic()) {
            let drive = drive.to_ascii_uppercase();
            return PathBuf::from(format!("{drive}:\\{}", tail.replace('/', "\\")));
        }
    }
    PathBuf::from(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_wsl_mounts_only() {
        assert_eq!(
            windows_path("/mnt/d/Era5/app"),
            PathBuf::from("D:\\Era5\\app")
        );
        assert_eq!(windows_path("D:\\app"), PathBuf::from("D:\\app"));
        assert_eq!(windows_path("/mnt/wsl/app"), PathBuf::from("/mnt/wsl/app"));
    }
}

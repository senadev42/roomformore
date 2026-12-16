//! Wraps a web project's build in a small Tauri app, so the project itself
//! needs nothing from Tauri and is never written to.

use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};

/// The Tauri CLI the shell is built with, as web projects don't have one.
pub const CLI: &str = "@tauri-apps/cli@2.13.1";

const FILES: [(&str, &str); 4] = [
    ("Cargo.toml", include_str!("../shell/Cargo.toml")),
    ("Cargo.lock", include_str!("../shell/Cargo.lock")),
    ("build.rs", include_str!("../shell/build.rs")),
    ("src/main.rs", include_str!("../shell/src/main.rs")),
];

const PLAIN_ICON: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32"><rect width="32" height="32" rx="7" fill="#ebcd6b"/></svg>"##;

pub struct WebApp {
    pub name: String,
    pub version: String,
    /// The `name` in package.json.
    pub package: String,
}

/// Writes the shell into `dir`, showing the site in `site`.
pub fn write(dir: &Path, app: &WebApp, site: &Path) -> Result<(), String> {
    let tauri_dir = dir.join("src-tauri");
    for (file, text) in FILES {
        save(&tauri_dir.join(file), text.as_bytes())?;
    }
    copy_site(site, &dir.join("site"))?;
    let config = serde_json::to_string_pretty(&config(app)).map_err(|e| e.to_string())?;
    save(&tauri_dir.join("tauri.conf.json"), config.as_bytes())
}

fn config(app: &WebApp) -> Value {
    let id = slug(&app.package);
    json!({
        "productName": file_safe(&app.name),
        "version": app.version,
        "mainBinaryName": id,
        // The app's saved data lives under this, so it must stay the same between builds.
        "identifier": format!("dev.latentarbor.{id}"),
        // Must be relative: Tauri takes `D:\\...` for a URL and shows a file listing.
        "build": { "frontendDist": "../site" },
        "app": { "windows": [], "security": { "csp": null } },
        "bundle": {
            "active": true,
            "icon": [
                "icons/32x32.png",
                "icons/128x128.png",
                "icons/128x128@2x.png",
                "icons/icon.icns",
                "icons/icon.ico"
            ]
        }
    })
}

/// Replaces the last copy, so files from older builds don't linger.
fn copy_site(from: &Path, to: &Path) -> Result<(), String> {
    fn copy(from: &Path, to: &Path) -> std::io::Result<()> {
        fs::create_dir_all(to)?;
        for entry in fs::read_dir(from)? {
            let entry = entry?;
            let target = to.join(entry.file_name());
            if entry.file_type()?.is_dir() {
                copy(&entry.path(), &target)?;
            } else {
                fs::copy(entry.path(), target)?;
            }
        }
        Ok(())
    }
    if to.exists() {
        fs::remove_dir_all(to).map_err(|e| format!("couldn't clear {}: {e}", to.display()))?;
    }
    copy(from, to).map_err(|e| format!("couldn't copy {}: {e}", from.display()))
}

/// Saves the page's own icon, or a plain one, for `tauri icon` to convert.
pub fn write_icon(dir: &Path, site: &Path) -> Result<PathBuf, String> {
    let html = fs::read_to_string(site.join("index.html")).unwrap_or_default();
    let (extension, bytes) = icon_href(&html)
        .and_then(|href| read_icon(href, site))
        .unwrap_or(("svg", PLAIN_ICON.into()));
    let file = dir.join(format!("icon.{extension}"));
    save(&file, &bytes)?;
    Ok(file)
}

fn icon_href(html: &str) -> Option<&str> {
    html.split("<link").skip(1).find_map(|tag| {
        let rel = attribute(tag, "rel")?;
        rel.split_whitespace()
            .any(|word| word == "icon")
            .then(|| attribute(tag, "href"))?
    })
}

fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let (_, rest) = tag.split_once(&format!("{name}=\""))?;
    rest.split_once('"').map(|(value, _)| value)
}

/// Only SVG and PNG, which is what `tauri icon` accepts.
fn read_icon(href: &str, site: &Path) -> Option<(&'static str, Vec<u8>)> {
    if let Some(svg) = href.strip_prefix("data:image/svg+xml,") {
        return Some(("svg", percent_decode(svg)));
    }
    let path = href.trim_start_matches("./").trim_start_matches('/');
    let extension = ["svg", "png"]
        .into_iter()
        .find(|extension| path.ends_with(&format!(".{extension}")))?;
    Some((extension, fs::read(site.join(path)).ok()?))
}

fn percent_decode(text: &str) -> Vec<u8> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let escaped = (bytes[i] == b'%')
            .then(|| text.get(i + 1..i + 3))
            .flatten()
            .and_then(|hex| u8::from_str_radix(hex, 16).ok());
        out.push(escaped.unwrap_or(bytes[i]));
        i += if escaped.is_some() { 3 } else { 1 };
    }
    out
}

/// The contents of the page's `<title>`.
pub fn title(html: &str) -> Option<String> {
    let (_, rest) = html.split_once("<title>")?;
    let (title, _) = rest.split_once("</title>")?;
    Some(title.trim().to_string()).filter(|title| !title.is_empty())
}

/// Letters, digits and hyphens, starting with a letter.
fn slug(name: &str) -> String {
    let slug = name
        .to_lowercase()
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    if slug.starts_with(|c: char| c.is_ascii_alphabetic()) {
        slug
    } else {
        format!("app-{slug}")
    }
}

/// The name becomes a file name, where Windows forbids some characters.
fn file_safe(name: &str) -> String {
    let safe: String = name
        .chars()
        .map(|c| if r#"<>:"/\|?*"#.contains(c) { ' ' } else { c })
        .collect();
    safe.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Leaves unchanged files alone, so cargo doesn't rebuild for nothing.
fn save(file: &Path, bytes: &[u8]) -> Result<(), String> {
    if fs::read(file).is_ok_and(|current| current == bytes) {
        return Ok(());
    }
    fs::create_dir_all(file.parent().expect("shell files are in a folder"))
        .and_then(|()| fs::write(file, bytes))
        .map_err(|e| format!("couldn't write {}: {e}", file.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_an_inline_icon() {
        let html = r#"<link rel="preconnect" href="https://x.test" />
            <link rel="icon" href="data:image/svg+xml,%3Csvg a='1'/%3E" />"#;
        let (extension, bytes) = read_icon(icon_href(html).unwrap(), Path::new("")).unwrap();
        assert_eq!((extension, bytes.as_slice()), ("svg", &b"<svg a='1'/>"[..]));
        assert!(icon_href("<link rel=\"stylesheet\" href=\"a.css\">").is_none());
        assert!(read_icon("/favicon.ico", Path::new("")).is_none());
    }

    #[test]
    fn names_are_safe_to_use() {
        assert_eq!(slug("@me/My App_2"), "me-my-app-2");
        assert_eq!(slug("2048"), "app-2048");
        assert_eq!(file_safe("Vite: React/TS"), "Vite React TS");
        assert_eq!(title("<title> WeaveWork </title>").unwrap(), "WeaveWork");
    }
}

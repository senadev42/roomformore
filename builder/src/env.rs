//! Programs started from WSL get the Windows environment as it was when WSL
//! started, so anything installed since is missing. The registry is current.

use std::path::PathBuf;
use std::process::Command;

/// The process's own value wins; the registry fills in what it lacks.
pub fn var(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .or_else(|| registry::values(name).pop())
        .filter(|value| !value.is_empty())
}

/// Where things go that have no better place.
pub fn cache_dir() -> PathBuf {
    let base = var("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| Some(PathBuf::from(var("HOME")?).join(".cache")))
        .unwrap_or_else(std::env::temp_dir);
    base.join("roomformore")
}

pub fn refresh(command: &mut Command) {
    let mut path = registry::values("Path");
    if !path.is_empty() {
        path.extend(std::env::var("PATH"));
        command.env("PATH", path.join(";"));
    }
    if let Some(dir) = var("CARGO_TARGET_DIR") {
        command.env("CARGO_TARGET_DIR", dir);
    }
}

#[cfg(windows)]
mod registry {
    use winreg::RegKey;
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};

    /// The machine's value, then the user's.
    pub fn values(name: &str) -> Vec<String> {
        [
            (
                HKEY_LOCAL_MACHINE,
                r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment",
            ),
            (HKEY_CURRENT_USER, "Environment"),
        ]
        .into_iter()
        .filter_map(|(root, key)| {
            let key = RegKey::predef(root).open_subkey(key).ok()?;
            key.get_value::<String, _>(name).ok()
        })
        .map(|value| super::expand(&value))
        .collect()
    }
}

#[cfg(not(windows))]
mod registry {
    pub fn values(_name: &str) -> Vec<String> {
        Vec::new()
    }
}

/// Registry values can contain `%SystemRoot%`-style references.
#[cfg(any(windows, test))]
fn expand(value: &str) -> String {
    let mut out = String::new();
    let mut rest = value;
    while let Some((before, after)) = rest.split_once('%') {
        out.push_str(before);
        match after.split_once('%') {
            Some((name, tail)) if std::env::var(name).is_ok() => {
                out.push_str(&std::env::var(name).unwrap());
                rest = tail;
            }
            _ => {
                out.push('%');
                rest = after;
            }
        }
    }
    out + rest
}

#[cfg(test)]
mod tests {
    use super::expand;

    #[test]
    fn expands_known_variables_only() {
        let path = std::env::var("PATH").unwrap();
        assert_eq!(expand(r"%PATH%\bin"), format!(r"{path}\bin"));
        assert_eq!(expand("%RFM_NOPE%;100%"), "%RFM_NOPE%;100%");
    }
}

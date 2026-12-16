//! The build pipeline: check, pull, install, build, find the installer.

mod env;
mod package_manager;

use package_manager::PackageManager;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;

/// Builds the project in `folder` and returns the installers it produced.
/// `on_step` is called with each step's name as it starts.
pub fn build(folder: &Path, on_step: impl Fn(&str)) -> Result<Vec<PathBuf>, String> {
    let tauri_dir = folder.join("src-tauri");
    if !tauri_dir.join("tauri.conf.json").is_file() {
        return Err(format!(
            "{} isn't a Tauri project (no src-tauri/tauri.conf.json)",
            folder.display()
        ));
    }

    on_step("pull");
    refuse_if_dirty(folder)?;
    run(folder, "git", &["pull", "--ff-only"])?;

    // Read after the pull, which may have changed the lockfile.
    let pm = PackageManager::detect(folder)
        .ok_or("no lockfile found (npm, pnpm, yarn or bun), so I can't tell how to install")?;

    on_step("install");
    run(folder, pm.program(), pm.install_args())?;

    on_step("build");
    let started = SystemTime::now();
    let args = [pm.exec_args(), &["tauri", "build", "--bundles", "nsis"]].concat();
    run(folder, pm.program(), &args)?;

    let target = env::var("CARGO_TARGET_DIR").map_or_else(
        || tauri_dir.join("target"),
        // Cargo resolves a relative value against the folder it runs in.
        |dir| tauri_dir.join(dir),
    );
    let installers =
        installers_since(&target.join("release").join("bundle").join("nsis"), started)?;
    if installers.is_empty() {
        return Err(format!(
            "the build finished but left no new installer in {}",
            target.display()
        ));
    }
    Ok(installers)
}

/// Lets `/mnt/d/app` work when the Windows program is called from WSL.
pub fn windows_path(path: &str) -> PathBuf {
    if let Some(rest) = path.strip_prefix("/mnt/") {
        let (drive, tail) = rest.split_once('/').unwrap_or((rest, ""));
        if drive.len() == 1 && drive.chars().all(|c| c.is_ascii_alphabetic()) {
            let drive = drive.to_ascii_uppercase();
            return PathBuf::from(format!("{drive}:\\{}", tail.replace('/', "\\")));
        }
    }
    PathBuf::from(path)
}

fn command(folder: &Path, program: &str, args: &[&str]) -> Command {
    let mut command = Command::new(program);
    command.args(args).current_dir(folder);
    env::refresh(&mut command);
    command
}

fn run(folder: &Path, program: &str, args: &[&str]) -> Result<(), String> {
    let line = format!("{program} {}", args.join(" "));
    let status = command(folder, program, args)
        .status()
        .map_err(|e| format!("couldn't start `{line}`: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("`{line}` failed ({status})"))
    }
}

/// Untracked files are fine: git itself stops a pull that would overwrite one.
fn refuse_if_dirty(folder: &Path) -> Result<(), String> {
    let output = command(
        folder,
        "git",
        &["status", "--porcelain", "--untracked-files=no"],
    )
    .output()
    .map_err(|e| format!("couldn't start git: {e}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    if output.stdout.is_empty() {
        return Ok(());
    }
    Err(format!(
        "this clone has uncommitted changes:\n{}",
        String::from_utf8_lossy(&output.stdout).trim_end()
    ))
}

/// The folder can hold older versions and other projects' installers.
fn installers_since(folder: &Path, started: SystemTime) -> Result<Vec<PathBuf>, String> {
    let entries = fs::read_dir(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    Ok(entries
        .flatten()
        .filter(|entry| {
            entry.path().extension().is_some_and(|ext| ext == "exe")
                && entry
                    .metadata()
                    .and_then(|m| m.modified())
                    .is_ok_and(|modified| modified >= started)
        })
        .map(|entry| entry.path())
        .collect())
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

//! The build pipeline: pull, install, build, collect the installer.
//! Web projects without Tauri are wrapped in a generated shell (`shell.rs`).
//! Used by both the `rfm` command and the app.

mod env;
mod package_manager;
mod process;
mod project;
mod shell;

pub use process::Cancel;
pub use project::{Project, folder_name, parse_path};

use package_manager::PackageManager;
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;

/// What to build, and what file it makes. Linux is only for trying the app in WSL.
const BUNDLE: (&str, &str) = if cfg!(windows) {
    ("nsis", "exe")
} else {
    ("deb", "deb")
};

#[derive(Clone, Default)]
pub struct Options {
    /// Skip the slow final optimisation. For test builds.
    pub quick: bool,
    /// Where finished installers go. Default: `installers` in the target folder.
    pub dist_root: Option<PathBuf>,
    /// Where cargo builds. Default: `CARGO_TARGET_DIR`, else the project's own.
    pub target_dir: Option<PathBuf>,
    pub hide_console: bool,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Step {
    Pull,
    Install,
    Build,
    Collect,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Running,
    Ok,
    Failed,
}

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Event {
    Step { step: Step, status: Status },
    Log { line: String },
}

/// Builds the project in `folder` and returns its installer.
pub fn build(
    folder: &Path,
    options: &Options,
    cancel: &Cancel,
    on_event: &(dyn Fn(Event) + Sync),
) -> Result<PathBuf, String> {
    let step = |step: Step, work: &dyn Fn() -> Result<(), String>| {
        on_event(Event::Step {
            step,
            status: Status::Running,
        });
        let result = work();
        if !cancel.is_cancelled() {
            let status = if result.is_ok() {
                Status::Ok
            } else {
                Status::Failed
            };
            on_event(Event::Step { step, status });
        }
        result
    };
    let command = |program: &str, args: &[&str]| {
        let mut command = process::command(program, args);
        if options.hide_console {
            process::hide_console(&mut command);
        }
        command
    };
    let run_in = |folder: &Path, command| process::run(command, folder, cancel, on_event);
    let run = |command| run_in(folder, command);
    // Looked up when needed: the pull may have changed the lockfile.
    let package_manager = || {
        PackageManager::detect(folder)
            .ok_or("no lockfile found (npm, pnpm, yarn or bun), so I can't tell how to install")
    };

    step(Step::Pull, &|| {
        Project::read(folder)?;
        refuse_if_dirty(
            command("git", &["status", "--porcelain", "--untracked-files=no"]).current_dir(folder),
        )?;
        run(command("git", &["pull", "--ff-only"]))
    })?;

    step(Step::Install, &|| {
        let pm = package_manager()?;
        run(command(pm.program(), pm.install_args()))
    })?;

    let project = Project::read(folder)?;
    let target = target_dir(folder, &project, options);
    let tauri_build = ["tauri", "build", "--bundles", BUNDLE.0];
    let for_build = |mut command: Command| {
        command.env("CARGO_TARGET_DIR", &target);
        if options.quick {
            command
                .env("CARGO_PROFILE_RELEASE_LTO", "off")
                .env("CARGO_PROFILE_RELEASE_CODEGEN_UNITS", "16")
                .env("CARGO_PROFILE_RELEASE_INCREMENTAL", "true");
        }
        command
    };
    let started = SystemTime::now();
    step(Step::Build, &|| {
        let pm = package_manager()?;
        let Some(web) = &project.web else {
            let args = [pm.exec_args(), &tauri_build].concat();
            return run(for_build(command(pm.program(), &args)));
        };

        run(command(pm.program(), &["run", "build"]))?;
        let site = built_site(folder, started)?;
        let dir = target.join("shells").join(folder_name(folder));
        shell::write(&dir, web, &site)?;
        let icon = shell::write_icon(&dir, &site)?;
        let cli = |args: &[&str]| {
            let args = [&["exec", "--yes", "--package", shell::CLI, "--"], args].concat();
            run_in(
                &dir,
                for_build(command(PackageManager::Npm.program(), &args)),
            )
        };
        cli(&["tauri", "icon", &icon.to_string_lossy()])?;
        cli(&tauri_build)
    })?;

    let installer = std::cell::OnceCell::new();
    step(Step::Collect, &|| {
        let made = new_installer(
            &target.join("release").join("bundle").join(BUNDLE.0),
            started,
        )?;
        let copy = collect(&made, folder, &target, options)?;
        on_event(Event::Log {
            line: copy.display().to_string(),
        });
        let _ = installer.set(copy);
        Ok(())
    })?;
    Ok(installer.into_inner().expect("set by the collect step"))
}

/// The build tools and their versions, or `None` when one is missing.
pub fn tools() -> Vec<(&'static str, Option<String>)> {
    let npm = PackageManager::Npm.program();
    [
        ("git", "git"),
        ("node", "node"),
        ("npm", npm),
        ("rustc", "rustc"),
        ("cargo", "cargo"),
    ]
    .into_iter()
    .map(|(name, program)| {
        let mut command = process::command(program, &["--version"]);
        process::hide_console(&mut command);
        let version = command
            .output()
            .ok()
            .filter(|output| output.status.success())
            .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string());
        (name, version)
    })
    .collect()
}

fn target_dir(folder: &Path, project: &Project, options: &Options) -> PathBuf {
    // Nothing may be written into a web project, so its default is elsewhere.
    let tauri_dir = match project.web {
        Some(_) => env::cache_dir(),
        None => folder.join("src-tauri"),
    };
    options
        .target_dir
        .clone()
        .or_else(|| env::var("CARGO_TARGET_DIR").map(PathBuf::from))
        // Joining an absolute path replaces the base; a relative one lands inside it.
        .map_or_else(|| tauri_dir.join("target"), |dir| tauri_dir.join(dir))
}

/// Untracked files are fine: git itself stops a pull that would overwrite one.
fn refuse_if_dirty(status: &mut Command) -> Result<(), String> {
    let output = status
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

/// Where the project's own build put its pages.
fn built_site(folder: &Path, started: SystemTime) -> Result<PathBuf, String> {
    ["dist", "build", "out"]
        .into_iter()
        .map(|name| folder.join(name))
        .find(|site| is_newer(&site.join("index.html"), started))
        .ok_or_else(|| "the web build left no index.html in dist, build or out".into())
}

fn is_newer(file: &Path, started: SystemTime) -> bool {
    file.metadata()
        .and_then(|m| m.modified())
        .is_ok_and(|modified| modified >= started)
}

/// The folder can hold older versions and other projects' installers.
fn new_installer(folder: &Path, started: SystemTime) -> Result<PathBuf, String> {
    let entries = fs::read_dir(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    entries
        .flatten()
        .find(|entry| {
            entry.path().extension().is_some_and(|ext| ext == BUNDLE.1)
                && is_newer(&entry.path(), started)
        })
        .map(|entry| entry.path())
        .ok_or_else(|| format!("the build left no new installer in {}", folder.display()))
}

/// Copies to `<installers>/<project>/<when>/`, so a rebuild never replaces an older one.
fn collect(
    made: &Path,
    folder: &Path,
    target: &Path,
    options: &Options,
) -> Result<PathBuf, String> {
    let root = options
        .dist_root
        .clone()
        .unwrap_or_else(|| target.join("installers"));
    let when = chrono::Local::now().format("%Y-%m-%d-%H%M%S");
    let quick = if options.quick { "-quick" } else { "" };
    let dir = root
        .join(folder_name(folder))
        .join(format!("{when}{quick}"));
    let copy = dir.join(made.file_name().expect("installers have names"));
    fs::create_dir_all(&dir)
        .and_then(|()| fs::copy(made, &copy))
        .map_err(|e| format!("couldn't copy the installer to {}: {e}", dir.display()))?;
    Ok(copy)
}

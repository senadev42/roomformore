mod saved;

use builder::{Cancel, Event, Options, Project};
use saved::{LastRun, Saved, SavedProject, Settings};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, Manager, RunEvent, State};

#[derive(Default)]
struct App {
    saved: Mutex<Saved>,
    /// The one build that can be running.
    running: Mutex<Option<Arc<Cancel>>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ProjectInfo {
    /// Its folder, which is also what identifies it.
    path: String,
    name: String,
    version: String,
    branch: String,
    last_run: Option<LastRun>,
}

#[derive(Clone, Serialize)]
#[serde(tag = "type", rename = "done", rename_all = "camelCase")]
struct Done {
    ok: bool,
    artifact: Option<String>,
    error: Option<String>,
}

#[tauri::command]
fn list_projects(app: State<App>) -> Vec<ProjectInfo> {
    let saved = app.saved.lock().unwrap();
    saved
        .projects
        .iter()
        .map(|project| {
            let folder = Path::new(&project.path);
            // A folder that has since moved still shows up, so it can be removed.
            let read = Project::read(folder).unwrap_or_else(|_| Project {
                name: builder::folder_name(folder),
                version: String::new(),
                branch: String::new(),
                web: None,
            });
            ProjectInfo {
                path: project.path.clone(),
                name: read.name,
                version: read.version,
                branch: read.branch,
                last_run: project.last_run.clone(),
            }
        })
        .collect()
}

/// Returns the path it was saved under.
#[tauri::command]
fn add_project(handle: AppHandle, app: State<App>, path: &str) -> Result<String, String> {
    let folder = builder::parse_path(path);
    Project::read(&folder)?;
    let path = folder.to_string_lossy().to_string();
    let mut saved = app.saved.lock().unwrap();
    if !saved.projects.iter().any(|project| project.path == path) {
        saved.projects.push(SavedProject {
            path: path.clone(),
            last_run: None,
        });
        saved.write(&handle)?;
    }
    Ok(path)
}

/// Only takes it off the list; the folder isn't touched.
#[tauri::command]
fn remove_project(handle: AppHandle, app: State<App>, path: &str) -> Result<(), String> {
    let mut saved = app.saved.lock().unwrap();
    saved.projects.retain(|project| project.path != path);
    saved.write(&handle)
}

#[tauri::command]
fn get_settings(app: State<App>) -> Settings {
    app.saved.lock().unwrap().settings.clone()
}

#[tauri::command]
fn save_settings(handle: AppHandle, app: State<App>, settings: Settings) -> Result<(), String> {
    let mut saved = app.saved.lock().unwrap();
    saved.settings = settings;
    saved.write(&handle)
}

/// Returns once the build has started; progress arrives as `run` events.
#[tauri::command]
fn start_build(handle: AppHandle, app: State<App>, path: String) -> Result<(), String> {
    let cancel = Arc::new(Cancel::default());
    {
        let mut running = app.running.lock().unwrap();
        if running.is_some() {
            return Err("another build is still running".into());
        }
        *running = Some(cancel.clone());
    }

    let settings = app.saved.lock().unwrap().settings.clone();
    let folder = |text: &str| (!text.trim().is_empty()).then(|| builder::parse_path(text));
    let options = Options {
        quick: settings.quick,
        dist_root: folder(&settings.dist_root),
        target_dir: folder(&settings.target_dir),
        hide_console: true,
    };

    std::thread::spawn(move || {
        let result = builder::build(&PathBuf::from(&path), &options, &cancel, &|event: Event| {
            let _ = handle.emit("run", event);
        });
        finish(&handle, &path, result, cancel.is_cancelled());
    });
    Ok(())
}

fn finish(handle: &AppHandle, path: &str, result: Result<PathBuf, String>, cancelled: bool) {
    let app = handle.state::<App>();
    let artifact = result
        .as_ref()
        .ok()
        .map(|installer| installer.to_string_lossy().to_string());
    if !cancelled {
        let mut saved = app.saved.lock().unwrap();
        if let Some(project) = saved.projects.iter_mut().find(|p| p.path == path) {
            project.last_run = Some(LastRun {
                ok: result.is_ok(),
                artifact: artifact.clone(),
            });
            let _ = saved.write(handle);
        }
    }
    *app.running.lock().unwrap() = None;
    let done = Done {
        ok: result.is_ok(),
        artifact,
        error: result.err().filter(|_| !cancelled),
    };
    let _ = handle.emit("run", done);
}

#[tauri::command(async)]
fn cancel_build(app: State<App>) {
    cancel_running(&app);
}

fn cancel_running(app: &App) {
    let running = app.running.lock().unwrap().clone();
    if let Some(cancel) = running {
        cancel.cancel();
    }
}

#[tauri::command(async)]
fn check_env() -> Vec<(&'static str, Option<String>)> {
    builder::tools()
}

#[tauri::command(async)]
fn show_installer(path: &str) -> Result<(), String> {
    tauri_plugin_opener::reveal_item_in_dir(path).map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(App::default())
        .setup(|app| {
            *app.state::<App>().saved.lock().unwrap() = Saved::read(app.handle())?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_projects,
            add_project,
            remove_project,
            get_settings,
            save_settings,
            start_build,
            cancel_build,
            check_env,
            show_installer,
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|handle, event| {
            // Closing the window shouldn't leave a build running unseen.
            if let RunEvent::Exit = event {
                cancel_running(&handle.state::<App>());
            }
        });
}

// Launcher: shows the website from ../web (the hub) in a native window, starts the aim trainer
// (a separate program in the same installer) and keeps itself up to date.
use std::path::PathBuf;
use std::process::{Child, Command};
use std::sync::Mutex;

use serde::Serialize;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_updater::UpdaterExt;

// Update status as text: "checking", "downloading <version>", "installing", "uptodate", "dev", "error <message>".
// The hub page asks for it through the command below (events could be missed while the page is still loading).
#[derive(Default)]
struct UpdateState(Mutex<String>);

#[derive(Default)]
struct AimProcess(Mutex<Option<Child>>);

#[derive(Serialize)]
struct AppStatus {
    version: String,
    update: String,
}

fn set_status(app: &AppHandle, text: impl Into<String>) {
    *app.state::<UpdateState>().0.lock().unwrap() = text.into();
}

#[tauri::command]
fn app_status(app: AppHandle, state: State<'_, UpdateState>) -> AppStatus {
    AppStatus {
        version: app.package_info().version.to_string(),
        update: state.0.lock().unwrap().clone(),
    }
}

/// The aim trainer sits next to the launcher in the installed app; during development it is the release build in ../crates.
fn aim_exe_path() -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("aim-trainer.exe"));
        }
    }
    candidates.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../crates/target/release/aim-trainer.exe"));
    candidates.into_iter().find(|path| path.exists())
}

#[tauri::command]
fn launch_aim(mode: String, state: State<'_, AimProcess>) -> Result<(), String> {
    if mode != "grid" && mode != "twitch" {
        return Err(format!("Onbekende modus: {mode}"));
    }
    let mut guard = state.0.lock().map_err(|_| "Interne fout (lock)".to_string())?;
    if let Some(child) = guard.as_mut() {
        if let Ok(None) = child.try_wait() {
            return Err("De aim trainer draait al.".to_string());
        }
    }
    let exe = aim_exe_path().ok_or_else(|| "aim-trainer.exe niet gevonden".to_string())?;
    let child = Command::new(exe)
        .arg("--mode")
        .arg(&mode)
        .spawn()
        .map_err(|e| format!("Starten mislukt: {e}"))?;
    *guard = Some(child);
    Ok(())
}

/// All finished aim rounds (without the per-hit details), read from %APPDATA%\Practice\aim\history.jsonl.
#[tauri::command]
fn aim_history() -> Vec<serde_json::Value> {
    let Some(base) = std::env::var_os("APPDATA") else { return Vec::new() };
    let path = PathBuf::from(base).join("Practice").join("aim").join("history.jsonl");
    let Ok(text) = std::fs::read_to_string(path) else { return Vec::new() };
    text.lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .map(|mut round| {
            if let Some(map) = round.as_object_mut() {
                map.remove("records");
            }
            round
        })
        .collect()
}

// Checks the latest GitHub release; if it is newer, downloads it, installs it and restarts the app.
async fn check_for_update(app: AppHandle) -> tauri_plugin_updater::Result<()> {
    set_status(&app, "checking");
    match app.updater()?.check().await? {
        Some(update) => {
            set_status(&app, format!("downloading {}", update.version));
            update.download_and_install(|_chunk, _total| {}, || {}).await?;
            set_status(&app, "installing");
            app.restart()
        }
        None => {
            set_status(&app, "uptodate");
            Ok(())
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(UpdateState::default())
        .manage(AimProcess::default())
        .invoke_handler(tauri::generate_handler![app_status, launch_aim, aim_history])
        .setup(|app| {
            if cfg!(debug_assertions) {
                // `npm run dev` must never replace itself with an installed release.
                set_status(app.handle(), "dev");
            } else if let Err(e) = app.handle().plugin(tauri_plugin_updater::Builder::new().build()) {
                set_status(app.handle(), format!("error {e}"));
            } else {
                let handle = app.handle().clone();
                tauri::async_runtime::spawn(async move {
                    if let Err(e) = check_for_update(handle.clone()).await {
                        set_status(&handle, format!("error {e}"));
                    }
                });
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Practice");
}

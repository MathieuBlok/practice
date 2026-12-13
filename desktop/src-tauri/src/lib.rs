// Launcher: shows the website from ../web (the hub) in a native window and keeps itself up to date.
use std::sync::Mutex;

use serde::Serialize;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_updater::UpdaterExt;

// Update status as text: "checking", "downloading <version>", "installing", "uptodate", "dev", "error <message>".
// The hub page asks for it through the command below (events could be missed while the page is still loading).
#[derive(Default)]
struct UpdateState(Mutex<String>);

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
        .invoke_handler(tauri::generate_handler![app_status])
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

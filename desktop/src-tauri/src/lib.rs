// The launcher shows the website from ../web (the hub) in a native window.
// Later: commands to start the aim trainer and check for updates are added here.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("error while running Practice");
}

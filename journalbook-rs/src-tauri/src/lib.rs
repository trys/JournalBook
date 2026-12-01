//! Tauri shell: bundles the static Leptos build (../dist) so the app runs
//! fully offline on macOS, Windows, Linux, iOS and Android.

use std::path::PathBuf;

use tauri::Manager;

/// Write a backup JSON next to the user's other files and return its path.
/// Desktop: Downloads folder. Mobile: the app's Documents folder
/// (visible in the Files app on iOS when file sharing is enabled).
#[tauri::command]
fn save_backup(app: tauri::AppHandle, name: String, contents: String) -> Result<String, String> {
    let file_name = PathBuf::from(&name)
        .file_name()
        .map(|n| n.to_owned())
        .ok_or("invalid file name")?;
    let paths = app.path();
    let dir = paths
        .download_dir()
        .or_else(|_| paths.document_dir())
        .or_else(|_| paths.app_data_dir())
        .map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(file_name);
    std::fs::write(&path, contents).map_err(|e| e.to_string())?;
    Ok(path.display().to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![save_backup])
        .run(tauri::generate_context!())
        .expect("error while running JournalBook");
}

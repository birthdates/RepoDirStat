pub mod scanner;

use scanner::{get_sample_repository, scan_git_repository, ScanResult};
use std::process::Command;

#[tauri::command]
fn scan_repository(path: String, respect_gitignore: Option<bool>) -> Result<ScanResult, String> {
    scan_git_repository(&path, respect_gitignore.unwrap_or(true))
}

#[tauri::command]
fn get_sample_data() -> ScanResult {
    get_sample_repository()
}

#[tauri::command]
fn reveal_in_file_manager(path: String) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg("-R")
            .arg(&path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "windows")]
    {
        Command::new("explorer")
            .arg(format!("/select,{}", path))
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "linux")]
    {
        Command::new("xdg-open")
            .arg(&path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_shell::init())
        .invoke_handler(tauri::generate_handler![
            scan_repository,
            get_sample_data,
            reveal_in_file_manager
        ])
        .run(tauri::generate_context!())
        .expect("error while running repodirstat application");
}

pub mod scanner;

use scanner::{get_sample_repository, scan_git_repository, ScanResult};
use std::process::Command;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::Emitter;

#[tauri::command]
async fn scan_repository(
    path: String,
    respect_gitignore: Option<bool>,
) -> Result<ScanResult, String> {
    let respect = respect_gitignore.unwrap_or(true);
    tauri::async_runtime::spawn_blocking(move || scan_git_repository(&path, respect))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
fn get_sample_data() -> ScanResult {
    get_sample_repository()
}

#[tauri::command]
fn reveal_in_file_manager(path: String) -> Result<(), String> {
    let p = std::path::Path::new(&path);
    if !p.exists() {
        return Err(format!(
            "File or directory does not exist on disk: {}",
            path
        ));
    }

    #[cfg(target_os = "macos")]
    {
        let status = Command::new("open")
            .arg("-R")
            .arg(&path)
            .status()
            .map_err(|e| format!("Failed to execute 'open -R': {}", e))?;

        if !status.success() {
            Command::new("open")
                .arg(&path)
                .spawn()
                .map_err(|e| format!("Failed to open path: {}", e))?;
        }
    }
    #[cfg(target_os = "windows")]
    {
        let clean_path = path.replace('/', "\\");
        Command::new("explorer")
            .arg(format!("/select,\"{}\"", clean_path))
            .spawn()
            .map_err(|e| format!("Failed to launch explorer: {}", e))?;
    }
    #[cfg(target_os = "linux")]
    {
        let target = if p.is_file() {
            p.parent().unwrap_or(p)
        } else {
            p
        };
        Command::new("xdg-open")
            .arg(target)
            .spawn()
            .map_err(|e| format!("Failed to launch xdg-open: {}", e))?;
    }
    Ok(())
}

fn build_menu<R: tauri::Runtime>(app: &tauri::AppHandle<R>) -> tauri::Result<Menu<R>> {
    let menu = Menu::new(app)?;

    #[cfg(target_os = "macos")]
    {
        let app_menu = Submenu::new(app, "RepoDirStat", true)?;
        app_menu.append(&PredefinedMenuItem::about(
            app,
            Some("About RepoDirStat"),
            None,
        )?)?;
        app_menu.append(&PredefinedMenuItem::separator(app)?)?;
        app_menu.append(&PredefinedMenuItem::services(app, None)?)?;
        app_menu.append(&PredefinedMenuItem::separator(app)?)?;
        app_menu.append(&PredefinedMenuItem::hide(app, None)?)?;
        app_menu.append(&PredefinedMenuItem::hide_others(app, None)?)?;
        app_menu.append(&PredefinedMenuItem::show_all(app, None)?)?;
        app_menu.append(&PredefinedMenuItem::separator(app)?)?;
        app_menu.append(&PredefinedMenuItem::quit(app, None)?)?;
        menu.append(&app_menu)?;
    }

    // File Menu: Open Folder, Rescan, Close Window
    let file_menu = Submenu::new(app, "File", true)?;
    let open_folder = MenuItem::with_id(
        app,
        "open_folder",
        "Open Folder...",
        true,
        Some("CmdOrCtrl+O"),
    )?;
    let rescan = MenuItem::with_id(
        app,
        "rescan",
        "Rescan Repository",
        true,
        Some("CmdOrCtrl+R"),
    )?;
    file_menu.append(&open_folder)?;
    file_menu.append(&rescan)?;
    file_menu.append(&PredefinedMenuItem::separator(app)?)?;
    file_menu.append(&PredefinedMenuItem::close_window(app, None)?)?;
    menu.append(&file_menu)?;

    // Edit Menu
    let edit_menu = Submenu::new(app, "Edit", true)?;
    edit_menu.append(&PredefinedMenuItem::undo(app, None)?)?;
    edit_menu.append(&PredefinedMenuItem::redo(app, None)?)?;
    edit_menu.append(&PredefinedMenuItem::separator(app)?)?;
    edit_menu.append(&PredefinedMenuItem::cut(app, None)?)?;
    edit_menu.append(&PredefinedMenuItem::copy(app, None)?)?;
    edit_menu.append(&PredefinedMenuItem::paste(app, None)?)?;
    edit_menu.append(&PredefinedMenuItem::select_all(app, None)?)?;
    edit_menu.append(&PredefinedMenuItem::separator(app)?)?;
    let copy_path = MenuItem::with_id(
        app,
        "copy_path",
        "Copy Selected Path",
        true,
        Some("CmdOrCtrl+Shift+C"),
    )?;
    edit_menu.append(&copy_path)?;
    menu.append(&edit_menu)?;

    // View Menu: Metric mode, Sort field, Zoom
    let view_menu = Submenu::new(app, "View", true)?;
    let mode_loc = MenuItem::with_id(
        app,
        "mode_loc",
        "Lines of Code (LOC) Mode",
        true,
        Some("CmdOrCtrl+1"),
    )?;
    let mode_size = MenuItem::with_id(
        app,
        "mode_size",
        "File Size Mode",
        true,
        Some("CmdOrCtrl+2"),
    )?;
    view_menu.append(&mode_loc)?;
    view_menu.append(&mode_size)?;
    view_menu.append(&PredefinedMenuItem::separator(app)?)?;
    let sort_loc = MenuItem::with_id(app, "sort_loc", "Sort Tree by LOC", true, None::<&str>)?;
    let sort_size = MenuItem::with_id(app, "sort_size", "Sort Tree by Size", true, None::<&str>)?;
    let sort_name = MenuItem::with_id(app, "sort_name", "Sort Tree by Name", true, None::<&str>)?;
    view_menu.append(&sort_loc)?;
    view_menu.append(&sort_size)?;
    view_menu.append(&sort_name)?;
    view_menu.append(&PredefinedMenuItem::separator(app)?)?;
    let reset_zoom = MenuItem::with_id(
        app,
        "reset_zoom",
        "Reset Treemap Zoom",
        true,
        Some("CmdOrCtrl+0"),
    )?;
    view_menu.append(&reset_zoom)?;
    view_menu.append(&PredefinedMenuItem::separator(app)?)?;
    let hide_non_code = MenuItem::with_id(
        app,
        "toggle_hide_non_code",
        "Toggle Hide Non-Code Files",
        true,
        Some("CmdOrCtrl+H"),
    )?;
    view_menu.append(&hide_non_code)?;
    view_menu.append(&PredefinedMenuItem::separator(app)?)?;
    view_menu.append(&PredefinedMenuItem::fullscreen(app, None)?)?;
    menu.append(&view_menu)?;

    // Window Menu
    let window_menu = Submenu::new(app, "Window", true)?;
    window_menu.append(&PredefinedMenuItem::minimize(app, None)?)?;
    window_menu.append(&PredefinedMenuItem::separator(app)?)?;
    window_menu.append(&PredefinedMenuItem::close_window(app, None)?)?;
    menu.append(&window_menu)?;

    Ok(menu)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            let menu = build_menu(app.handle())?;
            app.set_menu(menu)?;

            app.on_menu_event(|app_handle, event| {
                let id = event.id().as_ref();
                match id {
                    "open_folder" => {
                        let _ = app_handle.emit("menu-open-folder", ());
                    }
                    "rescan" => {
                        let _ = app_handle.emit("menu-rescan", ());
                    }
                    "copy_path" => {
                        let _ = app_handle.emit("menu-copy-path", ());
                    }
                    "mode_loc" => {
                        let _ = app_handle.emit("menu-metric-mode", "loc");
                    }
                    "mode_size" => {
                        let _ = app_handle.emit("menu-metric-mode", "size");
                    }
                    "sort_loc" => {
                        let _ = app_handle.emit("menu-sort-field", "loc");
                    }
                    "sort_size" => {
                        let _ = app_handle.emit("menu-sort-field", "size");
                    }
                    "sort_name" => {
                        let _ = app_handle.emit("menu-sort-field", "name");
                    }
                    "reset_zoom" => {
                        let _ = app_handle.emit("menu-reset-zoom", ());
                    }
                    "toggle_hide_non_code" => {
                        let _ = app_handle.emit("menu-toggle-hide-non-code", ());
                    }
                    _ => {}
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            scan_repository,
            get_sample_data,
            reveal_in_file_manager
        ])
        .run(tauri::generate_context!())
        .expect("error while running repodirstat application");
}

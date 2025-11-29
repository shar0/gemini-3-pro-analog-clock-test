// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
use tauri::Manager;
use std::sync::{Arc, Mutex};

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let always_on_top = Arc::new(Mutex::new(
                tauri::menu::CheckMenuItem::with_id(app, "always_on_top", "总是置于最顶部", true, false, None::<&str>)?
            ));
            let quit_i = tauri::menu::MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
            
            let always_on_top_clone = always_on_top.clone();
            let menu = {
                let item_guard = always_on_top.lock().unwrap();
                tauri::menu::Menu::with_items(app, &[&*item_guard, &quit_i])?
            };
            
            tauri::tray::TrayIconBuilder::new()
                .icon(tauri::image::Image::from_bytes(include_bytes!("../icons/32x32.png")).expect("icon not found"))
                .on_menu_event(move |app, event| {
                    match event.id.as_ref() {
                        "always_on_top" => {
                            if let Some(window) = app.get_webview_window("main") {
                                let is_on_top = window.is_always_on_top().unwrap_or(false);
                                let _ = window.set_always_on_top(!is_on_top);
                                
                                // Update checkbox state
                                if let Ok(item) = always_on_top_clone.lock() {
                                    let _ = item.set_checked(!is_on_top);
                                }
                            }
                        }
                        "quit" => {
                            app.exit(0);
                        }
                        _ => {}
                    }
                })
                .menu(&menu)
                .build(app)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![greet])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

use tauri::Manager;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

/// Global shortcut that triggers the quick-add capture flow.
/// Kept as a single named constant so the binding can be changed in one
/// place (e.g. from a future settings screen) without touching the
/// registration/handler logic below.
const CAPTURE_SHORTCUT: &str = "Ctrl+Shift+Y";

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let shortcut: Shortcut = CAPTURE_SHORTCUT
        .parse()
        .expect("CAPTURE_SHORTCUT is not a valid shortcut string");

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(move |app, scoped_shortcut, event| {
                    if scoped_shortcut == &shortcut && event.state() == ShortcutState::Pressed {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                })
                .build(),
        )
        .setup(move |app| {
            // The binding may already be taken by another application at the OS
            // level. Don't let that abort startup — log it and keep running
            // without the shortcut rather than crashing the whole app.
            if let Err(err) = app.global_shortcut().register(shortcut) {
                eprintln!(
                    "warning: failed to register global shortcut {CAPTURE_SHORTCUT}: {err}"
                );
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![greet])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

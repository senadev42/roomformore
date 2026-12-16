#![windows_subsystem = "windows"]

use tauri::webview::NewWindowResponse;
use tauri::{WebviewUrl, WebviewWindowBuilder};

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let title = app.config().product_name.clone().unwrap_or_default();
            WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .title(title)
                .inner_size(1100.0, 760.0)
                .center()
                // Ctrl with + or - zooms, as in a browser.
                .zoom_hotkeys_enabled(true)
                // Links that open a new tab on the web go to the real browser.
                .on_new_window(|url, _| {
                    let _ = tauri_plugin_opener::open_url(url, None::<&str>);
                    NewWindowResponse::Deny
                })
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running the app");
}

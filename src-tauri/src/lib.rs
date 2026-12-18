//! Puts the pieces together: window, host thread, page engine, tray, shortcuts.
mod engine;
mod key;
mod page_events;
mod platform;
mod shared;
mod shortcuts;
mod smoke;
mod tray;

use tauri::webview::WebviewBuilder;
use tauri::window::WindowBuilder;
use tauri::{LogicalPosition, WebviewUrl};

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let window = WindowBuilder::new(app, "main").title("Ingle").inner_size(1280.0, 800.0).build()?;
            let shell = WebviewBuilder::new("shell", WebviewUrl::App("index.html".into())).auto_resize();
            window.add_child(shell, LogicalPosition::new(0.0, 0.0), window.inner_size()?)?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("Ingle could not start");
}
// @seam:end

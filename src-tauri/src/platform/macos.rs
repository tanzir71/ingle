use ingle_core::files::Folders;
use ingle_core::mailbox::Mailbox;
use tauri::{AppHandle, Webview, Window, Wry};

/// macOS reports crashes through `Builder::on_web_content_process_terminate` in `lib.rs`.
pub fn watch(_page: &Webview<Wry>, _app: &str, _mailbox: &Mailbox) -> tauri::Result<()> {
    Ok(())
}

pub fn clear_profile(app: &AppHandle, _folders: &Folders, profile: &str) {
    super::remove_profile_later(app, profile);
}

pub fn set_badge(window: &Window<Wry>, count: u32) -> tauri::Result<()> {
    window.set_badge_count((count > 0).then_some(count as i64))
}

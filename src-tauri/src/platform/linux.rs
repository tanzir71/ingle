use ingle_core::contracts::engine::Signal;
use ingle_core::files::Folders;
use ingle_core::mailbox::Mailbox;
use tauri::{AppHandle, Webview, Window, Wry};
use webkit2gtk::WebViewExt;

pub fn watch(page: &Webview<Wry>, app: &str, mailbox: &Mailbox) -> tauri::Result<()> {
    let (id, mailbox) = (app.to_string(), mailbox.clone());
    page.with_webview(move |view| {
        view.inner().connect_web_process_terminated(move |_view, _reason| {
            mailbox.signal(Signal::Crashed { app: id.clone() });
        });
    })
}

pub fn clear_profile(_app: &AppHandle, folders: &Folders, profile: &str) {
    let _ = std::fs::remove_dir_all(folders.pages(profile));
}

pub fn set_badge(window: &Window<Wry>, count: u32) -> tauri::Result<()> {
    window.set_badge_count((count > 0).then_some(count as i64))
}

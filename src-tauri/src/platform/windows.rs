use ingle_core::contracts::engine::Signal;
use ingle_core::files::Folders;
use ingle_core::mailbox::Mailbox;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::image::Image;
use tauri::{AppHandle, Webview, Window, Wry};
use webview2_com::Microsoft::Web::WebView2::Win32::{
    COREWEBVIEW2_PROCESS_FAILED_KIND, COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED,
    COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED,
};
use webview2_com::ProcessFailedEventHandler;

/// Second of the last `EngineLost`. Every page reports the same event, one letter is enough.
static LAST_LOSS: AtomicU64 = AtomicU64::new(0);

fn first_report_of_this_loss() -> bool {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    now.saturating_sub(LAST_LOSS.swap(now, Ordering::SeqCst)) > 3
}

pub fn watch(page: &Webview<Wry>, app: &str, mailbox: &Mailbox) -> tauri::Result<()> {
    let (id, mailbox) = (app.to_string(), mailbox.clone());
    page.with_webview(move |view| {
        let handler = ProcessFailedEventHandler::create(Box::new(move |_sender, args| {
            let Some(args) = args else {
                return Ok(());
            };
            let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND::default();
            unsafe { args.ProcessFailedKind(&mut kind)? };
            if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED {
                if first_report_of_this_loss() {
                    mailbox.signal(Signal::EngineLost);
                }
            } else if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED {
                mailbox.signal(Signal::Crashed { app: id.clone() });
            }
            Ok(())
        }));
        unsafe {
            if let Ok(core) = view.controller().CoreWebView2() {
                let mut token = 0i64;
                let _ = core.add_ProcessFailed(&handler, &mut token);
            }
        }
    })
}

pub fn clear_profile(app: &AppHandle, _folders: &Folders, profile: &str) {
    super::remove_profile_later(app, profile);
}

/// Windows has no number on the taskbar, so the yellow dot of the sidebar is used.
pub fn set_badge(window: &Window<Wry>, count: u32) -> tauri::Result<()> {
    if count == 0 {
        return window.set_overlay_icon(None);
    }
    window.set_overlay_icon(Some(Image::from_bytes(include_bytes!("../../icons/overlay.png"))?))
}

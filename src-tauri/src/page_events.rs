//! Callbacks of a hosted page. They run on the UI thread, so they only post letters.
use crate::shared::{common_settings, Shared};
use ingle_core::contracts::engine::{PageSpec, Signal};
use ingle_core::files::free_path;
use ingle_core::links::{new_window, LinkTo};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use tauri::webview::{
    DownloadEvent, NewWindowFeatures, NewWindowResponse, PageLoadEvent, PermissionKind, PermissionResponse,
    WebviewBuilder,
};
use tauri::{AppHandle, Manager, Url, WebviewUrl, WebviewWindowBuilder, Wry};
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_opener::OpenerExt;

static POPUPS: AtomicU32 = AtomicU32::new(0);

pub fn attach(
    builder: WebviewBuilder<Wry>,
    app: &AppHandle,
    shared: &Shared,
    spec: &PageSpec,
    home: &Url,
) -> WebviewBuilder<Wry> {
    let (id, mailbox) = (spec.app.clone(), shared.mailbox.clone());
    let builder = builder.on_document_title_changed(move |_page, title| {
        mailbox.signal(Signal::Title { app: id.clone(), title });
    });
    let (id, mailbox) = (spec.app.clone(), shared.mailbox.clone());
    let builder = builder.on_page_load(move |_page, load| {
        if load.event() == PageLoadEvent::Finished {
            mailbox.signal(Signal::Loaded { app: id.clone(), url: load.url().to_string() });
        }
    });
    let handle = app.clone();
    let builder = builder.on_navigation(move |url| may_load(&handle, url));
    let builder = builder.on_permission_request(|_page, kind| permission(kind));
    let handle = app.clone();
    let builder = builder.on_download(move |_page, event| download(&handle, event));
    let (handle, shared, profile, home) = (app.clone(), shared.clone(), spec.profile.clone(), home.clone());
    let owner = spec.app.clone();
    builder.on_new_window(move |url, features| open_window(&handle, &shared, &profile, &owner, &home, url, features))
}

/// Web pages load here. Mail and phone links go to the system. Everything else is refused.
fn may_load(app: &AppHandle, url: &Url) -> bool {
    match url.scheme() {
        "http" | "https" | "about" | "blob" | "data" => true,
        "mailto" | "tel" => {
            let _ = app.opener().open_url(url.as_str(), None::<&str>);
            false
        }
        _ => false,
    }
}

/// Notifications are ours (see page_script.js). For the rest the system asks the user.
fn permission(kind: PermissionKind) -> PermissionResponse {
    match kind {
        PermissionKind::Notifications => PermissionResponse::Allow,
        _ => PermissionResponse::Default,
    }
}

fn download(app: &AppHandle, event: DownloadEvent<'_>) -> bool {
    match event {
        DownloadEvent::Requested { url, destination } => {
            let name = destination
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .filter(|n| !n.is_empty())
                .or_else(|| url.path_segments()?.next_back().map(str::to_string))
                .unwrap_or_default();
            let dir: PathBuf = app.path().download_dir().unwrap_or_else(|_| std::env::temp_dir());
            *destination = free_path(&dir, &name);
        }
        DownloadEvent::Finished { path, success, .. } => {
            let name = path.and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_string()));
            let title = if success { "Download finished" } else { "Download failed" };
            let _ = app.notification().builder().title(title).body(name.unwrap_or_default()).show();
        }
        _ => {}
    }
    true
}

fn open_window(
    app: &AppHandle,
    shared: &Shared,
    profile: &str,
    owner: &str,
    home: &Url,
    url: Url,
    features: NewWindowFeatures,
) -> NewWindowResponse<Wry> {
    let in_browser = shared.links_in_browser.load(Ordering::Relaxed);
    match new_window(url.as_str(), home, features.size().is_some(), in_browser) {
        LinkTo::Nowhere => NewWindowResponse::Deny,
        LinkTo::Browser => {
            let _ = app.opener().open_url(url.as_str(), None::<&str>);
            NewWindowResponse::Deny
        }
        LinkTo::Popup => {
            let label = format!("popup-{}", POPUPS.fetch_add(1, Ordering::Relaxed));
            let blank = WebviewUrl::External("about:blank".parse().expect("valid address"));
            let host = url.host_str().unwrap_or("Ingle").to_string();
            let builder = WebviewWindowBuilder::new(app, label, blank)
                .title(host)
                .inner_size(520.0, 680.0)
                .window_features(features);
            let builder = common_settings!(builder, shared, profile);
            let owner = owner.to_owned();
            let mailbox = shared.mailbox.clone();
            let handle = app.clone();
            let built = builder
                .on_navigation(move |url| may_load(&handle, url))
                .on_page_load(move |window, load| {
                    if load.event() == PageLoadEvent::Finished && ingle_core::signin::google_refused(load.url()) {
                        mailbox.signal(Signal::PopupRefused { app: owner.clone() });
                        let _ = window.close();
                        return;
                    }
                    let _ = window.set_title(load.url().host_str().unwrap_or("Ingle"));
                })
                .on_permission_request(|_page, kind| permission(kind))
                .build();
            match built {
                Ok(window) => NewWindowResponse::Create { window },
                Err(_) => NewWindowResponse::Deny,
            }
        }
    }
}

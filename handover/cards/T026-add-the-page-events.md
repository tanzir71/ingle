# T026: Add the page events

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T026 (build), phase 4 |
| Depends on | T025 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R8, R15, R16 |

**Create:** none

**Modify:** `src-tauri/src/page_events.rs`

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T026`):

1. `cargo check --locked -p ingle` -> exit 0, output contains `Finished`
<!-- END GENERATED SCOPE -->

## Goal

Titles, loads, downloads, permissions and new windows of a page reach the right place.

## Context

Callbacks run on the UI thread. They only post letters to the mailbox and never wait.

## Contracts (do not modify)

None beyond the code in the steps.

## Current state

`src-tauri/src/page_events.rs` holds only its first doc comment line.

## Steps

1. Replace the content of `src-tauri/src/page_events.rs` with exactly this content:

```rust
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
    builder.on_new_window(move |url, features| open_window(&handle, &shared, &profile, &home, url, features))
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
            let built = builder
                .on_page_load(|window, load| {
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
```

Warnings about unused code are expected until S001.

## Acceptance criteria

- WHEN the gate runs THE SYSTEM SHALL compile the host on this computer. (verify-1)
- WHEN S001 has run THE SYSTEM SHALL prove this code in the real app. (verify of S001: SMOKE OK)

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T026`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T026`

The last line must be `GATE PASS T026`. If it is `GATE FAIL T026 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T026 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Never call `mailbox.ask` in this file. It would freeze the window.
- Do not change the given code. Every call was checked against Tauri 2.13.1.
- Do not run `cargo test -p ingle`.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T026`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T026: Add the page events
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```

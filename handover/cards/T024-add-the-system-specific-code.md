# T024: Add the system specific code

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T024 (build), phase 4 |
| Depends on | T023 |
| Effort | high |
| Budget | 4 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R7, R9 |

**Create:** `src-tauri/src/platform/windows.rs`, `src-tauri/src/platform/macos.rs`, `src-tauri/src/platform/linux.rs`

**Modify:** `src-tauri/src/platform/mod.rs`

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T024`):

1. `cargo check --locked -p ingle` -> exit 0, output contains `Finished`
<!-- END GENERATED SCOPE -->

## Goal

Crashes, badges and deleted profiles work on Windows, macOS and Linux.

## Context

Windows reports crashes through WebView2 events, Linux through WebKitGTK signals, macOS through the app builder in S001.

## Contracts (do not modify)

None beyond the code in the steps.

## Current state

`src-tauri/src/platform/mod.rs` holds only its first doc comment line.

## Steps

1. Replace the content of `src-tauri/src/platform/mod.rs` with exactly this content:

```rust
//! What differs per system: crash events, badges, deleting a profile.
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "linux")]
pub use linux::{clear_profile, set_badge, watch};
#[cfg(target_os = "macos")]
pub use macos::{clear_profile, set_badge, watch};
#[cfg(windows)]
pub use windows::{clear_profile, set_badge, watch};

/// Deletes a system profile. It may still be in use for a moment, so it tries for 10 seconds.
#[cfg(any(windows, target_os = "macos"))]
fn remove_profile_later(app: &tauri::AppHandle, profile: &str) {
    let Some(bytes) = ingle_core::files::profile_bytes(profile) else {
        return;
    };
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        for _ in 0..20 {
            if app.remove_profile(bytes).await.is_ok() {
                return;
            }
            let _ = tauri::async_runtime::spawn_blocking(|| {
                std::thread::sleep(std::time::Duration::from_millis(500));
            })
            .await;
        }
    });
}
```

2. Create `src-tauri/src/platform/windows.rs` with exactly this content:

```rust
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
```

3. Create `src-tauri/src/platform/macos.rs` with exactly this content:

```rust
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
```

4. Create `src-tauri/src/platform/linux.rs` with exactly this content:

```rust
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
```

Warnings about unused code are expected until S001.

## Acceptance criteria

- WHEN the gate runs THE SYSTEM SHALL compile the host on this computer. (verify-1)
- WHEN S001 has run THE SYSTEM SHALL prove this code in the real app. (verify of S001: SMOKE OK)

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T024`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T024`

The last line must be `GATE PASS T024`. If it is `GATE FAIL T024 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T024 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not change the given code. Every call was checked against Tauri 2.13.1.
- Do not run `cargo test -p ingle`.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T024`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T024: Add the system specific code
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```

# S001: Compose the host

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | S001 (seam), phase 4 |
| Depends on | T030 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 60 turns, 3 fix attempts |
| Seam | S001: core -> host (compose): Director, Mailbox, FileStore |
| Requirements | R2, R3, R4, R16 |

**Create:** none

**Modify:** `src-tauri/src/lib.rs`

**Read only:** `scripts/smoke.mjs`

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card S001`):

1. `cargo fmt --all -- --check` -> exit 0
2. `cargo clippy --locked --workspace --all-targets -- -D warnings` -> exit 0, output contains `Finished`
3. `pnpm tauri build --debug --no-bundle` -> exit 0, output contains `Built application at`
4. `node scripts/smoke.mjs` -> exit 0, output contains `SMOKE OK`
<!-- END GENERATED SCOPE -->

## Goal

The real app runs: window, host thread, pages, tray and shortcuts. Two test apps stay signed in after a restart and after a forced kill.

## Context

Seam core → host. It joins the director, the mailbox and the file store with the real engine. The self-test in this card is the most important proof of the whole plan.

## Contracts (do not modify)

`Action`, `Snapshot`, `EVENT_SNAPSHOT` and `Signal` come from `ingle_core::contracts`. The code below uses them as they are.

## Touch list

### src-tauri/src/lib.rs (modify)

Anchor: `// @seam:end` (last line of the file)

Replace everything above the anchor. Keep the anchor as the last line. The whole file after the change:

```rust
//! Puts the pieces together: window, host thread, page engine, tray, shortcuts.
mod engine;
mod key;
mod page_events;
mod platform;
mod shared;
mod shortcuts;
mod smoke;
mod tray;

use engine::TauriEngine;
use ingle_core::contracts::engine::Signal;
use ingle_core::contracts::ipc::{Action, Snapshot, EVENT_SNAPSHOT};
use ingle_core::director::Director;
use ingle_core::env::RealEnv;
use ingle_core::files::Folders;
use ingle_core::mailbox::{self, Mailbox};
use ingle_core::store::FileStore;
use shared::{Shared, BROWSER_ARGS};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::webview::WebviewBuilder;
use tauri::window::WindowBuilder;
use tauri::{AppHandle, Emitter, LogicalPosition, Manager, RunEvent, State, WebviewUrl, WindowEvent};
use tauri_plugin_autostart::ManagerExt;

/// The one command. `async` keeps it off the UI thread.
#[tauri::command]
async fn act(action: Action, mailbox: State<'_, Mailbox>) -> Result<Snapshot, String> {
    let mailbox = mailbox.inner().clone();
    tauri::async_runtime::spawn_blocking(move || mailbox.ask(action)).await.map_err(|e| e.to_string())?
}

pub fn run() {
    let smoke = smoke::Plan::from_args();
    let (mailbox, letters) = Mailbox::new();
    let mut builder = tauri::Builder::default();
    if smoke.is_none() {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, _args, _dir| tray::bring_to_front(app)));
        builder = builder.plugin(tauri_plugin_window_state::Builder::default().build());
    }
    let builder = builder
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, None))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, key, e| {
                    shortcuts::pressed(app, key, e.state());
                })
                .build(),
        )
        .manage(mailbox.clone())
        .invoke_handler(tauri::generate_handler![act])
        .setup(move |app| {
            let handle = app.handle().clone();
            let root = match &smoke {
                Some(plan) => plan.dir.clone(),
                None => app.path().app_local_data_dir()?,
            };
            let key = if smoke.is_some() { Some([1; 32]) } else { key::cookie_key() };
            let folders = Folders { root: root.clone() };
            let window = WindowBuilder::new(app, "main")
                .title("Ingle")
                .inner_size(1280.0, 800.0)
                .min_inner_size(720.0, 480.0)
                .build()?;
            let size = window.inner_size()?.to_logical::<f64>(window.scale_factor()?);
            let shell = WebviewBuilder::new("shell", WebviewUrl::App("index.html".into()))
                .additional_browser_args(BROWSER_ARGS)
                .data_directory(folders.shell())
                .auto_resize();
            window.add_child(shell, LogicalPosition::new(0.0, 0.0), size)?;
            let shared =
                Shared { mailbox: mailbox.clone(), folders, links_in_browser: Arc::new(AtomicBool::new(true)) };
            let links = shared.links_in_browser.clone();
            let engine = TauriEngine::new(handle.clone(), window, shared);
            let store = FileStore::new(root, key)?;
            let director = Director::new(engine, store, RealEnv, (size.width, size.height))?;
            let in_smoke = smoke.is_some();
            std::thread::spawn(move || {
                let mut login = None;
                mailbox::serve(director, letters, move |snapshot| {
                    links.store(snapshot.settings.links_in_browser, Ordering::Relaxed);
                    let wanted = snapshot.settings.open_at_login;
                    if !in_smoke && login.replace(wanted) != Some(wanted) {
                        let auto = handle.autolaunch();
                        let _ = if wanted { auto.enable() } else { auto.disable() };
                    }
                    let _ = handle.emit_to("shell", EVENT_SNAPSHOT, snapshot);
                });
            });
            mailbox::start_ticking(mailbox.clone());
            match smoke {
                Some(plan) => plan.start(mailbox.clone()),
                None => tray::try_build(app.handle()),
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() == "main" {
                main_window_event(window.app_handle(), window, event);
            }
        });
    #[cfg(target_os = "macos")]
    let builder = builder.on_web_content_process_terminate(|page| {
        if let Some(id) = page.label().strip_prefix("page-") {
            page.state::<Mailbox>().signal(Signal::Crashed { app: id.to_string() });
        }
    });
    let app = builder.build(tauri::generate_context!()).expect("Ingle could not start");
    app.run(|app, event| {
        if let RunEvent::ExitRequested { api, code: None, .. } = event {
            api.prevent_exit();
            app.state::<Mailbox>().tell(Action::Quit);
        }
    });
}

fn main_window_event(app: &AppHandle, window: &tauri::Window, event: &WindowEvent) {
    let mailbox = app.state::<Mailbox>();
    match event {
        WindowEvent::Resized(size) => {
            let size = size.to_logical::<f64>(window.scale_factor().unwrap_or(1.0));
            if size.width > 0.0 && size.height > 0.0 {
                mailbox.signal(Signal::Resized { w: size.width, h: size.height });
            }
        }
        WindowEvent::CloseRequested { api, .. } => {
            api.prevent_close();
            mailbox.signal(Signal::WindowClose);
        }
        WindowEvent::Focused(on) => shortcuts::set_active(app, *on || window.is_focused().unwrap_or(false)),
        _ => {}
    }
}
// @seam:end
```

## Steps

1. Replace the content of `src-tauri/src/lib.rs` with the code of the touch list.
2. Run `cargo fmt --all`.
3. Run the gate. The first build takes several minutes. The self-test opens a window four times and closes it by itself. Do not touch the window.
4. If the last line of the self-test is `SMOKE FAILED`, do not change the test or the script. Copy the line that starts with `SMOKE FAIL` into `handover/BLOCKED.md` and stop. The planner needs it.

## Acceptance criteria

- WHEN the app starts twice THE SYSTEM SHALL show both test apps signed in and apart from each other. (verify-4: SMOKE PASS restart)
- WHEN the app was killed THE SYSTEM SHALL show both test apps signed in. (verify-4: SMOKE PASS afterkill)
- THE SYSTEM SHALL compile without warnings. (verify-2)

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check S001`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card S001`

The last line must be `GATE PASS S001`. If it is `GATE FAIL S001 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL S001 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not change `scripts/smoke.mjs` or `src-tauri/src/smoke.rs`.
- Do not add permissions to `src-tauri/capabilities/default.json`.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS S001`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### S001: Compose the host
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```

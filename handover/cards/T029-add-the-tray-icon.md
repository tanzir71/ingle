# T029: Add the tray icon

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T029 (build), phase 4 |
| Depends on | T028 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R4 |

**Create:** none

**Modify:** `src-tauri/src/tray.rs`

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T029`):

1. `cargo check --locked -p ingle` -> exit 0, output contains `Finished`
<!-- END GENERATED SCOPE -->

## Goal

The tray brings the window back or quits safely.

## Context

Closing the window keeps Ingle running by default, so alerts still arrive.

## Contracts (do not modify)

None beyond the code in the steps.

## Current state

`src-tauri/src/tray.rs` holds only its first doc comment line.

## Steps

1. Replace the content of `src-tauri/src/tray.rs` with exactly this content:

```rust
//! The tray icon: bring the window back, or quit safely.
use ingle_core::contracts::ipc::Action;
use ingle_core::mailbox::Mailbox;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

pub fn bring_to_front(app: &AppHandle) {
    if let Some(window) = app.get_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

/// Some Linux desktops have no tray and the tray library panics there. Ingle must still start.
pub fn try_build(app: &AppHandle) {
    let built = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| build(app)));
    if !matches!(built, Ok(Ok(()))) {
        eprintln!("Ingle runs without a tray icon");
    }
}

fn build(app: &AppHandle) -> tauri::Result<()> {
    let show = MenuItem::with_id(app, "show", "Show Ingle", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let mut tray = TrayIconBuilder::with_id("main")
        .tooltip("Ingle")
        .menu(&Menu::with_items(app, &[&show, &quit])?)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "show" => bring_to_front(app),
            "quit" => {
                bring_to_front(app);
                app.state::<Mailbox>().tell(Action::Quit);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                bring_to_front(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}
```

Warnings about unused code are expected until S001.

## Acceptance criteria

- WHEN the gate runs THE SYSTEM SHALL compile the host on this computer. (verify-1)
- WHEN S001 has run THE SYSTEM SHALL prove this code in the real app. (verify of S001: SMOKE OK)

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T029`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T029`

The last line must be `GATE PASS T029`. If it is `GATE FAIL T029 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T029 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not change the given code. Every call was checked against Tauri 2.13.1.
- Do not run `cargo test -p ingle`.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T029`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T029: Add the tray icon
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```

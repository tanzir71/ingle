# T028: Add the shortcuts

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T028 (build), phase 4 |
| Depends on | T027 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R11 |

**Create:** none

**Modify:** `src-tauri/src/shortcuts.rs`

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T028`):

1. `cargo check --locked -p ingle` -> exit 0, output contains `Finished`
<!-- END GENERATED SCOPE -->

## Goal

Ctrl T, Ctrl Shift S, Ctrl Tab and Ctrl Alt 1 to 9 work while a web page has the keyboard.

## Context

Key presses inside a web page never reach the interface. So the shortcuts are registered with the system, but only while Ingle is in front.

## Contracts (do not modify)

None beyond the code in the steps.

## Current state

`src-tauri/src/shortcuts.rs` holds only its first doc comment line.

## Steps

1. Replace the content of `src-tauri/src/shortcuts.rs` with exactly this content:

```rust
//! Shortcuts that work while a web page has the keyboard.
//! They are registered with the system only while an Ingle window is in front.
use ingle_core::contracts::ipc::{Action, EVENT_SHORTCUT};
use ingle_core::mailbox::Mailbox;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

const MAIN: Modifiers = if cfg!(target_os = "macos") { Modifiers::SUPER } else { Modifiers::CONTROL };

enum Press {
    /// Told to the shell as `EVENT_SHORTCUT`.
    Shell(&'static str),
    Act(Action),
}

fn table() -> Vec<(Shortcut, Press)> {
    let digits = [
        Code::Digit1,
        Code::Digit2,
        Code::Digit3,
        Code::Digit4,
        Code::Digit5,
        Code::Digit6,
        Code::Digit7,
        Code::Digit8,
        Code::Digit9,
    ];
    let mut list = vec![
        (Shortcut::new(Some(MAIN), Code::KeyT), Press::Shell("command")),
        (Shortcut::new(Some(MAIN | Modifiers::SHIFT), Code::KeyS), Press::Shell("later")),
        (Shortcut::new(Some(Modifiers::CONTROL), Code::Tab), Press::Act(Action::NextApp { back: false })),
        (
            Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::Tab),
            Press::Act(Action::NextApp { back: true }),
        ),
    ];
    for (i, code) in digits.into_iter().enumerate() {
        let key = Shortcut::new(Some(MAIN | Modifiers::ALT), code);
        list.push((key, Press::Act(Action::OpenWorkspaceNumber { number: i + 1 })));
    }
    list
}

pub fn set_active(app: &AppHandle, on: bool) {
    let keys = app.global_shortcut();
    for (key, _) in table() {
        // Another program may own a shortcut. The rest must still work.
        let _ = if on { keys.register(key) } else { keys.unregister(key) };
    }
}

pub fn pressed(app: &AppHandle, key: &Shortcut, state: ShortcutState) {
    if state != ShortcutState::Pressed {
        return;
    }
    let Some((_, press)) = table().into_iter().find(|(k, _)| k == key) else {
        return;
    };
    match press {
        Press::Shell(name) => {
            if let Some(shell) = app.get_webview("shell") {
                let _ = shell.set_focus();
            }
            let _ = app.emit_to("shell", EVENT_SHORTCUT, name);
        }
        Press::Act(action) => app.state::<Mailbox>().tell(action),
    }
}
```

Warnings about unused code are expected until S001.

## Acceptance criteria

- WHEN the gate runs THE SYSTEM SHALL compile the host on this computer. (verify-1)
- WHEN S001 has run THE SYSTEM SHALL prove this code in the real app. (verify of S001: SMOKE OK)

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T028`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T028`

The last line must be `GATE PASS T028`. If it is `GATE FAIL T028 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T028 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not change the given code. Every call was checked against Tauri 2.13.1.
- Do not run `cargo test -p ingle`.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T028`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T028: Add the shortcuts
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```

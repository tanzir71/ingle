# T023: Add the key and the shared page settings

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T023 (build), phase 4 |
| Depends on | C3 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R2, R5 |

**Create:** none

**Modify:** `src-tauri/src/key.rs`, `src-tauri/src/shared.rs`

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T023`):

1. `cargo check --locked -p ingle` -> exit 0, output contains `Finished`
<!-- END GENERATED SCOPE -->

## Goal

The host can fetch the cookie key from the system keychain, and all pages share one set of engine settings.

## Context

First host card. T026 and T027 use `Shared` and the macro `common_settings!`.

## Contracts (do not modify)

None beyond the code in the steps.

## Current state

`src-tauri/src/key.rs` holds only its first doc comment line.
`src-tauri/src/shared.rs` holds only its first doc comment line.

## Steps

1. Replace the content of `src-tauri/src/key.rs` with exactly this content:

```rust
//! The encryption key for kept cookies.

/// The key that protects kept cookies. Lives in the system keychain, made on first use.
/// None when the system has no keychain: Ingle then keeps no short cookies.
pub fn cookie_key() -> Option<[u8; 32]> {
    let entry = keyring::Entry::new("com.tanziro.ingle", "cookie-key").ok()?;
    if let Ok(bytes) = entry.get_secret() {
        return bytes.try_into().ok();
    }
    let mut key = [0u8; 32];
    getrandom::fill(&mut key).ok()?;
    entry.set_secret(&key).ok()?;
    Some(key)
}
```

2. Replace the content of `src-tauri/src/shared.rs` with exactly this content:

```rust
//! What pages and sign-in windows have in common.
use ingle_core::files::Folders;
use ingle_core::mailbox::Mailbox;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

/// Same string for every page: WebView2 refuses to share a folder between different settings.
/// Leaving out `msSmartScreenProtection` keeps SmartScreen on.
pub const BROWSER_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI";

/// Facts the page callbacks need without asking the director.
#[derive(Clone)]
pub struct Shared {
    pub mailbox: Mailbox,
    pub folders: Folders,
    pub links_in_browser: Arc<AtomicBool>,
}

/// Applies the settings every page and every sign-in window shares.
macro_rules! common_settings {
    ($builder:expr, $shared:expr, $profile:expr) => {{
        #[allow(unused_mut)]
        let mut b = $builder
            .additional_browser_args($crate::shared::BROWSER_ARGS)
            .data_directory($shared.folders.pages($profile))
            .disable_drag_drop_handler()
            .zoom_hotkeys_enabled(true);
        #[cfg(any(windows, target_os = "macos"))]
        if let Some(bytes) = ingle_core::files::profile_bytes($profile) {
            b = b.profile_identifier(bytes);
        }
        b
    }};
}
pub(crate) use common_settings;
```

Warnings about unused code are expected until S001.

## Acceptance criteria

- WHEN the gate runs THE SYSTEM SHALL compile the host on this computer. (verify-1)
- WHEN S001 has run THE SYSTEM SHALL prove this code in the real app. (verify of S001: SMOKE OK)

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T023`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T023`

The last line must be `GATE PASS T023`. If it is `GATE FAIL T023 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T023 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not add `user_agent` anywhere. Ingle does not imitate another browser (R10).
- Do not change the given code. Every call was checked against Tauri 2.13.1.
- Do not run `cargo test -p ingle`.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T023`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T023: Add the key and the shared page settings
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```

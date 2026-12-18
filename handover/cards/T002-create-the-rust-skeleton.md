# T002: Create the Rust skeleton

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T002 (skeleton), phase 1 |
| Depends on | T001 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |

**Create:** `Cargo.toml`, `rustfmt.toml`, `crates/core/Cargo.toml`, `crates/core/src/lib.rs`, `src-tauri/Cargo.toml`, `src-tauri/build.rs`, `src-tauri/tauri.conf.json`, `src-tauri/capabilities/default.json`, `src-tauri/src/main.rs`, `src-tauri/src/lib.rs`, `crates/core/src/badge.rs`, `crates/core/src/catalog.rs`, `crates/core/src/crash.rs`, `crates/core/src/env.rs`, `crates/core/src/files.rs`, `crates/core/src/layout.rs`, `crates/core/src/links.rs`, `crates/core/src/mailbox.rs`, `crates/core/src/quiet.rs`, `crates/core/src/report.rs`, `crates/core/src/setup.rs`, `crates/core/src/signin.rs`, `crates/core/src/site.rs`, `crates/core/src/store.rs`, `crates/core/src/vault.rs`, `crates/core/src/director/mod.rs`, `src-tauri/src/engine.rs`, `src-tauri/src/key.rs`, `src-tauri/src/page_events.rs`, `src-tauri/src/platform/mod.rs`, `src-tauri/src/shared.rs`, `src-tauri/src/shortcuts.rs`, `src-tauri/src/smoke.rs`, `src-tauri/src/tray.rs`

**Modify:** none

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T002`):

1. `cargo test --locked -p ingle-core` -> exit 0, output contains `test result: ok`
2. `cargo check --locked -p ingle` -> exit 0, output contains `Finished`
<!-- END GENERATED SCOPE -->

## Goal

Both Rust packages compile. The core is empty, the host opens one window with the interface in it.

## Context

Second card. `Cargo.lock`, the contract files in `crates/core/src/contracts/`, `crates/core/catalog.json` and `src-tauri/icons/` already exist. Later cards fill one file each.

## Contracts (do not modify)

None beyond the code in the steps.

## Current state

The files to create do not exist yet.

## Steps

1. Create `Cargo.toml` with exactly this content:

```toml
[workspace]
resolver = "2"
members = ["crates/core", "src-tauri"]
default-members = ["crates/core", "src-tauri"]

[profile.release]
lto = "thin"
codegen-units = 1
strip = true
```

2. Create `rustfmt.toml` with exactly this content:

```toml
max_width = 120
use_small_heuristics = "Max"
```

3. Create `crates/core/Cargo.toml` with exactly this content:

```toml
[package]
name = "ingle-core"
version = "0.1.0"
edition = "2021"
license = "Apache-2.0"
publish = false

[dependencies]
serde = { version = "=1.0.230", features = ["derive"] }
serde_json = "=1.0.157"
thiserror = "=2.0.21"
url = { version = "=2.5.9", features = ["serde"] }
psl = "=2.1.281"
chacha20poly1305 = "=0.10.1"
getrandom = "=0.4.4"

[dev-dependencies]
tempfile = "=3.27.0"
```

4. Create `crates/core/src/lib.rs` with exactly this content:

```rust
//! Everything Ingle decides, with no window and no web engine. The `src-tauri` crate does the rest.
pub mod badge;
pub mod catalog;
pub mod contracts;
pub mod crash;
pub mod director;
pub mod env;
pub mod files;
pub mod layout;
pub mod links;
pub mod mailbox;
pub mod quiet;
pub mod report;
pub mod setup;
pub mod signin;
pub mod site;
pub mod store;
pub mod vault;
```

5. Create `src-tauri/Cargo.toml` with exactly this content:

```toml
[package]
name = "ingle"
version = "0.1.0"
edition = "2021"
license = "Apache-2.0"
publish = false

[lib]
name = "ingle_host"

[[bin]]
name = "ingle"
path = "src/main.rs"

[build-dependencies]
tauri-build = { version = "=2.8.1", features = [] }

[dependencies]
ingle-core = { path = "../crates/core" }
tauri = { version = "=2.13.1", features = ["unstable", "devtools", "tray-icon", "image-png"] }
tauri-plugin-single-instance = "=2.5.5"
tauri-plugin-window-state = "=2.5.1"
tauri-plugin-notification = "=2.8.1"
tauri-plugin-global-shortcut = "=2.4.1"
tauri-plugin-autostart = "=2.7.0"
tauri-plugin-opener = "=2.7.3"
tauri-plugin-dialog = "=2.9.0"
serde = { version = "=1.0.230", features = ["derive"] }
serde_json = "=1.0.157"
url = "=2.5.9"
getrandom = "=0.4.4"
keyring = "=4.2.0"

[target.'cfg(windows)'.dependencies]
webview2-com = "=0.39.1"
windows-core = "0.62"

[target.'cfg(target_os = "linux")'.dependencies]
webkit2gtk = { version = "3", features = ["v2_40"] }
```

6. Create `src-tauri/build.rs` with exactly this content:

```rust
fn main() {
    tauri_build::build();
}
```

7. Create `src-tauri/tauri.conf.json` with exactly this content:

```json
{
  "$schema": "https://schema.tauri.app/config/2",
  "productName": "Ingle",
  "version": "0.1.0",
  "identifier": "com.tanziro.ingle",
  "build": {
    "beforeDevCommand": "pnpm dev",
    "devUrl": "http://localhost:1420",
    "beforeBuildCommand": "pnpm build",
    "frontendDist": "../dist"
  },
  "app": {
    "windows": [],
    "security": {
      "csp": "default-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; connect-src ipc: http://ipc.localhost"
    }
  },
  "bundle": {
    "active": true,
    "targets": "all",
    "category": "Productivity",
    "shortDescription": "A browser for the apps you never close",
    "license": "Apache-2.0",
    "icon": ["icons/32x32.png", "icons/128x128.png", "icons/128x128@2x.png", "icons/icon.icns", "icons/icon.ico"],
    "macOS": { "minimumSystemVersion": "14.0" },
    "windows": { "webviewInstallMode": { "type": "downloadBootstrapper" } }
  }
}
```

8. Create `src-tauri/capabilities/default.json` with exactly this content:

```json
{
  "$schema": "../gen/schemas/desktop-schema.json",
  "identifier": "shell",
  "description": "Only Ingle's own interface may talk to Rust. Web pages and sign-in windows get nothing.",
  "webviews": ["shell"],
  "permissions": ["core:default", "dialog:default"]
}
```

9. Create `src-tauri/src/main.rs` with exactly this content:

```rust
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    ingle_host::run();
}
```

10. Create `src-tauri/src/lib.rs` with exactly this content:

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

use tauri::webview::WebviewBuilder;
use tauri::window::WindowBuilder;
use tauri::{LogicalPosition, WebviewUrl};

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let window = WindowBuilder::new(app, "main").title("Ingle").inner_size(1280.0, 800.0).build()?;
            let shell = WebviewBuilder::new("shell", WebviewUrl::App("index.html".into())).auto_resize();
            window.add_child(shell, LogicalPosition::new(0.0, 0.0), window.inner_size()?)?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("Ingle could not start");
}
// @seam:end
```

11. Create these files. Each holds exactly one line:

| File | Its only line |
|---|---|
| `crates/core/src/badge.rs` | `` //! Reads an unread mark from a page title. `` |
| `crates/core/src/catalog.rs` | `` //! The built-in list of services, read from `catalog.json`. `` |
| `crates/core/src/crash.rs` | `` //! Decides whether a crashed page is loaded again. `` |
| `crates/core/src/env.rs` | `` //! The real clock and real random ids. `` |
| `crates/core/src/files.rs` | `` //! Folders, download names and profile numbers. `` |
| `crates/core/src/layout.rs` | `` //! The rectangle a web page gets. Numbers match the Figma variables `shell/*`. `` |
| `crates/core/src/links.rs` | `` //! Where a link goes that asks for a new window. `` |
| `crates/core/src/mailbox.rs` | `` //! The host thread owns the director. Everyone else sends it letters. `` |
| `crates/core/src/quiet.rs` | `` //! Quiet rules: who is silent, and until when. `` |
| `crates/core/src/report.rs` | `` //! Parses what the page script collected. The page is not trusted: everything is limited. `` |
| `crates/core/src/setup.rs` | `` //! Export and import of apps, workspaces and saved pages. Never contains sign-ins. `` |
| `crates/core/src/signin.rs` | `` //! Decides what kind of page an app is showing. `` |
| `crates/core/src/site.rs` | `` //! Addresses: cleaning what the user typed, and telling sites apart. `` |
| `crates/core/src/store.rs` | `` //! Saves the library as JSON and the kept cookies as encrypted files. `` |
| `crates/core/src/vault.rs` | `` //! Encrypts the kept cookies. `` |
| `crates/core/src/director/mod.rs` | `` //! The one place that changes state. `` |
| `src-tauri/src/engine.rs` | `` //! The system web engine behind the `Engine` port. `` |
| `src-tauri/src/key.rs` | `` //! The encryption key for kept cookies. `` |
| `src-tauri/src/page_events.rs` | `` //! Callbacks of a hosted page. `` |
| `src-tauri/src/platform/mod.rs` | `` //! What differs per system. `` |
| `src-tauri/src/shared.rs` | `` //! What pages and sign-in windows have in common. `` |
| `src-tauri/src/shortcuts.rs` | `` //! Shortcuts that work while a web page has the keyboard. `` |
| `src-tauri/src/smoke.rs` | `` //! Proves on this computer that sign-ins survive. `` |
| `src-tauri/src/tray.rs` | `` //! The tray icon. `` |


## Acceptance criteria

- WHEN `cargo test` runs for `ingle-core` THE SYSTEM SHALL compile all contract files. (verify-1)
- WHEN `cargo check` runs for `ingle` THE SYSTEM SHALL compile the window host. (verify-2)

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T002`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T002`

The last line must be `GATE PASS T002`. If it is `GATE FAIL T002 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T002 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not run `cargo update` or `cargo add`.
- Do not run `cargo test -p ingle`. On Windows those test programs do not start.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T002`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T002: Create the Rust skeleton
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```

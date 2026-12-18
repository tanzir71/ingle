# T027: Add the web engine

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T027 (build), phase 4 |
| Depends on | T026 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R2, R3, R5 |

**Create:** none

**Modify:** `src-tauri/src/engine.rs`

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T027`):

1. `cargo check --locked -p ingle` -> exit 0, output contains `Finished`
<!-- END GENERATED SCOPE -->

## Goal

The port `Engine` drives real web pages.

## Context

Uses T023 to T026. Runs on the host thread only.

## Contracts (do not modify)

None beyond the code in the steps.

## Current state

`src-tauri/src/engine.rs` holds only its first doc comment line.

## Steps

1. Replace the content of `src-tauri/src/engine.rs` with exactly this content:

```rust
//! The system web engine behind the `Engine` port. Runs on the host thread only.
use crate::shared::{common_settings, Shared};
use crate::{page_events, platform};
use ingle_core::contracts::engine::{Engine, PageSpec, Rect};
use ingle_core::contracts::model::{CoreError, KeptCookie, Result};
use ingle_core::files::profile_bytes;
use std::collections::HashMap;
use tauri::webview::cookie::{Expiration, SameSite};
use tauri::webview::{Cookie, WebviewBuilder};
use tauri::{AppHandle, LogicalPosition, LogicalSize, Manager, Position, Size, Url, Webview, WebviewUrl, Window, Wry};
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_opener::OpenerExt;

pub struct TauriEngine {
    app: AppHandle,
    window: Window<Wry>,
    shared: Shared,
    pages: HashMap<String, Webview<Wry>>,
}

fn oops(e: impl std::fmt::Display) -> CoreError {
    CoreError::Engine(e.to_string())
}

impl TauriEngine {
    pub fn new(app: AppHandle, window: Window<Wry>, shared: Shared) -> Self {
        TauriEngine { app, window, shared, pages: HashMap::new() }
    }

    fn with(&self, app: &str, f: impl FnOnce(&Webview<Wry>) -> tauri::Result<()>) -> Result<()> {
        match self.pages.get(app) {
            Some(page) => f(page).map_err(oops),
            None => Ok(()),
        }
    }
}

fn bounds(r: Rect) -> tauri::Rect {
    tauri::Rect {
        position: Position::Logical(LogicalPosition::new(r.x, r.y)),
        size: Size::Logical(LogicalSize::new(r.w, r.h)),
    }
}

impl Engine for TauriEngine {
    fn open(&mut self, spec: &PageSpec) -> Result<()> {
        if profile_bytes(&spec.profile).is_none() {
            return Err(oops("bad profile id"));
        }
        let target: Url = spec.url.parse().map_err(oops)?;
        let blank: Url = "about:blank".parse().map_err(oops)?;
        let first = if spec.cookies.is_empty() { target.clone() } else { blank };
        let builder = WebviewBuilder::new(format!("page-{}", spec.app), WebviewUrl::External(first));
        let builder = common_settings!(builder, self.shared, &spec.profile)
            .devtools(true)
            .initialization_script(include_str!("page_script.js"));
        let builder = page_events::attach(builder, &self.app, &self.shared, spec, &target);
        let page = self
            .window
            .add_child(
                builder,
                LogicalPosition::new(spec.rect.x, spec.rect.y),
                LogicalSize::new(spec.rect.w, spec.rect.h),
            )
            .map_err(oops)?;
        page.hide().map_err(oops)?;
        platform::watch(&page, &spec.app, &self.shared.mailbox).map_err(oops)?;
        if !spec.cookies.is_empty() {
            for c in &spec.cookies {
                page.set_cookie(to_cookie(c)).map_err(oops)?;
            }
            page.navigate(target).map_err(oops)?;
        }
        self.pages.insert(spec.app.clone(), page);
        Ok(())
    }

    fn show(&mut self, app: &str, rect: Rect) -> Result<()> {
        self.with(app, |p| {
            p.set_bounds(bounds(rect))?;
            p.show()?;
            p.set_focus()
        })
    }

    fn place(&mut self, app: &str, rect: Rect) -> Result<()> {
        self.with(app, |p| p.set_bounds(bounds(rect)))
    }

    fn hide(&mut self, app: &str) -> Result<()> {
        self.with(app, |p| p.hide())
    }

    fn close(&mut self, app: &str) -> Result<()> {
        match self.pages.remove(app) {
            Some(page) => page.close().map_err(oops),
            None => Ok(()),
        }
    }

    fn go(&mut self, app: &str, url: &str) -> Result<()> {
        let url: Url = url.parse().map_err(oops)?;
        self.with(app, |p| p.navigate(url))
    }

    fn back(&mut self, app: &str) -> Result<()> {
        self.with(app, |p| p.eval("history.back()"))
    }

    fn forward(&mut self, app: &str) -> Result<()> {
        self.with(app, |p| p.eval("history.forward()"))
    }

    fn reload(&mut self, app: &str) -> Result<()> {
        self.with(app, |p| p.reload())
    }

    fn poll(&mut self, app: &str) -> Result<()> {
        let mailbox = self.shared.mailbox.clone();
        let id = app.to_string();
        self.with(app, |p| {
            p.eval_with_callback("window.__ingle_take ? window.__ingle_take() : null", move |json| {
                mailbox.signal(ingle_core::contracts::engine::Signal::Report { app: id.clone(), json });
            })
        })
    }

    fn short_cookies(&mut self, app: &str) -> Result<Vec<KeptCookie>> {
        let Some(page) = self.pages.get(app) else {
            return Ok(vec![]);
        };
        let all = page.cookies().map_err(oops)?;
        Ok(all.iter().filter(|c| is_short(c)).map(from_cookie).collect())
    }

    fn clear_profile(&mut self, profile: &str) -> Result<()> {
        platform::clear_profile(&self.app, &self.shared.folders, profile);
        Ok(())
    }

    fn open_in_browser(&mut self, url: &str) -> Result<()> {
        self.app.opener().open_url(url, None::<&str>).map_err(oops)
    }

    fn notify(&mut self, title: &str, body: &str) -> Result<()> {
        self.app.notification().builder().title(title).body(body).show().map_err(oops)
    }

    fn set_badge(&mut self, count: u32) -> Result<()> {
        platform::set_badge(&self.window, count).map_err(oops)
    }

    fn focus_shell(&mut self) -> Result<()> {
        match self.app.get_webview("shell") {
            Some(shell) => shell.set_focus().map_err(oops),
            None => Ok(()),
        }
    }

    fn hide_window(&mut self) -> Result<()> {
        self.window.hide().map_err(oops)
    }

    fn exit(&mut self) -> Result<()> {
        self.app.exit(0);
        Ok(())
    }
}

fn is_short(c: &Cookie<'static>) -> bool {
    c.max_age().is_none() && matches!(c.expires(), None | Some(Expiration::Session))
}

fn from_cookie(c: &Cookie<'static>) -> KeptCookie {
    KeptCookie {
        name: c.name().into(),
        value: c.value().into(),
        domain: c.domain().unwrap_or("").into(),
        path: c.path().unwrap_or("/").into(),
        secure: c.secure().unwrap_or(false),
        http_only: c.http_only().unwrap_or(false),
        same_site: c.same_site().map(|s| s.to_string()).unwrap_or_default(),
    }
}

fn to_cookie(k: &KeptCookie) -> Cookie<'static> {
    let mut b = Cookie::build((k.name.clone(), k.value.clone()))
        .domain(k.domain.clone())
        .path(k.path.clone())
        .secure(k.secure)
        .http_only(k.http_only);
    b = match k.same_site.as_str() {
        "Strict" => b.same_site(SameSite::Strict),
        "Lax" => b.same_site(SameSite::Lax),
        "None" => b.same_site(SameSite::None),
        _ => b,
    };
    b.build()
}
```

Warnings about unused code are expected until S001.

## Acceptance criteria

- WHEN the gate runs THE SYSTEM SHALL compile the host on this computer. (verify-1)
- WHEN S001 has run THE SYSTEM SHALL prove this code in the real app. (verify of S001: SMOKE OK)

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T027`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T027`

The last line must be `GATE PASS T027`. If it is `GATE FAIL T027 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T027 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not change the given code. Every call was checked against Tauri 2.13.1.
- Do not run `cargo test -p ingle`.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T027`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T027: Add the web engine
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```

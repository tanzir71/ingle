# T018: Add page placing and opening

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T018 (build), phase 3 |
| Depends on | T017 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R2, R5, R11 |

**Create:** none

**Modify:** `crates/core/src/director/pages.rs`

**Read only:** `crates/core/src/director/mod.rs`, `crates/core/tests/common/mod.rs`

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T018`):

1. `cargo test --locked -p ingle-core --test director_apps` -> exit 0, output contains `test result: ok. 10 passed`
<!-- END GENERATED SCOPE -->

## Goal

Exactly one page is visible, at the right place, and every app opens with its own profile and its kept cookies.

## Context

Follows T017. The method `arrange` makes the engine match the state after every change.

## Contracts (do not modify)

None beyond the code in the steps.

## Current state

`crates/core/src/director/pages.rs` holds empty methods from T016.

## Steps

1. Replace the content of `crates/core/src/director/pages.rs` with exactly this content:

```rust
//! Web pages: which one is visible, where, opening and closing.
use super::{Director, Live};
use crate::contracts::engine::{Engine, Env, PageSpec, Store};
use crate::contracts::ipc::View;
use crate::contracts::model::{Ms, Result};
use crate::layout::{page_rect, Frame};
use crate::site::clean_url;

pub(crate) const BLANK: &str = "about:blank";
pub(crate) const SAVE_TIME: Ms = 3000;

impl<E: Engine, S: Store, V: Env> Director<E, S, V> {
    /// Makes the visible page match the state. Safe to call at any time.
    pub(crate) fn arrange(&mut self) -> Result<()> {
        let want = match self.view() {
            View::Page => self.lib.active_app.clone(),
            _ => None,
        };
        let old = self.shown.as_ref().map(|(id, _)| id.clone());
        if old != want {
            if let Some(id) = old {
                if self.live(&id).open {
                    self.engine.hide(&id)?;
                }
                self.shown = None;
                if want.is_none() {
                    self.engine.focus_shell()?;
                }
            }
        }
        let Some(id) = want else {
            return Ok(());
        };
        let rect = page_rect(&Frame {
            window_w: self.size.0,
            window_h: self.size.1,
            rail: self.lib.settings.rail,
            panel: self.panel.is_some(),
            strip: self.strip().is_some(),
            command: self.command,
        });
        if !self.live(&id).open {
            self.open_page(&id)?;
            self.shown = None;
        }
        match &self.shown {
            None => self.engine.show(&id, rect)?,
            Some((_, r)) if *r != rect => self.engine.place(&id, rect)?,
            Some(_) => {}
        }
        self.shown = Some((id, rect));
        Ok(())
    }

    /// Creates the hidden page with its own sign-in, at the address it was left on.
    pub(crate) fn open_page(&mut self, id: &str) -> Result<()> {
        let app = self.app(id)?.clone();
        if self.retiring.remove(id).is_some() {
            self.engine.close(id)?;
        }
        let cookies = if self.lib.settings.keep_short_cookies {
            self.store.load_cookies(&app.profile).unwrap_or_default()
        } else {
            vec![]
        };
        let rect = page_rect(&Frame {
            window_w: self.size.0,
            window_h: self.size.1,
            rail: self.lib.settings.rail,
            panel: false,
            strip: false,
            command: 0.0,
        });
        let url = app.last_url.unwrap_or(app.url);
        self.engine.open(&PageSpec { app: app.id, profile: app.profile, url, rect, cookies })?;
        let live = self.live(id);
        live.open = true;
        live.stopped = false;
        self.queue.retain(|q| q != id);
        Ok(())
    }

    /// Destroys the page at once. Use `sleep` when the app has time to save.
    pub(crate) fn close_page(&mut self, id: &str) -> Result<()> {
        self.retiring.remove(id);
        if self.live(id).open {
            self.engine.close(id)?;
        }
        if self.shown.as_ref().is_some_and(|(s, _)| s == id) {
            self.shown = None;
        }
        self.live.insert(id.to_string(), Live::default());
        Ok(())
    }

    pub(crate) fn go(&mut self, url: &str) -> Result<()> {
        let url = clean_url(url)?.to_string();
        self.asked = None;
        self.command = 0.0;
        self.with_active(|d, id| {
            if d.live(id).open {
                d.engine.go(id, &url)
            } else {
                d.app_mut(id)?.last_url = Some(url);
                Ok(())
            }
        })
    }

    pub(crate) fn open_in_browser(&mut self) -> Result<()> {
        self.with_active(|d, id| {
            let app = d.app(id)?.clone();
            let refused = d.live(id).refused;
            let here = d.live(id).url.clone().filter(|_| !refused);
            d.engine.open_in_browser(&here.unwrap_or(app.url))
        })
    }

    /// Gives this app, and every app that shares its sign-in, a fresh empty profile.
    pub(crate) fn sign_out(&mut self, id: &str) -> Result<()> {
        let old = self.app(id)?.profile.clone();
        let fresh = self.env.new_id();
        let ids: Vec<String> = self.lib.apps.iter().filter(|a| a.profile == old).map(|a| a.id.clone()).collect();
        for other in &ids {
            self.close_page(other)?;
            let app = self.app_mut(other)?;
            app.profile = fresh.clone();
            app.was_signed_in = false;
            app.last_url = None;
        }
        self.drop_profile_if_unused(&old)
    }

    pub(crate) fn drop_profile_if_unused(&mut self, profile: &str) -> Result<()> {
        if self.lib.apps.iter().any(|a| a.profile == profile) {
            return Ok(());
        }
        self.store.forget_cookies(profile)?;
        self.engine.clear_profile(profile)
    }
}
```


## Acceptance criteria

- THE SYSTEM SHALL hold this rule: first run then first app. (test: "first_run_then_first_app")
- THE SYSTEM SHALL hold this rule: bad address is reported and changes nothing. (test: "bad_address_is_reported_and_changes_nothing")
- THE SYSTEM SHALL hold this rule: two copies stay apart unless shared. (test: "two_copies_stay_apart_unless_shared")
- THE SYSTEM SHALL hold this rule: select next and previous wrap around. (test: "select_next_and_previous_wrap_around")
- THE SYSTEM SHALL hold this rule: workspaces remember their last app. (test: "workspaces_remember_their_last_app")
- THE SYSTEM SHALL hold this rule: move inside a workspace. (test: "move_inside_a_workspace")
- THE SYSTEM SHALL hold this rule: removing the active app selects its neighbour and clears the sign in. (test: "removing_the_active_app_selects_its_neighbour_and_clears_the_sign_in")
- THE SYSTEM SHALL hold this rule: a shared sign in survives removal of one app. (test: "a_shared_sign_in_survives_removal_of_one_app")
- THE SYSTEM SHALL hold this rule: edit changes fields and a new sign in reopens the page. (test: "edit_changes_fields_and_a_new_sign_in_reopens_the_page")
- THE SYSTEM SHALL hold this rule: only empty workspaces can go. (test: "only_empty_workspaces_can_go")

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T018`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T018`

The last line must be `GATE PASS T018`. If it is `GATE FAIL T018 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T018 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not change `mod.rs`, `snapshot.rs` or another part of the director.
- Do not change the given code. The order of the engine calls matters for sign-ins.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T018`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T018: Add page placing and opening
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```

# T020: Implement counts, notifications and saved pages

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T020 (build), phase 3 |
| Depends on | T019 |
| Effort | max |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R7, R8, R12, R13 |

**Create:** `crates/core/tests/director_attention.rs`

**Modify:** `crates/core/src/director/attention.rs`

**Read only:** `crates/core/src/director/mod.rs`, `crates/core/tests/common/mod.rs`

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T020`):

1. `cargo test --locked -p ingle-core --test director_attention` -> exit 0, output contains `test result: ok. 8 passed`
2. `cargo test --locked -p ingle-core --test director_pages` -> exit 0, output contains `test result: ok. 13 passed`
<!-- END GENERATED SCOPE -->

## Goal

Rows, workspaces and the taskbar show what is waiting. Notifications respect quiet. Saved pages come back once.

## Context

Follows T019. Completes the tests of `director_pages`.

## Contracts (do not modify)

The state you work on, from `crates/core/src/director/mod.rs` (T016):

```rust
// self.lib: Library          everything that is saved
// self.live: HashMap<Id, Live>, self.live(id) -> &mut Live
// Live { open, title: String, url: Option<String>, title_mark: Option<Mark>, own_mark: Option<Mark>,
//        signed_out_at: Option<Ms>, strip_hidden, refused, stopped, crashes }
// self.engine: E, self.store: S, self.env: V
// self.asked: Option<View>, self.panel, self.command: f64, self.online: bool, self.badge: u32
// self.queue: VecDeque<Id>, self.last_in: HashMap<Id, Id>
// self.with_active(|d, id| ...)   runs only when an app is active
// `arrange`, `update_badge` and saving run by themselves after every action. Never call them.
```

The exact fields of `App`, `Workspace`, `Saved` and `Library` are in `crates/core/src/contracts/model.rs`.

## Current state

`crates/core/src/director/attention.rs` holds these empty methods. Keep every signature:

```rust
//! Unread marks, notifications, saved pages that come back.
use super::Director;
use crate::contracts::engine::{Engine, Env, Store};
use crate::contracts::ipc::{Status, Strip};
use crate::contracts::model::{App, Ms, Result};

impl<E: Engine, S: Store, V: Env> Director<E, S, V> {
    pub(crate) fn title(&mut self, _id: &str, _title: String) -> Result<()> {
        Ok(())
    }
    pub(crate) fn report(&mut self, _id: &str, _json: &str) -> Result<()> {
        Ok(())
    }
    pub(crate) fn status_of(&self, _app: &App) -> Status {
        Status::Live
    }
    pub(crate) fn strip(&self) -> Option<Strip> {
        None
    }
    pub(crate) fn dismiss_strip(&mut self) -> Result<()> {
        Ok(())
    }
    pub(crate) fn update_badge(&mut self) -> Result<()> {
        Ok(())
    }
    pub(crate) fn save_later(&mut self, _due: Option<Ms>) -> Result<()> {
        Ok(())
    }
    pub(crate) fn open_saved(&mut self, _id: &str) -> Result<()> {
        Ok(())
    }
    pub(crate) fn attention_tick(&mut self) -> Result<()> {
        Ok(())
    }
}
```

## Steps

1. Create `crates/core/tests/director_attention.rs` with exactly this content:

```rust
mod common;
use common::rig;
use ingle_core::contracts::engine::Signal;
use ingle_core::contracts::ipc::{Action, Status, Strip};
use ingle_core::contracts::model::Scope;

#[test]
fn counts_reach_the_row_the_workspace_and_the_taskbar() {
    let mut r = rig();
    let a = r.add("A", "a.com");
    let b = r.add_in("new:Home", "Mail", "mail.google.com", Some("gmail"));
    r.engine.take();
    r.title(&a, "(4) Chat");
    r.title(&b, "Inbox (12) - me - Gmail");
    assert_eq!(r.engine.take(), ["badge 4", "badge 16"]);
    let s = r.snap();
    assert_eq!((s.workspaces[0].count, s.workspaces[1].count), (4, 12));
    r.title(&a, "• Chat");
    let s = r.snap();
    assert_eq!((r.status(&a), s.workspaces[0].count, s.workspaces[0].dot), (Status::Dot, 0, true));
    assert_eq!(r.engine.take(), ["badge 12"]);
}

#[test]
fn the_apps_own_badge_beats_the_title() {
    let mut r = rig();
    let a = r.add("A", "a.com");
    r.title(&a, "(4) Chat");
    r.d.signal(Signal::Report { app: a.clone(), json: r#"{"badge":7,"notes":[]}"#.into() });
    assert_eq!(r.status(&a), Status::Count(7));
    r.d.signal(Signal::Report { app: a.clone(), json: r#"{"badge":null,"notes":[]}"#.into() });
    assert_eq!(r.status(&a), Status::Count(7));
    r.d.signal(Signal::Report { app: a.clone(), json: r#"{"badge":0}"#.into() });
    assert_eq!(r.status(&a), Status::Live);
}

#[test]
fn notifications_respect_quiet_and_the_switch() {
    let mut r = rig();
    let a = r.add("Chat", "a.com");
    let note = Signal::Report { app: a.clone(), json: r#"{"notes":[{"title":"Mira","body":"Hi"}]}"#.into() };
    r.engine.take();
    r.d.signal(note.clone());
    assert_eq!(r.engine.take(), ["notify Chat: Mira / Hi"]);
    r.d.act(Action::StartQuiet { scope: Scope::All, until: Some(5000) });
    assert_eq!(r.status(&a), Status::Quiet);
    r.d.signal(note.clone());
    assert!(r.engine.take().is_empty());
    r.title(&a, "(2) Chat");
    assert_eq!(r.status(&a), Status::Count(2));
    r.title(&a, "Chat");
    r.engine.take();
    r.tick(5000);
    assert_eq!((r.status(&a), r.snap().quiet.len()), (Status::Live, 0));
    r.d.signal(note);
    assert_eq!(r.engine.take(), ["notify Chat: Mira / Hi"]);
}

#[test]
fn quiet_names_are_ready_to_show() {
    let mut r = rig();
    let a = r.add("Chat", "a.com");
    let w = r.snap().workspaces[0].id.clone();
    r.d.act(Action::StartQuiet { scope: Scope::App(a), until: None });
    r.d.act(Action::StartQuiet { scope: Scope::Workspace(w.clone()), until: None });
    let names: Vec<_> = r.snap().quiet.iter().map(|q| q.name.clone()).collect();
    assert_eq!(names, ["Chat", "Everything in Work"]);
    assert_eq!(r.d.act(Action::EndQuiet { scope: Scope::Workspace(w) }).quiet.len(), 1);
}

#[test]
fn saved_pages_come_back_once() {
    let mut r = rig();
    let a = r.add("Notion", "notion.so");
    r.loaded(&a, "https://www.notion.so/returns");
    r.title(&a, "Returns policy");
    r.d.act(Action::SaveLater { due: None });
    r.env.time.set(1500);
    let s = r.d.act(Action::SaveLater { due: Some(9000) });
    assert_eq!((s.later[0].due, s.later[1].due), (Some(9000), None));
    assert_eq!((s.later[0].title.as_str(), s.later[0].app_name.as_str()), ("Returns policy", "Notion"));
    r.engine.take();
    r.tick(7499);
    assert!(r.engine.take().is_empty());
    r.tick(1);
    r.tick(500);
    assert_eq!(r.engine.take(), ["notify Returns policy / Saved from Notion. It is back."]);
    let s = r.snap();
    assert!(s.later[0].is_back && !s.later[1].is_back);
    let s = r.d.act(Action::OpenSaved { id: s.later[0].id.clone() });
    assert_eq!((s.later.len(), s.active), (1, Some(a.clone())));
    assert_eq!(r.engine.take(), [format!("go {a} https://www.notion.so/returns")]);
    assert!(r.d.act(Action::RemoveSaved { id: s.later[0].id.clone() }).later.is_empty());
}

#[test]
fn a_saved_page_wakes_its_app_on_that_page() {
    let mut r = rig();
    let a = r.add("Notion", "notion.so");
    r.loaded(&a, "https://www.notion.so/returns");
    let id = r.d.act(Action::SaveLater { due: None }).later[0].id.clone();
    r.loaded(&a, "https://www.notion.so/other");
    r.d.act(Action::Sleep { id: a.clone() });
    r.loaded(&a, "about:blank");
    r.engine.take();
    r.d.act(Action::OpenSaved { id });
    assert_eq!(r.engine.take()[0], format!("open {a} https://www.notion.so/returns"));
}

#[test]
fn offline_shows_a_strip() {
    let mut r = rig();
    r.add("A", "a.com");
    assert_eq!(r.d.act(Action::Online { online: false }).strip, Some(Strip::Offline));
    assert_eq!(r.d.act(Action::Online { online: true }).strip, None);
}

#[test]
fn nothing_new_gives_no_snapshot() {
    let mut r = rig();
    r.add("A", "a.com");
    r.snap();
    assert!(r.d.signal(Signal::Tick).is_none());
}
```

2. Then do these steps in `crates/core/src/director/attention.rs`:

   1. Replace the content of `crates/core/src/director/attention.rs`. Use the header and the signatures from "Current state" above. Remove every underscore in front of a parameter name. Add the imports you need from `crate::badge::{read_title, Mark}`, `crate::catalog`, `crate::quiet` and `crate::report`.
   2. `title(id, title)`: find the service of the app in `catalog::find`. Its `badge` value is the place, or `"start"` without a service. Place `"none"` gives `Mark::Nothing`. Otherwise use `read_title(&title, place == "anywhere")`. Store the title and the mark in `self.live(id).title` and `self.live(id).title_mark`.
   3. `report(id, json)`: `report::parse(json)`. If `badge` is `Some`, store it in `self.live(id).own_mark`. A `None` must not erase an older value. Then, if the app has `notifications` on and is not quiet now, call `self.engine.notify(&format!("{}: {}", app.name, note.title), &note.body)?` for each note.
   4. Add `pub(crate) fn mark_of(&self, app: &App) -> Mark`: `Mark::Nothing` if `app.show_count` is false or there is no live entry. Otherwise `own_mark`, else `title_mark`, else `Mark::Nothing`.
   5. `status_of(app)`: return the first that fits: `Stopped` (live entry has `stopped`), `SignIn` (live entry has `signed_out_at` or `refused`), `Asleep`, `Count(n)`, `Dot`, `Quiet` (a quiet rule covers it now), `Live`.
   6. `strip()`: `Some(Strip::Offline)` when `self.online` is false. Otherwise, for the active app: `Some(Strip::SignedOut(at))` when `signed_out_at` is `Some(at)` and `strip_hidden` is false. Otherwise `None`.
   7. `dismiss_strip()`: set `strip_hidden` of the active app to true.
   8. `update_badge()`: add up the numbers of all apps whose `status_of` is `Count(n)`. Only if the sum differs from `self.badge`: store it and call `self.engine.set_badge(sum)`.
   9. `save_later(due)`: for the active app push a `Saved` to `lib.later`: new id, the live `url` or else the app's `url`, the trimmed live `title` or else the app's name, `saved_at` now, the given `due`, `announced: false`.
   10. `open_saved(id)`: unknown id is `CoreError::NotFound`. Take the item out of `lib.later`. Then `self.select_app(&item.app)?` and `self.go(&item.url)`.
   11. `attention_tick()`: `quiet::drop_expired`. Then every item in `lib.later` that is not announced and whose `due` is not later than now becomes `announced = true`, and the user gets `self.engine.notify(&title, &format!("Saved from {name}. It is back."))?`, where `name` is the name of its app. Collect the titles first and notify after the loop, because the loop borrows `self.lib`.

## Acceptance criteria

- THE SYSTEM SHALL hold this rule: counts reach the row the workspace and the taskbar. (test: "counts_reach_the_row_the_workspace_and_the_taskbar")
- THE SYSTEM SHALL hold this rule: the apps own badge beats the title. (test: "the_apps_own_badge_beats_the_title")
- THE SYSTEM SHALL hold this rule: notifications respect quiet and the switch. (test: "notifications_respect_quiet_and_the_switch")
- THE SYSTEM SHALL hold this rule: quiet names are ready to show. (test: "quiet_names_are_ready_to_show")
- THE SYSTEM SHALL hold this rule: saved pages come back once. (test: "saved_pages_come_back_once")
- THE SYSTEM SHALL hold this rule: a saved page wakes its app on that page. (test: "a_saved_page_wakes_its_app_on_that_page")
- THE SYSTEM SHALL hold this rule: offline shows a strip. (test: "offline_shows_a_strip")
- THE SYSTEM SHALL hold this rule: nothing new gives no snapshot. (test: "nothing_new_gives_no_snapshot")

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T020`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T020`

The last line must be `GATE PASS T020`. If it is `GATE FAIL T020 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T020 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not change `mod.rs`, `snapshot.rs` or another part of the director.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T020`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T020: Implement counts, notifications and saved pages
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```

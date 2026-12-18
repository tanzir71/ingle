# T019: Add the life of a page

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T019 (build), phase 3 |
| Depends on | T018 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R3, R8, R9, R10, R14 |

**Create:** `crates/core/tests/director_pages.rs`

**Modify:** `crates/core/src/director/life.rs`

**Read only:** `crates/core/src/director/mod.rs`, `crates/core/tests/common/mod.rs`

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T019`):

1. `cargo test --locked -p ingle-core --test director_pages -- --skip signed_out_is_noticed_only_after_a_sign_in --skip google_refusal_has_its_own_page_and_a_way_out --skip a_crash_loop_stops_and_can_be_started_again --skip sleep_lets_the_page_save_then_closes_it` -> exit 0, output contains `test result: ok. 9 passed`
<!-- END GENERATED SCOPE -->

## Goal

Pages sleep and wake, notice sign-outs, survive crashes and open one after the other at the start.

## Context

Follows T018. `sleep` sends the page to a blank address first, because some sites save the sign-in only while they close.

## Contracts (do not modify)

None beyond the code in the steps.

## Current state

`crates/core/src/director/life.rs` holds empty methods from T016.

## Steps

1. Create `crates/core/tests/director_pages.rs` with exactly this content:

```rust
mod common;
use common::rig;
use ingle_core::contracts::engine::Signal;
use ingle_core::contracts::ipc::{Action, Panel, Status, Strip, View};

const FULL: &str = "208,40 1072x728";

#[test]
fn opens_shows_and_switches_with_one_visible_page() {
    let mut r = rig();
    let a = r.add("A", "a.com");
    assert_eq!(r.engine.take(), [format!("open {a} https://a.com/"), format!("show {a} {FULL}")]);
    let b = r.add("B", "b.com");
    assert_eq!(r.engine.take(), [format!("hide {a}"), format!("open {b} https://b.com/"), format!("show {b} {FULL}")]);
    r.d.act(Action::SelectApp { id: a.clone() });
    assert_eq!(r.engine.take(), [format!("hide {b}"), format!("show {a} {FULL}")]);
}

#[test]
fn panels_and_the_command_list_move_the_page() {
    let mut r = rig();
    let a = r.add("A", "a.com");
    r.engine.take();
    r.d.act(Action::Panel { panel: Some(Panel::Later) });
    r.d.act(Action::Panel { panel: None });
    r.d.act(Action::Command { height: 172.0 });
    r.d.act(Action::Command { height: 0.0 });
    r.d.signal(Signal::Resized { w: 1000.0, h: 768.0 });
    assert_eq!(
        r.engine.take(),
        [
            format!("place {a} 208,40 776x728"),
            format!("place {a} {FULL}"),
            format!("place {a} 208,212 1072x728"),
            format!("place {a} {FULL}"),
            format!("place {a} 208,40 792x728"),
        ]
    );
}

#[test]
fn shell_pages_hide_the_web_page() {
    let mut r = rig();
    let a = r.add("A", "a.com");
    r.engine.take();
    assert_eq!(r.d.act(Action::Show { view: View::Settings }).view, View::Settings);
    assert_eq!(r.engine.take(), [format!("hide {a}"), "focus shell".into()]);
    assert_eq!(r.d.act(Action::Show { view: View::Page }).view, View::Page);
    assert_eq!(r.engine.take(), [format!("show {a} {FULL}")]);
}

#[test]
fn start_opens_the_active_app_first_and_one_more_per_tick() {
    let mut r = rig();
    let (a, b, c) = (r.add("A", "a.com"), r.add("B", "b.com"), r.add("C", "c.com"));
    let mut again = rig();
    *again.store.library.borrow_mut() = r.store.library.borrow().clone();
    again.d = ingle_core::director::Director::new(
        again.engine.clone(),
        again.store.clone(),
        again.env.clone(),
        (1280.0, 768.0),
    )
    .unwrap();
    again.d.start();
    assert_eq!(again.engine.take(), [format!("open {c} https://c.com/"), format!("show {c} {FULL}")]);
    again.tick(500);
    assert_eq!(again.engine.take(), [format!("open {a} https://a.com/")]);
    again.tick(500);
    assert_eq!(again.engine.take(), [format!("open {b} https://b.com/")]);
}

#[test]
fn sleep_lets_the_page_save_then_closes_it() {
    let mut r = rig();
    let a = r.add("A", "a.com");
    r.loaded(&a, "https://a.com/inbox/7");
    r.engine.take();
    assert_eq!(r.d.act(Action::Sleep { id: a.clone() }).view, View::Asleep);
    assert_eq!(r.engine.take(), [format!("hide {a}"), format!("go {a} about:blank"), "focus shell".into()]);
    assert_eq!(r.status(&a), Status::Asleep);
    r.loaded(&a, "about:blank");
    assert_eq!(r.engine.take(), [format!("close {a}")]);
    assert_eq!(r.d.act(Action::Wake { id: a.clone() }).view, View::Page);
    assert_eq!(r.engine.take(), [format!("open {a} https://a.com/inbox/7"), format!("show {a} {FULL}")]);
}

#[test]
fn a_page_that_never_answers_is_closed_after_three_seconds() {
    let mut r = rig();
    let a = r.add("A", "a.com");
    r.d.act(Action::Sleep { id: a.clone() });
    r.engine.take();
    r.tick(2999);
    assert!(r.engine.take().is_empty());
    r.tick(1);
    assert_eq!(r.engine.take(), [format!("close {a}")]);
}

#[test]
fn waking_at_once_replaces_the_page_that_is_saving() {
    let mut r = rig();
    let a = r.add("A", "a.com");
    r.d.act(Action::Sleep { id: a.clone() });
    r.engine.take();
    r.d.act(Action::SelectApp { id: a.clone() });
    assert_eq!(r.engine.take(), [format!("close {a}"), format!("open {a} https://a.com/"), format!("show {a} {FULL}")]);
}

#[test]
fn signed_out_is_noticed_only_after_a_sign_in() {
    let mut r = rig();
    let a = r.add("Ops", "ops.example.com");
    r.loaded(&a, "https://ops.example.com/login");
    assert_eq!(r.status(&a), Status::Live);
    r.loaded(&a, "https://ops.example.com/board");
    r.title(&a, "(5) Board");
    assert_eq!(r.status(&a), Status::Count(5));
    r.env.time.set(2000);
    r.loaded(&a, "https://ops.example.com/login");
    assert_eq!(r.status(&a), Status::SignIn);
    assert_eq!(r.snap().strip, Some(Strip::SignedOut(2000)));
    assert_eq!(r.d.act(Action::DismissStrip).strip, None);
    assert_eq!(r.status(&a), Status::SignIn);
    r.loaded(&a, "https://ops.example.com/board");
    assert_eq!(r.status(&a), Status::Live);
}

#[test]
fn google_refusal_has_its_own_page_and_a_way_out() {
    let mut r = rig();
    let w = "new:Work";
    let a = r.add_in(w, "Gmail", "mail.google.com", Some("gmail"));
    r.loaded(&a, "https://accounts.google.com/v3/signin/rejected?rrk=46");
    assert_eq!(r.snap().view, View::GoogleRefused);
    assert_eq!(r.status(&a), Status::SignIn);
    r.engine.take();
    r.d.act(Action::OpenInBrowser);
    assert_eq!(r.engine.take(), ["browser https://mail.google.com/"]);
    assert_eq!(r.d.act(Action::Restart { id: a }).view, View::Page);
}

#[test]
fn a_crash_loop_stops_and_can_be_started_again() {
    let mut r = rig();
    let a = r.add("A", "a.com");
    r.engine.take();
    for _ in 0..3 {
        r.d.signal(Signal::Crashed { app: a.clone() });
    }
    assert_eq!(r.engine.take(), vec![format!("reload {a}"); 3]);
    r.d.signal(Signal::Crashed { app: a.clone() });
    assert_eq!((r.snap().view, r.status(&a)), (View::Stopped, Status::Stopped));
    r.engine.take();
    assert_eq!(r.d.act(Action::Restart { id: a.clone() }).view, View::Page);
    assert_eq!(r.engine.take(), [format!("open {a} https://a.com/"), format!("show {a} {FULL}")]);
}

#[test]
fn losing_the_engine_brings_every_page_back() {
    let mut r = rig();
    let (a, b) = (r.add("A", "a.com"), r.add("B", "b.com"));
    r.engine.take();
    r.d.signal(Signal::EngineLost);
    assert_eq!(
        r.engine.take(),
        [format!("close {a}"), format!("close {b}"), format!("open {b} https://b.com/"), format!("show {b} {FULL}")]
    );
    r.tick(500);
    assert_eq!(r.engine.take(), [format!("open {a} https://a.com/")]);
}

#[test]
fn sign_out_clears_every_app_that_shares_it() {
    let mut r = rig();
    let a = r.add("A", "a.com");
    let w = r.snap().workspaces[0].id.clone();
    let b =
        r.d.act(Action::AddApp {
            name: "B".into(),
            url: "b.com".into(),
            service: None,
            workspace: w,
            share_with: Some(a.clone()),
        })
        .active
        .unwrap();
    r.engine.take();
    r.d.act(Action::SignOut { id: b.clone() });
    assert_eq!(
        r.engine.take(),
        [
            format!("close {a}"),
            format!("close {b}"),
            format!("clear {a}"),
            format!("open {b} https://b.com/"),
            format!("show {b} {FULL}"),
        ]
    );
    let profile = r.engine.specs.borrow().last().unwrap().profile.clone();
    assert!(profile != a && profile != b);
    assert_eq!(r.view_of(&a).shares_with, vec![b]);
}

#[test]
fn typed_addresses_open_in_the_active_app() {
    let mut r = rig();
    let a = r.add("A", "a.com");
    r.engine.take();
    r.d.act(Action::Go { url: "a.com/settings".into() });
    r.d.act(Action::Back);
    assert_eq!(r.engine.take(), [format!("go {a} https://a.com/settings"), format!("back {a}")]);
    assert!(r.d.act(Action::Go { url: "??".into() }).error.is_some());
}
```

2. Replace the content of `crates/core/src/director/life.rs` with exactly this content:

```rust
//! The life of a page: sleep, wake, load, crash, time passing.
use super::{Director, Live};
use crate::catalog;
use crate::contracts::engine::{Engine, Env, Store};
use crate::contracts::model::Result;
use crate::crash::Verdict;
use crate::director::pages::{BLANK, SAVE_TIME};
use crate::signin::{page_kind, PageKind};
use url::Url;

const POLL_EVERY: u64 = 4;
const KEEP_COOKIES_EVERY: u64 = 600;

impl<E: Engine, S: Store, V: Env> Director<E, S, V> {
    /// Lets the page save, then closes it. The last address stays.
    pub(crate) fn sleep(&mut self, id: &str) -> Result<()> {
        self.app_mut(id)?.asleep = true;
        self.queue.retain(|q| q != id);
        if !self.live(id).open {
            return Ok(());
        }
        self.keep_cookies(id)?;
        self.engine.hide(id)?;
        self.engine.go(id, BLANK)?;
        if self.shown.as_ref().is_some_and(|(s, _)| s == id) {
            self.shown = None;
            self.engine.focus_shell()?;
        }
        self.live.insert(id.to_string(), Live::default());
        let deadline = self.env.now() + SAVE_TIME;
        self.retiring.insert(id.to_string(), deadline);
        Ok(())
    }

    pub(crate) fn wake(&mut self, id: &str) -> Result<()> {
        self.app_mut(id)?.asleep = false;
        Ok(())
    }

    pub(crate) fn restart(&mut self, id: &str) -> Result<()> {
        self.app(id)?;
        self.close_page(id)
    }

    pub(crate) fn keep_cookies(&mut self, id: &str) -> Result<()> {
        if !self.lib.settings.keep_short_cookies {
            return Ok(());
        }
        let profile = self.app(id)?.profile.clone();
        let cookies = self.engine.short_cookies(id)?;
        self.store.save_cookies(&profile, &cookies)
    }

    pub(crate) fn loaded(&mut self, id: &str, url: &str) -> Result<()> {
        if url == BLANK {
            if let Some(c) = &mut self.closing {
                c.waiting.retain(|w| w != id);
            } else if self.retiring.remove(id).is_some() {
                self.engine.close(id)?;
            }
            return Ok(());
        }
        let Ok(page) = Url::parse(url) else {
            return Ok(());
        };
        let now = self.env.now();
        let app = self.app(id)?.clone();
        let Ok(home) = Url::parse(&app.url) else {
            return Ok(());
        };
        let hints = app.service.as_deref().and_then(catalog::find).map_or(vec![], |s| s.sign_in.clone());
        let kind = page_kind(&page, &home, &hints);
        let live = self.live(id);
        live.url = Some(url.to_string());
        match kind {
            PageKind::App => {
                live.signed_out_at = None;
                live.strip_hidden = false;
                live.refused = false;
                let app = self.app_mut(id)?;
                app.was_signed_in = true;
                app.last_url = Some(url.to_string());
            }
            PageKind::SignIn => {
                live.title_mark = None;
                live.own_mark = None;
                if app.was_signed_in && live.signed_out_at.is_none() {
                    live.signed_out_at = Some(now);
                }
            }
            PageKind::GoogleRefused => live.refused = true,
            PageKind::Elsewhere => {}
        }
        Ok(())
    }

    pub(crate) fn crashed(&mut self, id: &str) -> Result<()> {
        if let Some(c) = &mut self.closing {
            c.waiting.retain(|w| w != id);
            return Ok(());
        }
        if self.app(id).is_err() || !self.live(id).open {
            return Ok(());
        }
        let now = self.env.now();
        match self.live(id).crashes.record(now) {
            Verdict::Reload => self.engine.reload(id),
            Verdict::Stop => {
                self.close_page(id)?;
                self.live(id).stopped = true;
                Ok(())
            }
        }
    }

    /// Every page is gone: forget them and open them again, the active one first.
    pub(crate) fn engine_lost(&mut self) -> Result<()> {
        self.shown = None;
        self.retiring.clear();
        let open: Vec<String> =
            self.lib.apps.iter().map(|a| a.id.clone()).filter(|id| self.live.get(id).is_some_and(|l| l.open)).collect();
        for id in &open {
            self.engine.close(id)?;
            self.live(id).open = false;
        }
        self.queue = open.into();
        Ok(())
    }

    pub(crate) fn retiring_tick(&mut self) -> Result<()> {
        let now = self.env.now();
        let late: Vec<String> = self.retiring.iter().filter(|(_, t)| **t <= now).map(|(id, _)| id.clone()).collect();
        for id in late {
            self.retiring.remove(&id);
            self.engine.close(&id)?;
        }
        Ok(())
    }

    /// Opens one queued page per tick, polls pages every 2 s, keeps cookies every 5 min.
    pub(crate) fn pages_tick(&mut self) -> Result<()> {
        if let Some(id) = self.queue.pop_front() {
            let awake = self.app(&id).is_ok_and(|a| !a.asleep);
            if awake && !self.live(&id).open {
                self.open_page(&id)?;
            }
        }
        let open: Vec<String> = self.live.iter().filter(|(_, l)| l.open).map(|(id, _)| id.clone()).collect();
        for id in open {
            if self.ticks.is_multiple_of(POLL_EVERY) {
                self.engine.poll(&id)?;
            }
            if self.ticks.is_multiple_of(KEEP_COOKIES_EVERY) {
                self.keep_cookies(&id)?;
            }
        }
        Ok(())
    }
}
```


## Acceptance criteria

- THE SYSTEM SHALL hold this rule: opens shows and switches with one visible page. (test: "opens_shows_and_switches_with_one_visible_page")
- THE SYSTEM SHALL hold this rule: panels and the command list move the page. (test: "panels_and_the_command_list_move_the_page")
- THE SYSTEM SHALL hold this rule: shell pages hide the web page. (test: "shell_pages_hide_the_web_page")
- THE SYSTEM SHALL hold this rule: start opens the active app first and one more per tick. (test: "start_opens_the_active_app_first_and_one_more_per_tick")
- THE SYSTEM SHALL hold this rule: sleep lets the page save then closes it. (test: "sleep_lets_the_page_save_then_closes_it")
- THE SYSTEM SHALL hold this rule: a page that never answers is closed after three seconds. (test: "a_page_that_never_answers_is_closed_after_three_seconds")
- THE SYSTEM SHALL hold this rule: waking at once replaces the page that is saving. (test: "waking_at_once_replaces_the_page_that_is_saving")
- THE SYSTEM SHALL hold this rule: signed out is noticed only after a sign in. (test: "signed_out_is_noticed_only_after_a_sign_in")
- THE SYSTEM SHALL hold this rule: google refusal has its own page and a way out. (test: "google_refusal_has_its_own_page_and_a_way_out")
- THE SYSTEM SHALL hold this rule: a crash loop stops and can be started again. (test: "a_crash_loop_stops_and_can_be_started_again")
- THE SYSTEM SHALL hold this rule: losing the engine brings every page back. (test: "losing_the_engine_brings_every_page_back")
- THE SYSTEM SHALL hold this rule: sign out clears every app that shares it. (test: "sign_out_clears_every_app_that_shares_it")
- THE SYSTEM SHALL hold this rule: typed addresses open in the active app. (test: "typed_addresses_open_in_the_active_app")

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T019`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T019`

The last line must be `GATE PASS T019`. If it is `GATE FAIL T019 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T019 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not change `mod.rs`, `snapshot.rs` or another part of the director.
- Do not change the given code. The order of the engine calls matters for sign-ins.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T019`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T019: Add the life of a page
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```

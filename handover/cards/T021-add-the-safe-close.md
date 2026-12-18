# T021: Add the safe close

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T021 (build), phase 3 |
| Depends on | T020 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R3, R4 |

**Create:** `crates/core/tests/director_closing.rs`

**Modify:** `crates/core/src/director/closing.rs`

**Read only:** `crates/core/src/director/mod.rs`, `crates/core/tests/common/mod.rs`

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T021`):

1. `cargo test --locked -p ingle-core --test director_closing` -> exit 0, output contains `test result: ok. 6 passed`
<!-- END GENERATED SCOPE -->

## Goal

Quitting gives every page up to three seconds to save, and nothing can block the exit.

## Context

Last part of the director. This is the heart of R3.

## Contracts (do not modify)

None beyond the code in the steps.

## Current state

`crates/core/src/director/closing.rs` holds empty methods from T016.

## Steps

1. Create `crates/core/tests/director_closing.rs` with exactly this content:

```rust
mod common;
use common::{rig, Rig};
use ingle_core::contracts::engine::Signal;
use ingle_core::contracts::ipc::{Action, View};
use ingle_core::contracts::model::{KeptCookie, Settings};

fn two(r: &mut Rig) -> (String, String) {
    let ids = (r.add("A", "a.com"), r.add("B", "b.com"));
    r.engine.take();
    ids
}

fn cookie() -> KeptCookie {
    KeptCookie {
        name: "sid".into(),
        value: "v".into(),
        domain: "a.com".into(),
        path: "/".into(),
        secure: true,
        http_only: true,
        same_site: String::new(),
    }
}

#[test]
fn every_page_gets_time_to_save() {
    let mut r = rig();
    let (a, b) = two(&mut r);
    let s = r.d.act(Action::Quit);
    assert_eq!((s.view, s.closing), (View::Closing, Some((0, 2))));
    assert_eq!(
        r.engine.take(),
        [format!("go {a} about:blank"), format!("go {b} about:blank"), format!("hide {b}"), "focus shell".into()]
    );
    r.loaded(&a, "about:blank");
    assert_eq!(r.snap().closing, Some((1, 2)));
    r.d.signal(Signal::Crashed { app: b.clone() });
    assert!(r.engine.take().is_empty());
    r.tick(500);
    assert_eq!(r.engine.take(), [format!("close {a}"), format!("close {b}"), "exit".into()]);
    r.tick(500);
    assert!(r.engine.take().is_empty());
}

#[test]
fn a_stuck_page_cannot_block_the_exit() {
    let mut r = rig();
    two(&mut r);
    r.d.act(Action::Quit);
    r.tick(2999);
    assert!(!r.engine.take().contains(&"exit".to_string()));
    r.tick(1);
    assert!(r.engine.take().contains(&"exit".to_string()));
}

#[test]
fn quit_now_skips_the_wait() {
    let mut r = rig();
    two(&mut r);
    r.d.act(Action::Quit);
    r.d.act(Action::QuitNow);
    assert_eq!(r.engine.take().last().unwrap(), "exit");
}

#[test]
fn short_cookies_are_kept_and_given_back() {
    let mut r = rig();
    let a = r.add("A", "a.com");
    r.engine.cookies.borrow_mut().insert(a.clone(), vec![cookie()]);
    r.d.act(Action::Quit);
    assert_eq!(r.store.cookies.borrow().get(&a), Some(&vec![cookie()]));
    let mut r = rig();
    let a = r.add("A", "a.com");
    r.engine.cookies.borrow_mut().insert(a.clone(), vec![cookie()]);
    r.d.act(Action::Sleep { id: a.clone() });
    r.d.act(Action::Wake { id: a });
    assert_eq!(r.engine.specs.borrow().last().unwrap().cookies, vec![cookie()]);
}

#[test]
fn both_safety_features_can_be_switched_off() {
    let mut r = rig();
    let a = r.add("A", "a.com");
    r.engine.cookies.borrow_mut().insert(a.clone(), vec![cookie()]);
    let settings = Settings { safe_close: false, keep_short_cookies: false, ..Settings::default() };
    r.d.act(Action::SetSettings { settings });
    r.engine.take();
    r.d.act(Action::Quit);
    assert_eq!(r.engine.take(), [format!("close {a}"), "exit".into()]);
    assert!(r.store.cookies.borrow().is_empty());
}

#[test]
fn the_window_button_hides_or_quits() {
    let mut r = rig();
    r.d.signal(Signal::WindowClose);
    assert_eq!(r.engine.take(), ["hide window"]);
    r.d.act(Action::SetSettings { settings: Settings { close_to_tray: false, ..Settings::default() } });
    r.d.signal(Signal::WindowClose);
    assert_eq!(r.engine.take(), ["exit"]);
}
```

2. Replace the content of `crates/core/src/director/closing.rs` with exactly this content:

```rust
//! Safe close: every page gets a moment to save before the process ends.
use super::{Closing, Director};
use crate::contracts::engine::{Engine, Env, Store};
use crate::contracts::model::Result;
use crate::director::pages::{BLANK, SAVE_TIME};

impl<E: Engine, S: Store, V: Env> Director<E, S, V> {
    pub(crate) fn quit(&mut self) -> Result<()> {
        if self.closing.is_some() {
            return Ok(());
        }
        let open: Vec<String> =
            self.lib.apps.iter().map(|a| a.id.clone()).filter(|id| self.live.get(id).is_some_and(|l| l.open)).collect();
        for id in &open {
            // A failure here must never block the exit.
            let _ = self.keep_cookies(id);
        }
        if !self.lib.settings.safe_close || open.is_empty() {
            return self.finish();
        }
        for id in &open {
            let _ = self.engine.go(id, BLANK);
        }
        self.closing = Some(Closing { total: open.len(), waiting: open, deadline: self.env.now() + SAVE_TIME });
        Ok(())
    }

    pub(crate) fn closing_tick(&mut self) -> Result<()> {
        let over = self.closing.as_ref().is_some_and(|c| c.waiting.is_empty() || c.deadline <= self.env.now());
        if over {
            self.finish()
        } else {
            Ok(())
        }
    }

    /// Closes what is left and ends the process. Runs once.
    pub(crate) fn finish(&mut self) -> Result<()> {
        if self.done {
            return Ok(());
        }
        self.done = true;
        let open: Vec<String> =
            self.lib.apps.iter().map(|a| a.id.clone()).filter(|id| self.live.get(id).is_some_and(|l| l.open)).collect();
        for id in open {
            let _ = self.engine.close(&id);
        }
        let _ = self.store.save(&self.lib);
        self.engine.exit()
    }
}
```


## Acceptance criteria

- THE SYSTEM SHALL hold this rule: every page gets time to save. (test: "every_page_gets_time_to_save")
- THE SYSTEM SHALL hold this rule: a stuck page cannot block the exit. (test: "a_stuck_page_cannot_block_the_exit")
- THE SYSTEM SHALL hold this rule: quit now skips the wait. (test: "quit_now_skips_the_wait")
- THE SYSTEM SHALL hold this rule: short cookies are kept and given back. (test: "short_cookies_are_kept_and_given_back")
- THE SYSTEM SHALL hold this rule: both safety features can be switched off. (test: "both_safety_features_can_be_switched_off")
- THE SYSTEM SHALL hold this rule: the window button hides or quits. (test: "the_window_button_hides_or_quits")

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T021`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T021`

The last line must be `GATE PASS T021`. If it is `GATE FAIL T021 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T021 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not change `mod.rs`, `snapshot.rs` or another part of the director.
- Do not change the given code. The order of the engine calls matters for sign-ins.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T021`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T021: Add the safe close
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```

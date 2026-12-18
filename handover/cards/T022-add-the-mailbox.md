# T022: Add the mailbox

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T022 (build), phase 3 |
| Depends on | T021 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R16 |

**Create:** `crates/core/tests/mailbox.rs`

**Modify:** `crates/core/src/mailbox.rs`

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T022`):

1. `cargo test --locked -p ingle-core --test mailbox` -> exit 0, output contains `test result: ok. 3 passed`
<!-- END GENERATED SCOPE -->

## Goal

One thread owns the director. Everyone else posts letters, so the UI thread never waits.

## Context

The host uses it in S001. Without it WebView2 can deadlock.

## Contracts (do not modify)

None beyond the code in the steps.

## Current state

`crates/core/src/mailbox.rs` holds only its first doc comment line.

## Steps

1. Create `crates/core/tests/mailbox.rs` with exactly this content:

```rust
use ingle_core::contracts::engine::Signal;
use ingle_core::contracts::fakes::{FakeEngine, FakeEnv, FakeStore};
use ingle_core::contracts::ipc::{Action, Status};
use ingle_core::director::Director;
use ingle_core::mailbox::{serve, Mailbox};
use std::thread;

fn running() -> Mailbox {
    let (mailbox, letters) = Mailbox::new();
    thread::spawn(move || {
        let director = Director::new(FakeEngine::default(), FakeStore::default(), FakeEnv::default(), (1280.0, 768.0));
        serve(director.unwrap(), letters, |_| {});
    });
    mailbox
}

fn add(name: &str) -> Action {
    Action::AddApp {
        name: name.into(),
        url: "a.com".into(),
        service: None,
        workspace: "new:Work".into(),
        share_with: None,
    }
}

#[test]
fn ask_returns_the_new_snapshot() {
    let mailbox = running();
    let s = mailbox.ask(add("A")).unwrap();
    assert_eq!(s.workspaces[0].apps[0].name, "A");
}

#[test]
fn signals_and_tells_arrive_in_order() {
    let mailbox = running();
    let id = mailbox.ask(add("A")).unwrap().active.unwrap();
    mailbox.signal(Signal::Title { app: id.clone(), title: "(2) A".into() });
    mailbox.tell(Action::Sleep { id });
    let s = mailbox.ask(Action::Hello).unwrap();
    assert_eq!(s.title, "");
    assert_eq!(s.workspaces[0].apps[0].status, Status::Asleep);
}

#[test]
fn many_threads_can_ask_at_once() {
    let mailbox = running();
    let threads: Vec<_> = (0..8)
        .map(|i| {
            let m = mailbox.clone();
            thread::spawn(move || m.ask(add(&format!("app {i}"))).unwrap())
        })
        .collect();
    for t in threads {
        t.join().unwrap();
    }
    assert_eq!(mailbox.ask(Action::Hello).unwrap().workspaces.len(), 8);
}
```

2. Replace the content of `crates/core/src/mailbox.rs` with exactly this content:

```rust
//! The host thread owns the director. Everyone else sends it letters.
//! This is what keeps the UI thread and the engine from waiting for each other.
use crate::contracts::engine::{Engine, Env, Signal, Store};
use crate::contracts::ipc::{Action, Snapshot};
use crate::director::Director;
use std::sync::mpsc::{channel, sync_channel, Receiver, Sender, SyncSender};
use std::thread;
use std::time::Duration;

pub enum Letter {
    Act(Action, SyncSender<Snapshot>),
    Signal(Signal),
}

#[derive(Clone)]
pub struct Mailbox(Sender<Letter>);

impl Mailbox {
    pub fn new() -> (Mailbox, Receiver<Letter>) {
        let (tx, rx) = channel();
        (Mailbox(tx), rx)
    }

    /// Never waits. Safe on the UI thread.
    pub fn signal(&self, signal: Signal) {
        let _ = self.0.send(Letter::Signal(signal));
    }

    /// Never waits and drops the answer. Safe on the UI thread.
    pub fn tell(&self, action: Action) {
        let (tx, _rx) = sync_channel(1);
        let _ = self.0.send(Letter::Act(action, tx));
    }

    /// Waits for the answer. Never call this on the UI thread.
    pub fn ask(&self, action: Action) -> Result<Snapshot, String> {
        let (tx, rx) = sync_channel(1);
        self.0.send(Letter::Act(action, tx)).map_err(|_| "Ingle is closing".to_string())?;
        rx.recv().map_err(|_| "Ingle is closing".to_string())
    }
}

/// Sends `Signal::Tick` every 500 ms until the host thread is gone.
pub fn start_ticking(mailbox: Mailbox) {
    thread::spawn(move || loop {
        thread::sleep(Duration::from_millis(500));
        if mailbox.0.send(Letter::Signal(Signal::Tick)).is_err() {
            return;
        }
    });
}

/// Runs the director until every mailbox is dropped. `publish` gets each new snapshot.
pub fn serve<E: Engine, S: Store, V: Env>(
    mut director: Director<E, S, V>,
    letters: Receiver<Letter>,
    mut publish: impl FnMut(&Snapshot),
) {
    publish(&director.start());
    for letter in letters {
        match letter {
            Letter::Act(action, answer) => {
                let snapshot = director.act(action);
                publish(&snapshot);
                let _ = answer.send(snapshot);
            }
            Letter::Signal(signal) => {
                if let Some(snapshot) = director.signal(signal) {
                    publish(&snapshot);
                }
            }
        }
    }
}
```


## Acceptance criteria

- THE SYSTEM SHALL hold this rule: ask returns the new snapshot. (test: "ask_returns_the_new_snapshot")
- THE SYSTEM SHALL hold this rule: signals and tells arrive in order. (test: "signals_and_tells_arrive_in_order")
- THE SYSTEM SHALL hold this rule: many threads can ask at once. (test: "many_threads_can_ask_at_once")

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T022`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T022`

The last line must be `GATE PASS T022`. If it is `GATE FAIL T022 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T022 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not change the given code. It protects the data of the user.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T022`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T022: Add the mailbox
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```

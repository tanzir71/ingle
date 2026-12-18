# T030: Add the self-test

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T030 (build), phase 4 |
| Depends on | T029 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R2, R3 |

**Create:** none

**Modify:** `src-tauri/src/smoke.rs`

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T030`):

1. `cargo check --locked -p ingle` -> exit 0, output contains `Finished`
<!-- END GENERATED SCOPE -->

## Goal

`ingle --smoke` adds two test apps and checks their sign-ins.

## Context

`scripts/smoke.mjs` already exists. It starts the app four times in S001.

## Contracts (do not modify)

None beyond the code in the steps.

## Current state

`src-tauri/src/smoke.rs` holds only its first doc comment line.

## Steps

1. Replace the content of `src-tauri/src/smoke.rs` with exactly this content:

```rust
//! `ingle --smoke <dir> <port> <step>`: proves on this computer that sign-ins survive.
//! scripts/smoke.mjs runs the steps and serves the test page.
use ingle_core::contracts::ipc::{Action, Snapshot, Status};
use ingle_core::mailbox::Mailbox;
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

pub struct Plan {
    pub dir: PathBuf,
    port: u16,
    step: String,
}

impl Plan {
    pub fn from_args() -> Option<Plan> {
        let args: Vec<String> = std::env::args().collect();
        if args.get(1).map(String::as_str) != Some("--smoke") {
            return None;
        }
        Some(Plan { dir: args.get(2)?.into(), port: args.get(3)?.parse().ok()?, step: args.get(4)?.clone() })
    }

    pub fn start(self, mailbox: Mailbox) {
        thread::spawn(move || {
            let result = self.run(&mailbox);
            match &result {
                Ok(()) => println!("SMOKE PASS {}", self.step),
                Err(e) => println!("SMOKE FAIL {}: {e}", self.step),
            }
            if self.step == "hold" && result.is_ok() {
                // The script kills this process now. No safe close.
                thread::sleep(Duration::from_secs(60));
            }
            let _ = mailbox.ask(Action::Quit);
            thread::sleep(Duration::from_secs(15));
            println!("SMOKE FAIL {}: the safe close did not finish", self.step);
            std::process::exit(1);
        });
    }

    fn run(&self, mailbox: &Mailbox) -> Result<(), String> {
        if self.step == "first" {
            for who in ["a", "b"] {
                let workspace =
                    if who == "a" { "new:Work".into() } else { first_workspace(&mailbox.ask(Action::Hello)?) };
                mailbox.ask(Action::AddApp {
                    name: who.into(),
                    url: format!("http://127.0.0.1:{}/app?who={who}", self.port),
                    service: None,
                    workspace,
                    share_with: None,
                })?;
            }
        }
        let expected = |who: &str| match self.step.as_str() {
            "first" => format!("(3) {who} seen=null saved=null cookie="),
            _ => format!("(3) {who} seen={who} saved={who} cookie=sid={who}"),
        };
        let end = Instant::now() + Duration::from_secs(40);
        let ids: Vec<(String, String)> =
            mailbox.ask(Action::Hello)?.workspaces[0].apps.iter().map(|a| (a.id.clone(), a.name.clone())).collect();
        if ids.len() != 2 {
            return Err(format!("expected 2 apps, found {}", ids.len()));
        }
        for (id, who) in ids {
            mailbox.ask(Action::SelectApp { id: id.clone() })?;
            loop {
                let s = mailbox.ask(Action::Hello)?;
                let counted = s.workspaces[0].apps.iter().any(|a| a.id == id && a.status == Status::Count(3));
                if counted && s.title == expected(&who) {
                    break;
                }
                if Instant::now() > end {
                    return Err(format!("app {who}: wanted \"{}\", the title is \"{}\"", expected(&who), s.title));
                }
                thread::sleep(Duration::from_millis(200));
            }
        }
        Ok(())
    }
}

fn first_workspace(s: &Snapshot) -> String {
    s.workspaces[0].id.clone()
}
```

Warnings about unused code are expected until S001.

## Acceptance criteria

- WHEN the gate runs THE SYSTEM SHALL compile the host on this computer. (verify-1)
- WHEN S001 has run THE SYSTEM SHALL prove this code in the real app. (verify of S001: SMOKE OK)

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T030`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T030`

The last line must be `GATE PASS T030`. If it is `GATE FAIL T030 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T030 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not change the given code. Every call was checked against Tauri 2.13.1.
- Do not run `cargo test -p ingle`.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T030`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T030: Add the self-test
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```

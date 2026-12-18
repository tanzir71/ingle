# T009: Implement the crash budget

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T009 (build), phase 2 |
| Depends on | T008 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R9 |

**Create:** `crates/core/tests/crash.rs`

**Modify:** `crates/core/src/crash.rs`

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T009`):

1. `cargo test --locked -p ingle-core --test crash` -> exit 0, output contains `test result: ok. 3 passed`
<!-- END GENERATED SCOPE -->

## Goal

A page that crashes is loaded again three times in five minutes, then it is stopped.

## Context

The director asks `record` after every crash.

## Contracts (do not modify)

From `crates/core/src/contracts/model.rs`: `pub type Ms = i64;`

## Current state

`crates/core/src/crash.rs` holds only its first doc comment line.

## Steps

First create the test, then write the code.

1. Create `crates/core/tests/crash.rs` with exactly this content:

```rust
use ingle_core::crash::{CrashLog, Verdict, WINDOW_MS};

#[test]
fn reloads_three_times_then_stops() {
    let mut log = CrashLog::default();
    assert_eq!(log.record(0), Verdict::Reload);
    assert_eq!(log.record(10), Verdict::Reload);
    assert_eq!(log.record(20), Verdict::Reload);
    assert_eq!(log.record(30), Verdict::Stop);
}

#[test]
fn old_crashes_are_forgotten() {
    let mut log = CrashLog::default();
    for t in [0, 10, 20] {
        log.record(t);
    }
    assert_eq!(log.record(WINDOW_MS + 15), Verdict::Reload);
}

#[test]
fn clear_starts_over() {
    let mut log = CrashLog::default();
    for t in [0, 1, 2, 3] {
        log.record(t);
    }
    log.clear();
    assert_eq!(log.record(4), Verdict::Reload);
}
```

2. Then do these steps in `crates/core/src/crash.rs`:

   1. Replace the content of `crates/core/src/crash.rs`. Keep the first line `//! Decides whether a crashed page is loaded again.` Import `crate::contracts::model::Ms`.
   2. Add these items exactly:

   ```rust
   pub const WINDOW_MS: Ms = 5 * 60 * 1000;
   pub const MAX_RELOADS: usize = 3;

   #[derive(Debug, Clone, Copy, PartialEq, Eq)]
   pub enum Verdict {
       Reload,
       Stop,
   }

   #[derive(Debug, Clone, Default)]
   pub struct CrashLog {
       times: Vec<Ms>,
   }
   ```

   3. In `impl CrashLog` write `pub fn record(&mut self, now: Ms) -> Verdict`: forget every time `t` for which `now - t >= WINDOW_MS`. Add `now`. If more than `MAX_RELOADS` times are stored, return `Verdict::Stop`, else `Verdict::Reload`.
   4. In the same `impl` write `pub fn clear(&mut self)`: empty the list.

## Acceptance criteria

- THE SYSTEM SHALL hold this rule: reloads three times then stops. (test: "reloads_three_times_then_stops")
- THE SYSTEM SHALL hold this rule: old crashes are forgotten. (test: "old_crashes_are_forgotten")
- THE SYSTEM SHALL hold this rule: clear starts over. (test: "clear_starts_over")

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T009`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T009`

The last line must be `GATE PASS T009`. If it is `GATE FAIL T009 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T009 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not touch any other file in `crates/core/src/`.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T009`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T009: Implement the crash budget
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```

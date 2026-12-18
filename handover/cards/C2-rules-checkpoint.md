# C2: Rules checkpoint

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | C2 (checkpoint), phase 2 |
| Depends on | T003, T004, T005, T006, T007, T008, T009, T010, T011, T012, T013, T014, T015 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |

**Create:** none

**Modify:** `crates/core/src/badge.rs`, `crates/core/src/catalog.rs`, `crates/core/src/crash.rs`, `crates/core/src/env.rs`, `crates/core/src/files.rs`, `crates/core/src/layout.rs`, `crates/core/src/links.rs`, `crates/core/src/quiet.rs`, `crates/core/src/report.rs`, `crates/core/src/setup.rs`, `crates/core/src/signin.rs`, `crates/core/src/site.rs`, `crates/core/src/store.rs`, `crates/core/src/vault.rs`, `crates/core/tests/badge.rs`, `crates/core/tests/catalog.rs`, `crates/core/tests/crash.rs`, `crates/core/tests/env.rs`, `crates/core/tests/files.rs`, `crates/core/tests/layout.rs`, `crates/core/tests/links.rs`, `crates/core/tests/quiet.rs`, `crates/core/tests/report.rs`, `crates/core/tests/setup.rs`, `crates/core/tests/signin.rs`, `crates/core/tests/site.rs`, `crates/core/tests/store.rs`, `crates/core/tests/vault.rs`

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card C2`):

1. `cargo fmt --all -- --check` -> exit 0
2. `cargo clippy --locked -p ingle-core --all-targets -- -D warnings` -> exit 0, output contains `Finished`
3. `cargo test --locked -p ingle-core` -> exit 0, output contains `test result: ok`, output does not contain `FAILED`
<!-- END GENERATED SCOPE -->

## Goal

Prove that all small rules work together and are clean.

## Phase summary

| Card | Delivered |
|---|---|
| T003 | Implement address rules |
| T004 | Implement reading unread marks from titles |
| T005 | Implement sign-in page detection |
| T006 | Implement the new window rule |
| T007 | Implement the page rectangle |
| T008 | Implement quiet rules |
| T009 | Implement the crash budget |
| T010 | Implement parsing of page reports |
| T011 | Implement the service list |
| T012 | Add the encryption of kept cookies |
| T013 | Add the file store |
| T014 | Add clock, ids and file names |
| T015 | Implement export and import |

## Verify

First run `cargo fmt --all`. It may change the layout of files from this phase, which is allowed here.


Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check C2`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card C2`

The last line must be `GATE PASS C2`. If it is `GATE FAIL C2 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL C2 verify-<n>`, read the log it names, fix only your files, and run it again.

## Allowed fixes

If a gate fails, fix code only inside the files listed under Modify in the scope block, and only to make an existing test or lint pass as written. If the fix needs any other file, a contract change or a test change, STOP and write a BLOCKED entry.

## Do NOT

- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS C2`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### C2: Rules checkpoint
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```

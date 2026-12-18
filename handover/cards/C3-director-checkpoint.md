# C3: Director checkpoint

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | C3 (checkpoint), phase 3 |
| Depends on | T016, T017, T018, T019, T020, T021, T022 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |

**Create:** none

**Modify:** `crates/core/src/director/apps.rs`, `crates/core/src/director/attention.rs`, `crates/core/src/director/closing.rs`, `crates/core/src/director/life.rs`, `crates/core/src/director/mod.rs`, `crates/core/src/director/pages.rs`, `crates/core/src/director/snapshot.rs`, `crates/core/src/mailbox.rs`, `crates/core/tests/common/mod.rs`, `crates/core/tests/director_apps.rs`, `crates/core/tests/director_attention.rs`, `crates/core/tests/director_closing.rs`, `crates/core/tests/director_frame.rs`, `crates/core/tests/director_pages.rs`, `crates/core/tests/mailbox.rs`

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card C3`):

1. `cargo fmt --all -- --check` -> exit 0
2. `cargo clippy --locked -p ingle-core --all-targets -- -D warnings` -> exit 0, output contains `Finished`
3. `cargo test --locked -p ingle-core` -> exit 0, output contains `test result: ok`, output does not contain `FAILED`
<!-- END GENERATED SCOPE -->

## Goal

Prove the whole behaviour of Ingle with fakes.

## Phase summary

| Card | Delivered |
|---|---|
| T016 | Frame: state, routing, saving, snapshots |
| T017 | Implement apps and workspaces |
| T018 | Add page placing and opening |
| T019 | Add the life of a page |
| T020 | Implement counts, notifications and saved pages |
| T021 | Add the safe close |
| T022 | Add the mailbox |

## Verify

First run `cargo fmt --all`. It may change the layout of files from this phase, which is allowed here.


Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check C3`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card C3`

The last line must be `GATE PASS C3`. If it is `GATE FAIL C3 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL C3 verify-<n>`, read the log it names, fix only your files, and run it again.

## Allowed fixes

If a gate fails, fix code only inside the files listed under Modify in the scope block, and only to make an existing test or lint pass as written. If the fix needs any other file, a contract change or a test change, STOP and write a BLOCKED entry.

## Do NOT

- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS C3`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### C3: Director checkpoint
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```

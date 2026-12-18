# C6: Release checkpoint

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | C6 (checkpoint), phase 6 |
| Depends on | T046, T047 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |

**Create:** none

**Modify:** `README.md`, `SECURITY.md`, `docs/release.md`, `site/index.html`, `site/style.css`, `tests/site.test.ts`

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card C6`):

1. `pnpm test` -> exit 0, output contains `59 passed (59)`
2. `pnpm check` -> exit 0, output contains `0 ERRORS 0 WARNINGS`
3. `cargo clippy --locked --workspace --all-targets -- -D warnings` -> exit 0, output contains `Finished`
4. `cargo test --locked -p ingle-core` -> exit 0, output contains `test result: ok`, output does not contain `FAILED`
5. `pnpm tauri build` -> exit 0, output contains `Finished`
<!-- END GENERATED SCOPE -->

## Goal

Prove that the release build works and can be installed.

## Phase summary

| Card | Delivered |
|---|---|
| T046 | Landing page |
| T047 | Readme, security page, release guide |

## Verify


Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check C6`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card C6`

The last line must be `GATE PASS C6`. If it is `GATE FAIL C6 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL C6 verify-<n>`, read the log it names, fix only your files, and run it again.

## Allowed fixes

If a gate fails, fix code only inside the files listed under Modify in the scope block, and only to make an existing test or lint pass as written. If the fix needs any other file, a contract change or a test change, STOP and write a BLOCKED entry.

## Do NOT

- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS C6`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### C6: Release checkpoint
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```

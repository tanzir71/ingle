# C4: Host checkpoint

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | C4 (checkpoint), phase 4 |
| Depends on | T023, T024, T025, T026, T027, T028, T029, T030, S001 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |

**Create:** none

**Modify:** `src-tauri/src/engine.rs`, `src-tauri/src/key.rs`, `src-tauri/src/lib.rs`, `src-tauri/src/page_events.rs`, `src-tauri/src/page_script.js`, `src-tauri/src/platform/linux.rs`, `src-tauri/src/platform/macos.rs`, `src-tauri/src/platform/mod.rs`, `src-tauri/src/platform/windows.rs`, `src-tauri/src/shared.rs`, `src-tauri/src/shortcuts.rs`, `src-tauri/src/smoke.rs`, `src-tauri/src/tray.rs`, `tests/page-script.test.ts`

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card C4`):

1. `cargo fmt --all -- --check` -> exit 0
2. `cargo clippy --locked --workspace --all-targets -- -D warnings` -> exit 0, output contains `Finished`
3. `cargo test --locked -p ingle-core` -> exit 0, output contains `test result: ok`, output does not contain `FAILED`
4. `pnpm tauri build --debug --no-bundle` -> exit 0, output contains `Built application at`
5. `node scripts/smoke.mjs` -> exit 0, output contains `SMOKE OK`
<!-- END GENERATED SCOPE -->

## Goal

Prove that the real app keeps two sign-ins apart and alive on this computer.

## Phase summary

| Card | Delivered |
|---|---|
| T023 | Add the key and the shared page settings |
| T024 | Add the system specific code |
| T025 | Add the script for web pages |
| T026 | Add the page events |
| T027 | Add the web engine |
| T028 | Add the shortcuts |
| T029 | Add the tray icon |
| T030 | Add the self-test |
| S001 | Compose the host |

## Verify


Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check C4`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card C4`

The last line must be `GATE PASS C4`. If it is `GATE FAIL C4 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL C4 verify-<n>`, read the log it names, fix only your files, and run it again.

## Allowed fixes

If a gate fails, fix code only inside the files listed under Modify in the scope block, and only to make an existing test or lint pass as written. If the fix needs any other file, a contract change or a test change, STOP and write a BLOCKED entry.

## Do NOT

- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS C4`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### C4: Host checkpoint
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```

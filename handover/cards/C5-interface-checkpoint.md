# C5: Interface checkpoint

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | C5 (checkpoint), phase 5 |
| Depends on | T031, T032, T033, T034, T035, T036, T037, T038, T039, T040, T041, T042, T043, T044, T045, S002 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |

**Create:** none

**Modify:** `crates/core/tests/contract.rs`, `src/App.svelte`, `src/lib/api.ts`, `src/lib/catalog.ts`, `src/lib/entries.ts`, `src/lib/menus.ts`, `src/lib/shell.svelte.ts`, `src/lib/words.ts`, `src/main.ts`, `src/ui/AddApp.svelte`, `src/ui/AppPanel.svelte`, `src/ui/AppRow.svelte`, `src/ui/FirstRun.svelte`, `src/ui/Icon.svelte`, `src/ui/LaterPanel.svelte`, `src/ui/QuietPanel.svelte`, `src/ui/Settings.svelte`, `src/ui/Sidebar.svelte`, `src/ui/StatePage.svelte`, `src/ui/Tile.svelte`, `src/ui/TopBar.svelte`, `tests/add.test.ts`, `tests/api.test.ts`, `tests/app-panel.test.ts`, `tests/app-row.test.ts`, `tests/app.test.ts`, `tests/catalog.test.ts`, `tests/contract.test.ts`, `tests/entries.test.ts`, `tests/later-panel.test.ts`, `tests/menus.test.ts`, `tests/quiet-panel.test.ts`, `tests/rig.ts`, `tests/settings.test.ts`, `tests/shell.test.ts`, `tests/sidebar.test.ts`, `tests/states.test.ts`, `tests/topbar.test.ts`, `tests/words.test.ts`

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card C5`):

1. `pnpm test` -> exit 0, output contains `54 passed (54)`
2. `pnpm check` -> exit 0, output contains `0 ERRORS 0 WARNINGS`
3. `cargo fmt --all -- --check` -> exit 0
4. `cargo test --locked -p ingle-core` -> exit 0, output contains `test result: ok`, output does not contain `FAILED`
5. `pnpm tauri build --debug --no-bundle` -> exit 0, output contains `Built application at`
6. `node scripts/smoke.mjs` -> exit 0, output contains `SMOKE OK`
<!-- END GENERATED SCOPE -->

## Goal

Prove that the finished interface works inside the real app.

## Phase summary

| Card | Delivered |
|---|---|
| T031 | Add the link to Rust |
| T032 | Implement the service list helpers |
| T033 | Implement words and times |
| T034 | Implement the command list entries |
| T035 | Implement the right-click menus |
| T036 | Add the app row |
| T037 | Add the sidebar |
| T038 | Add the top bar |
| T039 | Add the Later panel |
| T040 | Add the Quiet panel |
| T041 | Add the app panel |
| T042 | Add the pages for new apps |
| T043 | Add the state pages |
| T044 | Add the settings page |
| T045 | Put the interface together |
| S002 | Same messages on both sides |

## Verify

After this checkpoint a person must run `docs/week-one.md` with real accounts before T046 starts. Write this sentence into your report.


Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check C5`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card C5`

The last line must be `GATE PASS C5`. If it is `GATE FAIL C5 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL C5 verify-<n>`, read the log it names, fix only your files, and run it again.

## Allowed fixes

If a gate fails, fix code only inside the files listed under Modify in the scope block, and only to make an existing test or lint pass as written. If the fix needs any other file, a contract change or a test change, STOP and write a BLOCKED entry.

## Do NOT

- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS C5`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### C5: Interface checkpoint
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```

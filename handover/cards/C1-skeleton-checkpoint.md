# C1: Skeleton checkpoint

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | C1 (checkpoint), phase 1 |
| Depends on | T001, T002 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |

**Create:** none

**Modify:** `Cargo.toml`, `crates/core/Cargo.toml`, `crates/core/src/badge.rs`, `crates/core/src/catalog.rs`, `crates/core/src/crash.rs`, `crates/core/src/director/mod.rs`, `crates/core/src/env.rs`, `crates/core/src/files.rs`, `crates/core/src/layout.rs`, `crates/core/src/lib.rs`, `crates/core/src/links.rs`, `crates/core/src/mailbox.rs`, `crates/core/src/quiet.rs`, `crates/core/src/report.rs`, `crates/core/src/setup.rs`, `crates/core/src/signin.rs`, `crates/core/src/site.rs`, `crates/core/src/store.rs`, `crates/core/src/vault.rs`, `index.html`, `package.json`, `rustfmt.toml`, `src-tauri/Cargo.toml`, `src-tauri/build.rs`, `src-tauri/capabilities/default.json`, `src-tauri/src/engine.rs`, `src-tauri/src/key.rs`, `src-tauri/src/lib.rs`, `src-tauri/src/main.rs`, `src-tauri/src/page_events.rs`, `src-tauri/src/platform/mod.rs`, `src-tauri/src/shared.rs`, `src-tauri/src/shortcuts.rs`, `src-tauri/src/smoke.rs`, `src-tauri/src/tray.rs`, `src-tauri/tauri.conf.json`, `src/App.svelte`, `src/main.ts`, `svelte.config.js`, `tests/skeleton.test.ts`, `tsconfig.json`, `vite.config.ts`

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card C1`):

1. `pnpm check` -> exit 0, output contains `0 ERRORS 0 WARNINGS`
2. `pnpm test` -> exit 0, output contains `1 passed (1)`
3. `pnpm build` -> exit 0, output contains `built in`
4. `cargo fmt --all -- --check` -> exit 0
5. `cargo check --locked --workspace` -> exit 0, output contains `Finished`
<!-- END GENERATED SCOPE -->

## Goal

Prove that everything installs, compiles and is empty.

## Phase summary

| Card | Delivered |
|---|---|
| T001 | Interface skeleton |
| T002 | Rust skeleton |

## Verify


Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check C1`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card C1`

The last line must be `GATE PASS C1`. If it is `GATE FAIL C1 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL C1 verify-<n>`, read the log it names, fix only your files, and run it again.

## Allowed fixes

If a gate fails, fix code only inside the files listed under Modify in the scope block, and only to make an existing test or lint pass as written. If the fix needs any other file, a contract change or a test change, STOP and write a BLOCKED entry.

## Do NOT

- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS C1`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### C1: Skeleton checkpoint
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```

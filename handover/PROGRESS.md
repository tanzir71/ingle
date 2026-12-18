# Progress

Append-only ledger. The executor appends one report per card (template in each card). The run
loop appends one status line per card. The planner curates "Codebase Patterns".

## Codebase Patterns

Facts every later card should know. Planner-curated; executors may propose additions in the
"Learnings" line of their report.

- (none yet)

## Deviations

Choices an executor made that its card did not dictate. The planner reviews these at every
checkpoint.

- (none yet)

## Log

### T001: Create the interface skeleton
- Result: GATE PASS
- Files changed: package.json, tsconfig.json, vite.config.ts, svelte.config.js, index.html, src/main.ts, src/App.svelte, tests/skeleton.test.ts
- Commands run: pnpm install --frozen-lockfile -> exit 0; pnpm check -> exit 0 (0 ERRORS 0 WARNINGS with CLAUDECODE=1); pnpm exec vitest run tests/skeleton.test.ts -> 1 passed (1); pnpm build -> exit 0 (built in)
- Deviations: none
- Learnings: svelte-check only prints `0 ERRORS 0 WARNINGS` when CLAUDECODE=1 is set (otherwise human output); the gate requires that variable in the environment.

- 2026-12-18 17:01:15 T001 passed (Create the interface skeleton)

### T002: Create the Rust skeleton
- Result: GATE PASS
- Files changed: Cargo.toml, rustfmt.toml, crates/core/Cargo.toml, crates/core/src/lib.rs, src-tauri/Cargo.toml, src-tauri/build.rs, src-tauri/tauri.conf.json, src-tauri/capabilities/default.json, src-tauri/src/main.rs, src-tauri/src/lib.rs, crates/core/src/{badge,catalog,crash,env,files,layout,links,mailbox,quiet,report,setup,signin,site,store,vault}.rs, crates/core/src/director/mod.rs, src-tauri/src/{engine,key,page_events,shared,shortcuts,smoke,tray}.rs, src-tauri/src/platform/mod.rs
- Commands run: cargo test --locked -p ingle-core -> exit 0 (test result: ok); cargo check --locked -p ingle -> exit 0 (Finished)
- Deviations: none
- Learnings: none
- 2026-12-18 17:04:25 T002 passed (Create the Rust skeleton)

### C1: Skeleton checkpoint
- Result: GATE PASS
- Files changed: none
- Commands run: pnpm check -> exit 0 (0 ERRORS 0 WARNINGS); pnpm test -> exit 0 (1 passed (1)); pnpm build -> exit 0 (built in); cargo fmt --all -- --check -> exit 0; cargo check --locked --workspace -> exit 0 (Finished)
- Deviations: none
- Learnings: none
- 2026-12-18 17:05:02 C1 passed (Skeleton checkpoint)

### T003: Implement address rules
- Result: GATE PASS
- Files changed: crates/core/tests/site.rs, crates/core/src/site.rs
- Commands run: cargo test --locked -p ingle-core --test site -> exit 0 (4 passed)
- Deviations: none
- Learnings: none
- 2026-12-18 17:05:34 T003 passed (Implement address rules)

### T004: Implement reading unread marks from titles
- Result: GATE PASS
- Files changed: crates/core/tests/badge.rs, crates/core/src/badge.rs
- Commands run: cargo test --locked -p ingle-core --test badge -> exit 0 (4 passed)
- Deviations: none
- Learnings: none
- 2026-12-18 17:05:57 T004 passed (Implement reading unread marks from titles)

### T005: Implement sign-in page detection
- Result: GATE PASS
- Files changed: crates/core/tests/signin.rs, crates/core/src/signin.rs
- Commands run: cargo test --locked -p ingle-core --test signin -> exit 0 (5 passed)
- Deviations: none
- Learnings: none
- 2026-12-18 17:06:22 T005 passed (Implement sign-in page detection)

### T006: Implement the new window rule
- Result: GATE PASS
- Files changed: crates/core/tests/links.rs, crates/core/src/links.rs
- Commands run: cargo test --locked -p ingle-core --test links -> exit 0 (4 passed)
- Deviations: none
- Learnings: none
- 2026-12-18 17:06:45 T006 passed (Implement the new window rule)

### T007: Implement the page rectangle
- Result: GATE PASS
- Files changed: crates/core/tests/layout.rs, crates/core/src/layout.rs
- Commands run: cargo test --locked -p ingle-core --test layout -> exit 0 (5 passed)
- Deviations: none
- Learnings: none
- 2026-12-18 17:07:07 T007 passed (Implement the page rectangle)

### T008: Implement quiet rules
- Result: GATE PASS
- Files changed: crates/core/tests/quiet.rs, crates/core/src/quiet.rs
- Commands run: cargo test --locked -p ingle-core --test quiet -> exit 0 (3 passed)
- Deviations: none
- Learnings: none
- 2026-12-18 17:07:29 T008 passed (Implement quiet rules)

### T009: Implement the crash budget
- Result: GATE PASS
- Files changed: crates/core/tests/crash.rs, crates/core/src/crash.rs
- Commands run: cargo test --locked -p ingle-core --test crash -> exit 0 (3 passed)
- Deviations: none
- Learnings: none
- 2026-12-18 17:07:50 T009 passed (Implement the crash budget)

### T010: Implement parsing of page reports
- Result: GATE PASS
- Files changed: crates/core/tests/report.rs, crates/core/src/report.rs
- Commands run: cargo test --locked -p ingle-core --test report -> exit 0 (4 passed)
- Deviations: none
- Learnings: none
- 2026-12-18 17:08:16 T010 passed (Implement parsing of page reports)

### T011: Implement the service list
- Result: GATE PASS
- Files changed: crates/core/tests/catalog.rs, crates/core/src/catalog.rs
- Commands run: cargo test --locked -p ingle-core --test catalog -> exit 0 (2 passed)
- Deviations: none
- Learnings: none
- 2026-12-18 17:08:39 T011 passed (Implement the service list)

### T012: Add the encryption of kept cookies
- Result: GATE PASS
- Files changed: crates/core/tests/vault.rs, crates/core/src/vault.rs
- Commands run: cargo test --locked -p ingle-core --test vault -> exit 0 (3 passed)
- Deviations: none
- Learnings: none
- 2026-12-18 17:09:03 T012 passed (Add the encryption of kept cookies)

### T013: Add the file store
- Result: GATE PASS
- Files changed: crates/core/tests/store.rs, crates/core/src/store.rs
- Commands run: cargo test --locked -p ingle-core --test store -> exit 0 (6 passed)
- Deviations: none
- Learnings: none
- 2026-12-18 17:09:29 T013 passed (Add the file store)

### T014: Add clock, ids and file names
- Result: GATE PASS
- Files changed: crates/core/tests/env.rs, crates/core/tests/files.rs, crates/core/src/env.rs, crates/core/src/files.rs
- Commands run: cargo test --locked -p ingle-core --test env -> exit 0 (1 passed); cargo test --locked -p ingle-core --test files -> exit 0 (2 passed)
- Deviations: none
- Learnings: none
- 2026-12-18 17:09:55 T014 passed (Add clock, ids and file names)

### T015: Implement export and import
- Result: GATE PASS
- Files changed: crates/core/tests/setup.rs, crates/core/src/setup.rs
- Commands run: cargo test --locked -p ingle-core --test setup -> exit 0 (3 passed)
- Deviations: none
- Learnings: none
- 2026-12-18 17:10:27 T015 passed (Implement export and import)

### C2: Rules checkpoint
- Result: GATE PASS
- Files changed: crates/core/src/setup.rs, crates/core/src/site.rs (cargo fmt)
- Commands run: cargo fmt --all -> exit 0; cargo fmt --all -- --check -> exit 0; cargo clippy --locked -p ingle-core --all-targets -- -D warnings -> exit 0 (Finished); cargo test --locked -p ingle-core -> exit 0 (all ok)
- Deviations: none
- Learnings: none
- 2026-12-18 17:11:06 C2 passed (Rules checkpoint)

### T016: Create the director frame
- Result: GATE PASS
- Files changed: crates/core/src/director/mod.rs, crates/core/src/director/snapshot.rs, crates/core/src/director/apps.rs, crates/core/src/director/pages.rs, crates/core/src/director/life.rs, crates/core/src/director/attention.rs, crates/core/src/director/closing.rs, crates/core/tests/common/mod.rs, crates/core/tests/director_frame.rs
- Commands run: cargo test --locked -p ingle-core --test director_frame -> exit 0 (3 passed)
- Deviations: none
- Learnings: none
- 2026-12-18 17:11:44 T016 passed (Create the director frame)

### T017: Implement apps and workspaces
- Result: GATE PASS
- Files changed: crates/core/tests/director_apps.rs, crates/core/src/director/apps.rs
- Commands run: cargo test --locked -p ingle-core --test director_apps -- <5 tests> -> exit 0 (5 passed)
- Deviations: none
- Learnings: none
- 2026-12-18 17:12:31 T017 passed (Implement apps and workspaces)

### T018: Add page placing and opening
- Result: GATE PASS
- Files changed: crates/core/src/director/pages.rs
- Commands run: cargo test --locked -p ingle-core --test director_apps -> exit 0 (10 passed)
- Deviations: none
- Learnings: none
- 2026-12-18 17:12:57 T018 passed (Add page placing and opening)

### T019: Add the life of a page
- Result: GATE PASS
- Files changed: crates/core/tests/director_pages.rs, crates/core/src/director/life.rs
- Commands run: cargo test --locked -p ingle-core --test director_pages (4 skipped) -> exit 0 (9 passed)
- Deviations: none
- Learnings: none
- 2026-12-18 17:13:30 T019 passed (Add the life of a page)

### T020: Implement counts, notifications and saved pages
- Result: GATE PASS
- Files changed: crates/core/tests/director_attention.rs, crates/core/src/director/attention.rs
- Commands run: cargo test --locked -p ingle-core --test director_attention -> exit 0 (8 passed); cargo test --locked -p ingle-core --test director_pages -> exit 0 (13 passed)
- Deviations: none
- Learnings: none
- 2026-12-18 17:14:20 T020 passed (Implement counts, notifications and saved pages)

### T021: Add the safe close
- Result: GATE PASS
- Files changed: crates/core/tests/director_closing.rs, crates/core/src/director/closing.rs
- Commands run: cargo test --locked -p ingle-core --test director_closing -> exit 0 (6 passed)
- Deviations: none
- Learnings: none
- 2026-12-18 17:14:51 T021 passed (Add the safe close)

### T022: Add the mailbox
- Result: GATE PASS
- Files changed: crates/core/tests/mailbox.rs, crates/core/src/mailbox.rs
- Commands run: cargo test --locked -p ingle-core --test mailbox -> exit 0 (3 passed)
- Deviations: none
- Learnings: none
- 2026-12-18 17:15:19 T022 passed (Add the mailbox)

### C3: Director checkpoint
- Result: GATE PASS
- Files changed: crates/core/src/director/apps.rs, crates/core/src/director/attention.rs (cargo fmt)
- Commands run: cargo fmt --all -> exit 0; cargo fmt --all -- --check -> exit 0; cargo clippy --locked -p ingle-core --all-targets -- -D warnings -> exit 0 (Finished); cargo test --locked -p ingle-core -> exit 0 (all ok)
- Deviations: none
- Learnings: none
- 2026-12-18 17:15:56 C3 passed (Director checkpoint)

### T023: Add the key and the shared page settings
- Result: GATE PASS
- Files changed: src-tauri/src/key.rs, src-tauri/src/shared.rs
- Commands run: cargo check --locked -p ingle -> exit 0 (Finished)
- Deviations: none
- Learnings: none
- 2026-12-18 17:16:23 T023 passed (Add the key and the shared page settings)

### T024: Add the system specific code
- Result: GATE PASS
- Files changed: src-tauri/src/platform/mod.rs, src-tauri/src/platform/windows.rs, src-tauri/src/platform/macos.rs, src-tauri/src/platform/linux.rs
- Commands run: cargo check --locked -p ingle -> exit 0 (Finished)
- Deviations: none
- Learnings: none
- 2026-12-18 17:16:50 T024 passed (Add the system specific code)

### T025: Add the script for web pages
- Result: GATE PASS
- Files changed: tests/page-script.test.ts, src-tauri/src/page_script.js
- Commands run: pnpm exec vitest run tests/page-script.test.ts -> exit 0 (5 passed)
- Deviations: none
- Learnings: none
- 2026-12-18 17:17:24 T025 passed (Add the script for web pages)

### T026: Add the page events
- Result: GATE PASS
- Files changed: src-tauri/src/page_events.rs
- Commands run: cargo check --locked -p ingle -> exit 0 (Finished)
- Deviations: none
- Learnings: none
- 2026-12-18 17:17:50 T026 passed (Add the page events)

### T027: Add the web engine
- Result: GATE PASS
- Files changed: src-tauri/src/engine.rs
- Commands run: cargo check --locked -p ingle -> exit 0 (Finished)
- Deviations: none
- Learnings: none
- 2026-12-18 17:18:19 T027 passed (Add the web engine)

### T028: Add the shortcuts
- Result: GATE PASS
- Files changed: src-tauri/src/shortcuts.rs
- Commands run: cargo check --locked -p ingle -> exit 0 (Finished)
- Deviations: none
- Learnings: none
- 2026-12-18 17:18:47 T028 passed (Add the shortcuts)

### T029: Add the tray icon
- Result: GATE PASS
- Files changed: src-tauri/src/tray.rs
- Commands run: cargo check --locked -p ingle -> exit 0 (Finished)
- Deviations: none
- Learnings: none
- 2026-12-18 17:19:11 T029 passed (Add the tray icon)

### T030: Add the self-test
- Result: GATE PASS
- Files changed: src-tauri/src/smoke.rs
- Commands run: cargo check --locked -p ingle -> exit 0 (Finished)
- Deviations: none
- Learnings: none
- 2026-12-18 17:19:38 T030 passed (Add the self-test)

### S001: Compose the host
- Result: GATE PASS
- Files changed: src-tauri/src/lib.rs
- Commands run: cargo fmt --all -> exit 0; cargo clippy --locked --workspace --all-targets -- -D warnings -> exit 0 (Finished); pnpm tauri build --debug --no-bundle -> exit 0 (Built application at); node scripts/smoke.mjs -> exit 0 (SMOKE OK)
- Deviations: none
- Learnings: none
- 2026-12-18 17:24:07 S001 passed (Compose the host)

### C4: Host checkpoint
- Result: GATE PASS
- Files changed: none
- Commands run: cargo fmt --all -- --check -> exit 0; cargo clippy --locked --workspace --all-targets -- -D warnings -> exit 0 (Finished); cargo test --locked -p ingle-core -> exit 0; pnpm tauri build --debug --no-bundle -> exit 0 (Built application at); node scripts/smoke.mjs -> exit 0 (SMOKE OK)
- Deviations: none
- Learnings: none
- 2026-12-18 17:25:41 C4 passed (Host checkpoint)

### T031: Add the link to Rust
- Result: GATE PASS
- Files changed: tests/rig.ts, tests/api.test.ts, tests/shell.test.ts, src/lib/api.ts, src/lib/shell.svelte.ts
- Commands run: pnpm exec vitest run tests/api.test.ts tests/shell.test.ts -> exit 0 (5 passed); pnpm check -> exit 0 (0 ERRORS 0 WARNINGS)
- Deviations: none
- Learnings: none
- 2026-12-18 17:26:23 T031 passed (Add the link to Rust)

### T032: Implement the service list helpers
- Result: GATE PASS
- Files changed: tests/catalog.test.ts, src/lib/catalog.ts
- Commands run: pnpm exec vitest run tests/catalog.test.ts -> exit 0 (4 passed); pnpm check -> exit 0 (0 ERRORS 0 WARNINGS)
- Deviations: none
- Learnings: none
- 2026-12-18 17:27:04 T032 passed (Implement the service list helpers)

### T033: Implement words and times
- Result: GATE PASS
- Files changed: tests/words.test.ts, src/lib/words.ts
- Commands run: pnpm exec vitest run tests/words.test.ts -> exit 0 (5 passed); pnpm check -> exit 0 (0 ERRORS 0 WARNINGS)
- Deviations: none
- Learnings: none
- 2026-12-18 17:27:47 T033 passed (Implement words and times)

### T034: Implement the command list entries
- Result: GATE PASS
- Files changed: tests/entries.test.ts, src/lib/entries.ts
- Commands run: pnpm exec vitest run tests/entries.test.ts -> exit 0 (5 passed); pnpm check -> exit 0 (0 ERRORS 0 WARNINGS)
- Deviations: none
- Learnings: none
- 2026-12-18 17:28:36 T034 passed (Implement the command list entries)

### T035: Implement the right-click menus
- Result: GATE PASS
- Files changed: tests/menus.test.ts, src/lib/menus.ts
- Commands run: pnpm exec vitest run tests/menus.test.ts -> exit 0 (2 passed); pnpm check -> exit 0 (0 ERRORS 0 WARNINGS)
- Deviations: none
- Learnings: none
- 2026-12-18 17:29:17 T035 passed (Implement the right-click menus)

### T036: Add the app row
- Result: GATE PASS
- Files changed: tests/app-row.test.ts, src/ui/Icon.svelte, src/ui/Tile.svelte, src/ui/AppRow.svelte
- Commands run: pnpm exec vitest run tests/app-row.test.ts -> exit 0 (3 passed); pnpm check -> exit 0 (0 ERRORS 0 WARNINGS)
- Deviations: none
- Learnings: none
- 2026-12-18 17:30:02 T036 passed (Add the app row)

### T037: Add the sidebar
- Result: GATE PASS
- Files changed: tests/sidebar.test.ts, src/ui/Sidebar.svelte
- Commands run: pnpm exec vitest run tests/sidebar.test.ts -> exit 0 (4 passed); pnpm check -> exit 0 (0 ERRORS 0 WARNINGS)
- Deviations: none
- Learnings: none
- 2026-12-18 17:30:46 T037 passed (Add the sidebar)

### T038: Add the top bar
- Result: GATE PASS
- Files changed: tests/topbar.test.ts, src/ui/TopBar.svelte
- Commands run: pnpm exec vitest run tests/topbar.test.ts -> exit 0 (4 passed); pnpm check -> exit 0 (0 ERRORS 0 WARNINGS)
- Deviations: none
- Learnings: none
- 2026-12-18 17:31:29 T038 passed (Add the top bar)

### T039: Add the Later panel
- Result: GATE PASS
- Files changed: tests/later-panel.test.ts, src/ui/LaterPanel.svelte
- Commands run: pnpm exec vitest run tests/later-panel.test.ts -> exit 0 (2 passed); pnpm check -> exit 0 (0 ERRORS 0 WARNINGS)
- Deviations: none
- Learnings: none
- 2026-12-18 17:32:11 T039 passed (Add the Later panel)

### T040: Add the Quiet panel
- Result: GATE PASS
- Files changed: tests/quiet-panel.test.ts, src/ui/QuietPanel.svelte
- Commands run: pnpm exec vitest run tests/quiet-panel.test.ts -> exit 0 (1 passed); pnpm check -> exit 0 (0 ERRORS 0 WARNINGS)
- Deviations: none
- Learnings: none
- 2026-12-18 17:32:55 T040 passed (Add the Quiet panel)

### T041: Add the app panel
- Result: GATE PASS
- Files changed: tests/app-panel.test.ts, src/ui/AppPanel.svelte
- Commands run: pnpm exec vitest run tests/app-panel.test.ts -> exit 0 (1 passed); pnpm check -> exit 0 (0 ERRORS 0 WARNINGS)
- Deviations: none
- Learnings: none
- 2026-12-18 17:33:38 T041 passed (Add the app panel)

### T042: Add the pages for new apps
- Result: GATE PASS
- Files changed: tests/add.test.ts, src/ui/AddApp.svelte, src/ui/FirstRun.svelte
- Commands run: pnpm exec vitest run tests/add.test.ts -> exit 0 (3 passed); pnpm check -> exit 0 (0 ERRORS 0 WARNINGS)
- Deviations: none
- Learnings: none
- 2026-12-18 17:34:26 T042 passed (Add the pages for new apps)

### T043: Add the state pages
- Result: GATE PASS
- Files changed: tests/states.test.ts, src/ui/StatePage.svelte
- Commands run: pnpm exec vitest run tests/states.test.ts -> exit 0 (3 passed); pnpm check -> exit 0 (0 ERRORS 0 WARNINGS)
- Deviations: none
- Learnings: none
- 2026-12-18 17:35:10 T043 passed (Add the state pages)

### T044: Add the settings page
- Result: GATE PASS
- Files changed: tests/settings.test.ts, src/ui/Settings.svelte
- Commands run: pnpm exec vitest run tests/settings.test.ts -> exit 0 (1 passed); pnpm check -> exit 0 (0 ERRORS 0 WARNINGS)
- Deviations: none
- Learnings: none
- 2026-12-18 17:35:55 T044 passed (Add the settings page)

### T045: Put the interface together
- Result: GATE PASS
- Files changed: tests/app.test.ts, src/App.svelte, src/main.ts
- Commands run: pnpm exec vitest run tests/app.test.ts -> exit 0 (3 passed); pnpm exec vitest run tests/skeleton.test.ts -> exit 0 (1 passed); pnpm check -> exit 0 (0 ERRORS 0 WARNINGS); pnpm build -> exit 0 (built in)
- Deviations: none
- Learnings: none
- 2026-12-18 17:36:55 T045 passed (Put the interface together)

### S002: Prove that both sides speak the same language
- Result: GATE PASS
- Files changed: crates/core/tests/contract.rs, tests/contract.test.ts
- Commands run: cargo test --locked -p ingle-core --test contract -> exit 0 (2 passed); pnpm exec vitest run tests/contract.test.ts -> exit 0 (2 passed)
- Deviations: none
- Learnings: none
- 2026-12-18 17:37:29 S002 passed (Prove that both sides speak the same language)

### C5: Interface checkpoint
- Result: GATE PASS
- Files changed: none
- Commands run: pnpm test -> exit 0 (54 passed); pnpm check -> exit 0 (0 ERRORS 0 WARNINGS); cargo fmt --all -- --check -> exit 0; cargo test --locked -p ingle-core -> exit 0; pnpm tauri build --debug --no-bundle -> exit 0 (Built application at); node scripts/smoke.mjs -> exit 0 (SMOKE OK)
- Deviations: none
- Learnings: After this checkpoint a person must run `docs/week-one.md` with real accounts before T046 starts.
- 2026-12-18 17:39:28 C5 passed (Interface checkpoint)

### T046: Build the landing page
- Result: GATE PASS
- Files changed: tests/site.test.ts, site/index.html, site/style.css
- Commands run: pnpm exec vitest run tests/site.test.ts -> exit 0 (5 passed)
- Deviations: none
- Learnings: none
- 2026-12-18 20:15:07 T046 passed (Build the landing page)

### T047: Write the readme and the release guide
- Result: GATE PASS
- Files changed: README.md, SECURITY.md, docs/release.md
- Commands run: node -p "..." (file length > 900) -> exit 0 (true)
- Deviations: none
- Learnings: none
- 2026-12-18 20:15:35 T047 passed (Write the readme and the release guide)

### C6: Release checkpoint
- Result: GATE PASS
- Files changed: none
- Commands run: pnpm test -> exit 0 (59 passed); pnpm check -> exit 0 (0 ERRORS 0 WARNINGS); cargo clippy --locked --workspace --all-targets -- -D warnings -> exit 0 (Finished); cargo test --locked -p ingle-core -> exit 0; pnpm tauri build -> exit 0 (Finished)
- Deviations: none
- Learnings: The first release build took longer than the 10-minute foreground timeout and was run in the background.
- 2026-12-18 20:45:15 C6 passed (Release checkpoint)

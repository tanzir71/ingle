# Ingle: overview

> Planner-owned. The executor reads this for context only; it never edits it.

## Product

Ingle is a desktop browser for the web apps a person never closes: chat, mail, boards, any address. One window, apps sorted into workspaces, one private sign-in per app. Windows 10 and 11 and macOS 14 or later come first, Linux is second tier. No account, no server, no tracking. The one promise that beats every other is reliability: people stay signed in.

Design: Figma file `JQph3IbAjQf4fGZr2b2sSB`, pages App, Landing and Foundations. `src/ui.css` holds the finished look. Components only use its classes.

## Requirements (EARS)

| Id | Requirement |
|---|---|
| R1 | THE SYSTEM SHALL host any http or https address as an app, from the built-in list or pasted by the user. |
| R2 | THE SYSTEM SHALL give every app its own persistent sign-in, unless the user chooses to share one. |
| R3 | WHEN Ingle restarts, also after a forced kill, THE SYSTEM SHALL show every app still signed in, on the page it was left on. |
| R4 | WHEN the user quits THE SYSTEM SHALL send every open page to a blank address, wait for it up to 3000 ms, and only then exit. |
| R5 | WHERE "Keep sign-ins that websites drop on close" is on THE SYSTEM SHALL store cookies without expiry encrypted on disk and give them back before the app loads. |
| R6 | THE SYSTEM SHALL group apps into workspaces, show one open workspace, and fold the others to one line with their count. |
| R7 | THE SYSTEM SHALL show exactly one state per app: a count, a dot, quiet, asleep, sign in, stopped, or nothing. |
| R8 | IF an app that was signed in shows a sign-in page THEN THE SYSTEM SHALL say "sign in" in its row, clear its count, and show a strip above the page. |
| R9 | IF a page crashes THEN THE SYSTEM SHALL reload it, and after the fourth crash in five minutes stop it and offer "Start it again". |
| R10 | IF Google refuses the sign-in THEN THE SYSTEM SHALL say so and offer the normal browser. It SHALL NOT imitate another browser. |
| R11 | WHEN the user presses Ctrl T (Command T on macOS) THE SYSTEM SHALL open one list for apps, workspaces, saved pages and addresses, and slide the page down by the height of the list. |
| R12 | WHEN the user saves a page for later THE SYSTEM SHALL keep its title, address and app, and notify once when its time comes. |
| R13 | WHILE a quiet rule covers an app THE SYSTEM SHALL show no notifications from it and keep its count up to date. |
| R14 | WHEN the user puts an app to sleep THE SYSTEM SHALL let the page save, close it, and reopen it on the same page later. Nothing sleeps on its own. |
| R15 | THE SYSTEM SHALL open links to other sites in the normal browser, and sign-in windows in a small window with the same sign-in. |
| R16 | THE SYSTEM SHALL give web pages no access to any Rust command. |
| R17 | THE SYSTEM SHALL never write the library in a way that can lose it: temp file, flush, backup, rename. |
| R18 | THE SYSTEM SHALL export and import apps, workspaces and saved pages without any sign-in data. |
| R19 | THE SYSTEM SHALL look as in Figma, in light and dark, with the sidebar as names or icons. |
| R20 | THE SYSTEM SHALL have a landing page that loads nothing from other servers and states the limits plainly. |

## Non-goals for version 1

Do not build any of these: AI, two-way integrations, calendar, time blocking, user accounts, sync, ad blocking, split view, link preview, scheduled workspaces, automatic sleep, per-site badge scripts, find in page, spell check settings, auto-update, browser extensions, GitHub Actions.

## Assumptions

- Working name Ingle, identifier `com.tanziro.ingle`, repository `tanzir71/ingle`, licence Apache-2.0. Check the name before the first public release.
- Tauri is pinned to exactly 2.13.1. Its multi-webview API is marked unstable. 2.13.0 is the lowest version with separate sign-ins and correct placing on Linux.
- The library is one JSON file, not SQLite: a few hundred entries, easy to read and to repair.
- The safe close is drawn in the page area of the main window.
- Windows and macOS were type-checked but not run while planning. `scripts/smoke.mjs` runs for real in S001 and is the proof for this computer.

## Stack (pinned)

| Tool | Version | Used for |
|---|---|---|
| Rust | stable, 1.92 or later | core and host |
| tauri | =2.13.1, feature `unstable` | window, web pages |
| Node | 22.12 or later | tools |
| pnpm | 10.28.0 | packages |
| Svelte | 5.61.1 | interface |
| Vite / Vitest | 8.4.4 / 5.1.2 | build and tests |
| TypeScript | 6.0.3 | types |

`Cargo.lock` and `pnpm-lock.yaml` are part of the plan. Never change them.

| Purpose | Command |
|---|---|
| Install | `pnpm install --frozen-lockfile` |
| One Rust test file | `cargo test --locked -p ingle-core --test <name>` |
| All Rust tests | `cargo test --locked -p ingle-core` |
| Rust lint | `cargo clippy --locked --workspace --all-targets -- -D warnings` |
| One interface test file | `pnpm exec vitest run tests/<name>.test.ts` |
| Types | `pnpm check` |
| Build the app | `pnpm tauri build --debug --no-bundle` |
| Proof that sign-ins survive | `node scripts/smoke.mjs` |

Never run `cargo test` for the package `ingle` on Windows. Test programs of a Tauri crate miss a Windows manifest and do not start. Everything that needs tests lives in `ingle-core`.

## Module map

| Module | Paths | Responsibility | Provides | Consumes |
|---|---|---|---|---|
| contracts | `crates/core/src/contracts/**`, `src/contracts/**` | Shared names, ports, fakes | - | - |
| core | `crates/core/**` | Every decision, without a window | Director, Mailbox, FileStore | - |
| host | `src-tauri/**` | Window, web engine, tray, shortcuts | act, snapshot | Director, Mailbox, FileStore |
| shell | `src/**` | The interface | - | act, snapshot |
| site | `site/**` | Landing page | - | - |

Provided files that no card changes: `src/ui.css`, `src/assets/icons.ts`, `crates/core/catalog.json`, `contracts/fixtures/*`, `scripts/smoke.mjs`, `src-tauri/icons/*`, `site/assets/*`, both lock files, `LICENSE`, `THIRD_PARTY_NOTICES.md`, `docs/week-one.md`.

## Data flow

1. The shell calls the command `act` with one `Action`. The command runs off the UI thread and posts a letter to the `Mailbox`.
2. The host thread owns the `Director`. It handles one letter at a time, calls the `Engine` port, and answers with a `Snapshot`.
3. Page events (title, loaded, crash, report) run on the UI thread. They only post a `Signal` and never wait. This is why the app cannot deadlock.
4. A ticker posts `Signal::Tick` every 500 ms: queued pages open, pages are polled, quiet rules end, saved pages come back.
5. After every letter the director makes the visible page match its state, saves the library if it changed, and the host sends the event `snapshot` if the snapshot changed.
6. Web pages are native layers above the shell. The shell never draws over a page: the command list pushes the page down, panels make it narrower, menus are system menus.

## Seam matrix

| Seam | Producer → Consumer | Symbols | Type | Card |
|---|---|---|---|---|
| S001 | core → host | Director, Mailbox, FileStore | compose | S001 |
| S002 | host → shell | act, snapshot | contract-test | S002 |

## Phases

| Phase | Cards | Checkpoint | Delivers |
|---|---|---|---|
| 1 Foundation | T001-T002 | C1 | Everything installs, builds and is empty |
| 2 Rules | T003-T015 | C2 | Addresses, badges, sign-in detection, storage, encryption |
| 3 Director | T016-T022 | C3 | The whole behaviour, proven with fakes |
| 4 Host | T023-T030, S001 | C4 | A real window with real pages. Sign-ins survive on this computer |
| 5 Interface | T031-T045, S002 | C5 | The app as designed. Then a person runs `docs/week-one.md` |
| 6 Release | T046-T047 | C6 | Landing page, readme, installer |

## Glossary

| Term | Meaning |
|---|---|
| App | One entry in the sidebar. Two entries for the same service are two apps |
| Profile | The stored sign-in of an app: cookies, storage, cache |
| Page | The native web view of an app |
| Shell | Ingle's own interface, the web view with the label `shell` |
| Strip | The message line between top bar and page |
| Short cookie | A cookie without expiry. Browsers delete it on close |
| Retiring | A page on its way to sleep that still gets time to save |

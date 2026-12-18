# T047: Write the readme and the release guide

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T047 (build), phase 6 |
| Depends on | T046 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R20 |

**Create:** `README.md`, `SECURITY.md`, `docs/release.md`

**Modify:** none

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T047`):

1. `node -p "['README.md','SECURITY.md','docs/release.md'].every(f => require('fs').readFileSync(f, 'utf8').length > 900)"` -> exit 0, output contains `true`
<!-- END GENERATED SCOPE -->

## Goal

A visitor understands Ingle, and Tanzir can make a release.

## Context

Last build card.

## Contracts (do not modify)

None beyond the code in the steps.

## Current state

The files to create do not exist yet.

## Steps

1. Create `README.md` with exactly this content:

````markdown
# Ingle

A browser for the apps you never close.

Ingle keeps chat, mail and any other web app in one window, sorted into workspaces. Every app has its own sign-in, and it is still there after a restart. Free, open source, no account.

![Ingle with a chat app open](site/assets/window.png)

## What it does

- **Any web app.** Pick from the list or paste an address. Add a service twice to use two accounts.
- **Workspaces.** One is open, the others fold to one line that still shows what is waiting.
- **Stays signed in.** Each app gets its own profile. Before Ingle quits, every app gets up to three seconds to save its sign-in.
- **Says what is going on.** A count, a dot, or one word: quiet, asleep, sign in, stopped.
- **One field.** Ctrl T (Command T on a Mac) goes to any app, workspace, saved page or address.
- **Later and Quiet.** Bring a page back at a time you pick. Silence an app, a workspace or everything, and it ends by itself.

## What it does not promise

- Google may refuse the sign-in. Ingle tells you and opens your normal browser. It does not pretend to be Chrome.
- On Linux, calls do not work in the web engine we tested (Ubuntu 24.04).
- An app you put to sleep cannot alert you.
- Web apps need memory. Sleep is what gives it back.

## Build it

You need Rust 1.92 or later, Node 22.12 or later, pnpm 10, and the [system packages for Tauri](https://v2.tauri.app/start/prerequisites/).

```sh
git clone https://github.com/tanzir71/ingle
cd ingle
pnpm install
pnpm tauri dev
```

| Command | What it does |
|---|---|
| `cargo test -p ingle-core` | Tests every decision Ingle makes |
| `pnpm test` | Tests the interface |
| `pnpm tauri build --debug --no-bundle`, then `pnpm smoke` | Starts the real app four times, once after a forced kill, and checks that both test apps are still signed in |
| `pnpm tauri build` | Makes the installer for your system |

## How it is built

`crates/core` decides everything and knows no window. `src-tauri` puts the system's own web engine behind one small port. `src` is the interface in Svelte. Web pages get no access to Rust.

## Licence

Apache-2.0. See [LICENSE](LICENSE) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). Service names belong to their owners.
````

2. Create `SECURITY.md` with exactly this content:

```markdown
# Security

## Report a problem

Please use "Report a vulnerability" on the Security tab of this repository. Do not open a public issue.

## What Ingle stores, and where

Everything stays on your computer, in the app data folder of your system.

| What | Where | Protection |
|---|---|---|
| Apps, workspaces, saved pages | `library.json` | Plain text. Contains addresses, no passwords |
| Sign-ins of the websites | Profiles of the system web engine | As in any browser. Anyone with access to your user account can read them |
| Cookies without expiry | `cookies/*.bin` | Encrypted with ChaCha20-Poly1305. The key is in the system keychain. Can be switched off |

## Rules the code keeps

- Web pages and sign-in windows have no Tauri permissions. Only the web view with the label `shell` can call Rust.
- What a page reports (notifications, badge numbers) is limited in size and never run as code.
- Ingle does not change how it identifies itself to websites.
- SmartScreen stays on in WebView2.
- Links with other schemes than http, https, mailto and tel are refused.
```

3. Create `docs/release.md` with exactly this content:

```markdown
# Make a release

There is no build server. Build each system on a computer that runs it.

1. Run every row of `docs/week-one.md` and fix what fails.
2. Set the same version in `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, and in the texts of `src/ui/Settings.svelte` and `src/ui/StatePage.svelte`.
3. Run `cargo test -p ingle-core`, `pnpm test`, `pnpm check`.
4. Run `pnpm tauri build`. The installers are in `target/release/bundle`.
5. Install it from the installer and run `node scripts/smoke.mjs target/release/ingle.exe` (on macOS and Linux without `.exe`).
6. Create a GitHub release with the tag `v0.1.0` and upload the installers.

| System | What users see without a signature | Way out |
|---|---|---|
| Windows | SmartScreen warns on first start | Apply to [SignPath Foundation](https://signpath.org/terms) after the first public release. It is free for open source |
| macOS | The app does not open with a double click | Apple Developer Program, 99 USD a year, then [sign and notarize](https://v2.tauri.app/distribute/sign/macos/) |
| Linux | Nothing | - |

## Landing page

`site/` is plain HTML and CSS. In the repository settings choose Pages, "Deploy from a branch", or copy the folder to any web host.
```


## Acceptance criteria

- THE SYSTEM SHALL have a readme, a security page and a release guide. (verify-1)

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T047`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T047`

The last line must be `GATE PASS T047`. If it is `GATE FAIL T047 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T047 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T047`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T047: Write the readme and the release guide
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```

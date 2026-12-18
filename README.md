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

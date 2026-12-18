# Ingle

A browser for the apps you never close.

Ingle keeps chat, mail and any other web app in one window, sorted into workspaces. Each app gets a separate profile by default. Ingle restores saved sessions when you restart. Free, open source, no account.

![Ingle with a chat app open](site/assets/window.png)

## What it does

- **Any web app.** Pick from the list or paste an address. Add a service twice to use two accounts.
- **Workspaces.** Click a heading to expand or collapse just that group. Keep any combination open, even none. Ingle remembers the layout when you restart. Click an app to switch pages, or use Ctrl Alt 1–9 (Command Option 1–9 on Mac) to switch workspaces. Use **+** to create a workspace. Right-click a heading to rename it or remove an empty group.
- **Session recovery.** Ingle checks for changed session cookies every second. Before quitting, each page gets up to three seconds to save. A site can still expire its session, and a sudden stop can lose the latest changes.
- **Says what is going on.** A count, a dot, or one word: quiet, asleep, sign in, stopped.
- **One field.** Ctrl T (Command T on a Mac) goes to any app, workspace, saved page or address.
- **Later and Quiet.** Bring a page back at a time you pick. Silence an app, a workspace or everything. Reminders stay visible in Later and notify you when Quiet ends.

## Browser extensions on Windows

Open an app and choose **App settings → Browser extensions → Load unpacked extension**. Choose a trusted unpacked Chrome extension folder that contains `manifest.json`. Leave that folder in place. Reload pages to apply changes. To uninstall an extension, click the × next to its name.

WebView2 manages extensions for each sign-in profile. Apps sharing a sign-in also share its extensions. A setup export leaves extensions behind. Ingle does not install store links or packed files. Compatibility varies, particularly for extensions that depend on a browser toolbar. This loader is available on Windows only.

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
| `pnpm tauri build --debug --no-bundle`, then `pnpm smoke` | Runs four isolated launches and checks sign-in separation, popup permissions, safe close and restoration of changed cookies and routes after a forced kill |
| `pnpm tauri build` | Makes the installer for your system |

## How it is built

`crates/core` decides everything and knows no window. `src-tauri` puts the system's own web engine behind one small port. `src` is the interface in Svelte. Web pages get no access to Rust.

## Licence

Apache-2.0. See [LICENSE](LICENSE) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). Service names belong to their owners.

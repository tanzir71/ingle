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

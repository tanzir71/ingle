# Security

## Report a problem

Please use "Report a vulnerability" on the Security tab of this repository. Do not open a public issue.

## What Ingle stores, and where

Everything stays on your computer, in the app data folder of your system.

| What | Where | Protection |
|---|---|---|
| Apps, workspaces, saved pages | `library.json` | Plain text. URLs and titles may contain private information |
| Sign-ins of the websites | Profiles of the system web engine | As in any browser. Anyone with access to your user account can read them |
| Cookies without expiry | `cookies/*.bin` | Encrypted with ChaCha20-Poly1305. The key is in the system keychain. Can be switched off |

## Moving a setup

Setup exports omit the cookie vault, browsing history, URL user information, queries and fragments. Imported apps and saved pages may therefore open at a less specific address. Review names, titles and URL paths before sharing a file. They can still contain private information.

If a key or cookie snapshot cannot be read, Ingle warns you and leaves that snapshot untouched. Check your keychain and restart the app. Signing out or removing the last app using that profile deletes its saved cookies.

## Browser extensions on Windows

Only install an unpacked extension from a folder you trust. Depending on its permissions, it can read or modify web pages and access authentication data in every app sharing that profile. Keep the source folder secure. WebView2 loads the extension from that folder. The Ingle interface uses a separate webview without extension support.

## Rules the code keeps

- Web pages and sign-in windows have no Tauri permissions. Only the web view with the label `shell` can call Rust.
- What a page reports (notifications, badge numbers) is limited in size and never run as code.
- Ingle does not change how it identifies itself to websites.
- SmartScreen stays on in WebView2.
- Links with other schemes than http, https, mailto and tel are refused.

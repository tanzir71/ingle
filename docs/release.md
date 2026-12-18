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

# Make a release

Build each installer on its target operating system. The Pages workflow only publishes the website.

1. Run every row of `docs/week-one.md` and fix what fails.
2. Set the same version in `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, and in the texts of `src/ui/Settings.svelte` and `src/ui/StatePage.svelte`.
3. Run `cargo test -p ingle-core`, `pnpm test`, `pnpm check`.
4. If the Windows icon has changed, run `cargo clean --release -p ingle` first. Cargo can reuse the previous release icon even after a debug clean. Run `pnpm tauri build`. The installers are in `target/release/bundle`.
5. Install the package on a test machine. Run `node scripts/smoke.mjs "<absolute path to installed executable>"`. On Windows, point the command at the installed `ingle.exe`. Confirm all four stages pass. Launch the installed app normally to check the real keychain, tray and single-instance behavior.
6. Create a GitHub release with the tag `v0.1.0` and upload the installers.

| System | What users see without a signature | Way out |
|---|---|---|
| Windows | SmartScreen warns on first start | Apply to [SignPath Foundation](https://signpath.org/terms) after the first public release. It is free for open source |
| macOS | The app does not open with a double click | Apple Developer Program, 99 USD a year, then [sign and notarize](https://v2.tauri.app/distribute/sign/macos/) |
| Linux | Nothing | - |

## Landing page

`site/` is plain HTML and CSS. In the repository Pages settings, choose GitHub Actions. `.github/workflows/pages.yml` publishes this folder on pushes to `main` and supports a manual run.

# Build on Tauri, win on sessions

**Build on Tauri 2.13.1, which shows each web app in the operating system's own web engine. Treat Windows and macOS 14+ as the main platforms and Linux as a second tier.** It is the most mature Rust route with separate, lasting logins per account, though its multi-webview API is still flagged unstable, so pin the exact version. Make session survival the headline feature, because lost logins are the best-documented complaint in this category. Borrow three Akiflow ideas that need no server: a command bar, save for later, and "quiet until". Reuse Ferdium's MIT-licensed catalogue of 441 services and publish under Apache-2.0. Do not promise Google sign-in, calls on Linux, or lower memory use. Nothing has yet run on a real Windows or Mac machine, so week one must be a test week with an exit: if logins do not survive restarts there, Electron is the more reliable base.

**How to read the evidence.** "Tested" means this research ran it, on Ubuntu 24.04 only, with trivial pages and no real accounts. "Documented" means vendor docs, source code, changelogs or issue reports; cited claims are documented unless marked otherwise. "Inference" means judgement. The core Tauri calls also type-check for Windows, macOS and Linux, which proves the code compiles and nothing about how it behaves.

## Franz left the "any web app" slot open

Franz 6, rebuilt on Electron in 2026, now sells an AI inbox, and its free plan stops at **3 services and 1 workspace** ([Franz pricing](https://meetfranz.com/pricing)). The public repository holds only the retired Franz 5 ([Franz repo](https://github.com/meetfranz/franz)).

The real benchmark is Ferdium: free, open source, active and usable without an account ([Ferdium](https://github.com/ferdium/ferdium-app)). It ships Electron, as does [Station](https://github.com/getstation/desktop-app), while [Wavebox](https://github.com/wavebox/waveboxapp/blob/HEAD/STABLE_CHANGELOG.md) is a full Chromium browser. The closest Rust project, Orbly, has no releases and four days of commits from February 2026 ([Orbly](https://github.com/fluffypony/orbly)). GitHub search was unavailable, so small rivals may have been missed.

## System engines are the best Rust bet, except on Linux

| Route | State, December 2026 | Verdict |
|---|---|---|
| [Tauri 2.13.1](https://crates.io/crates/tauri), system engines | Stable; multi-webview behind a flag | Use, pinned |
| [Tauri 3 with bundled Chromium](https://crates.io/crates/tauri-runtime-cef) | 3.0.0-alpha.8 | Planned second engine |
| [Servo 0.9.0](https://servo.org/blog/2026/12/11/servo-0.9.0-release/) | Fails Cloudflare's verification | No |
| [Electron 45](https://registry.npmjs.org/electron) | Mature, not Rust | Fallback |

Windows supplies a self-updating Chromium engine; macOS supplies WebKit, updated only with the system ([Tauri docs](https://v2.tauri.app/reference/webview-versions/)). That hands engine patching to Microsoft and Apple, at the cost of supporting different engines (inference). If Linux calls or identical behaviour everywhere are required on day one, choose Electron instead. Version 2.13.0 is the floor because it added per-account isolation on Windows and macOS ([PR 16054](https://www.github.com/tauri-apps/tauri/pull/16054)) and fixed Linux layout ([PR 16507](https://www.github.com/tauri-apps/tauri/pull/16507)). Below macOS 14, every account silently shares one cookie store ([wry source](https://static.crates.io/crates/wry/wry-0.58.2.crate)), so the app must refuse to install there.

Linux is weaker. **Tested: Ubuntu's WebKitGTK has no WebRTC peer connection, so calls cannot work.** Other distributions were not checked.

Memory is not a selling point. **Tested: 20 isolated trivial pages used 1,364 MB in Tauri and 495 MB in [Electron](https://registry.npmjs.org/electron).** That was one run on Linux and says nothing about Windows or macOS. Size does favour Tauri: an 11.4 MB test binary against 275 MB for unpacked Electron, because the engine comes with the system (tested).

Three defaults in the underlying library need overriding: macOS grants camera and microphone access when no handler is set, Windows SmartScreen is switched off, and sign-in popups do not inherit the account's profile ([wry source](https://static.crates.io/crates/wry/wry-0.58.2.crate), [Tauri source](https://static.crates.io/crates/tauri/tauri-2.13.1.crate)).

**One limit shapes the Figma work.** Hosted pages are native layers above your interface, and Tauri offers no control over stacking. Menus, dialogs and the command bar cannot float over a page inside the same window. Draw each as a docked area that shrinks the page, or as its own small window, and show one app at a time.

## Logins die at shutdown, so design the shutdown

The clearest root cause comes from a Ferdium fork in November 2026. Electron closed pages on quit without running their unload code, and Discord saves its login token only at that moment. The fix delays quitting, sends every page to a blank address, flushes storage and gives up after three seconds ([fork commit](https://github.com/LuggLD/ferdium-app/commit/a91bf5c)). Whether system engines share the fault is unknown. Build the same sequence for quit, update and sleep anyway.

Other causes need their own defences. WebKitGTK never writes cookies without an expiry date to disk ([WebKitGTK](https://webkitgtk.org/reference/webkitgtk/stable/method.CookieManager.set_persistent_storage.html)), and WebView2 probably drops them too (inference). An encrypted, opt-in snapshot restored at launch covers both. WebKit also clears a site's script-written storage after seven days without interaction ([WebKit](https://webkit.org/tracking-prevention/)), so warn Mac users about neglected apps. A single-instance lock matters because Chromium can start with an empty cookie jar when another process holds the database ([text/plain](https://textslashplain.com/2022/05/26/losing-your-cookies/)).

The basics held up on Linux. Tested: four isolated sessions stayed separate and survived a restart, and killing one page's process left the others running while a reload restored it. Windows differs: all accounts in one data folder share a browser process ([Microsoft](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/process-model)), so if that dies, rebuild every page.

Give each account its own profile under a random permanent ID, and let people share one, so Gmail and Calendar use a single login. Then design six states: live, muted, asleep, signed out, crashed and "count unknown". Ferdium users have asked for the signed-out state because a logged-out tab looks normal and keeps its stale badge ([issue 2567](https://github.com/ferdium/ferdium-app/issues/2567)).

**Google is the largest compatibility risk.** Its policy bars sign-in from embedded frameworks and forbids copying another browser's identity ([Google](https://developers.googleblog.com/2020/08/guidance-for-our-effort-to-block-less-secure-browser-and-apps.html)). Microsoft says Google has disabled authentication in WebView2 ([Microsoft](https://raw.githubusercontent.com/MicrosoftDocs/edge-developer/main/microsoft-edge/webview2/concepts/browser-features.md)), yet user reports conflict ([WebView2 issue 1647](https://github.com/MicrosoftEdge/WebView2Feedback/issues/1647)). Ferdium presents itself as Chrome ([source](https://raw.githubusercontent.com/ferdium/ferdium-app/develop/src/models/UserAgent.ts)). Do not copy that. Keep the engine's real identity, detect the refusal page and offer "Open in default browser".

## Three Akiflow ideas survive without a server

Akiflow costs $34 a month, or $19 billed yearly, with no free plan ([Akiflow](https://akiflow.com/pricing)). Most of its value sits in cloud integrations, but its interaction layer transfers well (inference).

The **command bar** switches apps, workspaces and actions. Open it with Cmd/Ctrl+T, because many hosted apps already use Cmd/Ctrl+K (inference). **Save for later** stores the page, account and selected text, following Akiflow's copy-then-shortcut capture, which needs no integration ([Akiflow help](https://product.akiflow.com/articles/6483573-command-bar)). **Quiet until** is one mechanism behind mute, snooze and focus sessions, always labelled with its reason and end time. Keep it small: Akiflow had dropped its own snooze by March 2025 ([changelog](https://product.akiflow.com/changelog/keyboard-shortcuts-update-and-new-ones)).

Arc offers a warning about extras. Only **5.52% of its daily users** regularly used more than one Space, and 0.4% used calendar previews ([Browser Company](https://browsercompany.substack.com/p/letter-to-arc-members-2025)). Workspaces stay because you need them, but hide their controls until a second one exists.

Sleep conflicts with notifications. WebView2 does not implement web push ([Microsoft](https://raw.githubusercontent.com/MicrosoftDocs/edge-developer/main/microsoft-edge/webview2/concepts/browser-features.md)), so an unloaded chat app goes silent. Keep sleep manual, and off by default for chat. On macOS even awake apps need a small injected script to raise notifications, because the library exposes no native hook (inference).

## Conclusion: the decisions to freeze

**Engine.** Tauri `=2.13.1` with the `unstable` feature, behind one small internal interface so Chromium can replace it later. Use Svelte 5 for the shell, SQLite for data and the system keychain for secrets (inference).

**Features.**

| v1 | v1.1 | Later or never |
|---|---|---|
| Any URL plus catalogue; multiple accounts; workspaces | Link peek | Meeting chip |
| Session protection; signed-out and crash states | Scheduled workspaces | Start-of-day page |
| Command bar; save for later; quiet until | Automatic sleep, opt-in | Ad blocking |
| Notifications; title-based unread counts; manual sleep | Per-service badge scripts; find and spellcheck, which need per-system code | Never: AI, two-way sync, full calendar, mandatory sign-up |
| Downloads, tray, shortcuts, settings export | Split view, if a prototype holds | |

**Reuse.** Apache-2.0 suits the repository because it can absorb everything in the first four rows, with notices kept.

| Source | Licence | Take |
|---|---|---|
| [Ferdium recipes](https://github.com/ferdium/ferdium-recipes) | MIT, except `buffer` (GPL) and `cliq`, `hey` (none stated) | Names, URLs and icons now, skipping those three; badge logic later; never the Discord script, which poses as Discord's own client |
| [Ferdium app](https://github.com/ferdium/ferdium-app) | Apache-2.0 | Sleep, wake and notification logic |
| [Orbly](https://github.com/fluffypony/orbly) | BSD-3 | Selected modules only: it isolates sessions on macOS alone and gives every website access to app commands |
| [Stride](https://github.com/bramuchile/stride) | MIT | Popup rules, not its fixed Chrome 124 identity |
| [Pake](https://github.com/tw93/Pake), [Bushido](https://github.com/visualstudioblyat/bushido) | GPL-3.0 | Ideas only |
| [Tentacle](https://github.com/asterd/tentacle) | No licence file | Nothing until clarified |

Point Messenger at facebook.com/messages, since Meta announced the closure of messenger.com for April 2026 ([TechCrunch](https://www.techcrunch.com/2026/02/19/meta-is-shutting-down-messengers-standalone-website/)).

**Release.** Back up the updater's signing key offline, because losing it ends updates for existing installs ([Tauri](https://v2.tauri.app/plugin/updater/)). Budget $99 a year for Apple notarization ([Tauri](https://v2.tauri.app/distribute/sign/macos/)), and apply to SignPath for free Windows signing after the first release ([SignPath](https://signpath.org/terms)).

**Do not promise** Google sign-in, lower memory than Electron, Linux calls, exact unread counts, alerts from sleeping apps, or Netflix and Spotify playback (unverified). Slack huddles work only in Chrome and Firefox ([Slack](https://slack.com/help/articles/115002037526-Minimum-requirements-for-using-Slack)). Mac passkeys need an Apple entitlement requested by an organisation account ([Apple](https://developer.apple.com/documentation/bundleresources/entitlements/com.apple.developer.web-browser.public-key-credential)).

**Week-one tests, on real Windows and Mac hardware.**

| Test | Pass | If it fails |
|---|---|---|
| Slack, Discord, WhatsApp and Teams through 50 quits, a forced kill and an update | No unexpected sign-outs | Add cookie restore; if still failing, choose Electron |
| Google login, and "Sign in with Google" inside Slack and Figma | Outcome recorded per system | Browser hand-off; label as best effort |
| Sign-in popups | Login lands in the right account | Fix before any other feature |
| 30 accounts open in one window | Stable and responsive | Cap live apps |
| Unread counts in page titles, and Mac notifications | Each launch service shows a count or a dot, and alerts arrive | Show "count unknown", never a false zero |
| Command bar while a hosted app has focus | Opens, then returns focus | Separate window or system shortcut |
| Slack on the oldest supported macOS, since Slack requires Safari 26 | Loads without a warning | Raise the minimum macOS |

The first row decides the project. Rust gives a small download, but users will judge whether they are still signed in on Monday. Design the signed-out, asleep and crashed states in Figma before the landing page, because they carry the reliability claim.

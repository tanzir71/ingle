# T046: Build the landing page

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T046 (build), phase 6 |
| Depends on | C5 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R20 |

**Create:** `tests/site.test.ts`, `site/index.html`, `site/style.css`

**Modify:** none

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T046`):

1. `pnpm exec vitest run tests/site.test.ts` -> exit 0, output contains `5 passed (5)`
<!-- END GENERATED SCOPE -->

## Goal

The landing page of the Figma page Landing exists as plain HTML and CSS.

## Context

Images, fonts and the mark are in `site/assets`. Figma: Landing / Desktop 1440 and Mobile 390.

## Contracts (do not modify)

None beyond the code in the steps.

## Current state

The files to create do not exist yet.

## Steps

1. Create `tests/site.test.ts` with exactly this content:

```ts
import { existsSync, readFileSync } from "node:fs";
import { expect, test } from "vitest";

const html = readFileSync("site/index.html", "utf8");
const css = readFileSync("site/style.css", "utf8");
const page = new DOMParser().parseFromString(html, "text/html");

test("every file the page names exists", () => {
  const names = [...page.querySelectorAll("img, link[href]")].map((e) => e.getAttribute("src") ?? e.getAttribute("href")!);
  const fonts = [...css.matchAll(/url\("([^"]+)"\)/g)].map((m) => m[1]);
  expect(names.length + fonts.length).toBeGreaterThan(8);
  for (const name of [...names, ...fonts]) expect(existsSync(`site/${name}`), name).toBe(true);
});

test("every link inside the page has a target", () => {
  for (const a of page.querySelectorAll<HTMLAnchorElement>('a[href^="#"]')) {
    expect(page.querySelector(a.getAttribute("href")!), a.getAttribute("href")!).not.toBeNull();
  }
});

test("images have sizes and an alt text", () => {
  for (const img of page.querySelectorAll("img")) {
    expect(img.hasAttribute("alt") && img.hasAttribute("width") && img.hasAttribute("height"), img.outerHTML).toBe(true);
  }
});

test("one headline, and the words of the design", () => {
  expect([...page.querySelectorAll("h1")].map((h) => h.textContent)).toEqual(["A browser for the apps you never close"]);
  expect([...page.querySelectorAll("h2")].map((h) => h.textContent)).toEqual([
    "Still signed in on Monday", "One workspace open, the rest in view", "One field to go anywhere",
    "What Ingle will not promise", "Open source, all of it",
  ]);
});

test("loads nothing from other servers", () => {
  expect(/(src|href)="https?:[^"]+\.(css|js|woff2?|png|svg)"/.test(html)).toBe(false);
  expect(page.querySelector("script")).toBeNull();
  expect(css.includes("http")).toBe(false);
});
```

2. Create `site/index.html` with exactly this content:

```html
<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Ingle, a browser for the apps you never close</title>
  <meta name="description" content="Ingle keeps chat, mail and any other web app in one window, sorted into workspaces, each with its own sign-in. Free and open source, for Windows, macOS and Linux.">
  <meta property="og:title" content="Ingle">
  <meta property="og:description" content="A browser for the apps you never close. Free and open source.">
  <meta property="og:image" content="assets/window.png">
  <link rel="icon" href="assets/mark.svg" type="image/svg+xml">
  <link rel="stylesheet" href="style.css">
</head>
<body>
  <header class="nav">
    <a class="brand" href="#top"><img src="assets/mark.svg" alt="" width="26" height="26">Ingle</a>
    <nav aria-label="Page">
      <a href="#sign-ins">Sign-ins</a>
      <a href="#workspaces">Workspaces</a>
      <a href="#limits">Limits</a>
      <a href="#source">Source</a>
    </nav>
    <a class="button line" href="https://github.com/tanzir71/ingle/releases">Download</a>
  </header>

  <main id="top">
    <section class="hero">
      <h1>A browser for the apps you never close</h1>
      <p class="lead">Ingle keeps chat, mail and any other web app in one window, sorted into workspaces. Every app has its own sign-in, and it is still there after a restart.</p>
      <div class="buttons">
        <a class="button solid" href="https://github.com/tanzir71/ingle/releases"><span class="wide">Download for Windows</span><span class="narrow">See downloads</span></a>
        <a class="button line" href="https://github.com/tanzir71/ingle">Read the source</a>
      </div>
      <p class="mono">Also for macOS 14 or later, and Linux. Free, Apache-2.0.</p>
      <div class="shot window"><img src="assets/window.png" width="1280" height="800" alt="Ingle with a chat app open. The sidebar lists apps in the workspace Work, with unread counts, and two closed workspaces below."></div>
    </section>

    <section class="band" id="sign-ins">
      <div class="split">
        <div>
          <h2>Still signed in on Monday</h2>
          <p class="lead">Being signed out again and again is a long-running complaint about apps like this one. So Ingle is built around the moment you close it.</p>
        </div>
        <div class="stage"><img src="assets/closing.png" width="360" height="138" alt="A small window: Closing your apps. Saving sign-ins. 4 of 6 done."></div>
      </div>
      <div class="facts">
        <div><h3>Two accounts never mix</h3><p>Every app gets its own profile, so two Slacks or three Gmails stay apart. Share one on purpose when you want to.</p></div>
        <div><h3>Apps get time to close</h3><p>Some sites save your sign-in only as they shut. Ingle closes each one first and waits up to three seconds.</p></div>
        <div><h3>Forgetful sites are covered</h3><p>Some sites sign you out when the window closes. Ingle can keep that sign-in, encrypted on your own computer.</p></div>
      </div>
    </section>

    <section class="light" id="workspaces">
      <h2>One workspace open, the rest in view</h2>
      <p class="lead">Open a workspace and the others fold to a single line that still shows what is waiting. Each app says how it is doing, in a word.</p>
      <div class="states">
        <img class="sidebar" src="assets/sidebar.png" width="256" height="348" alt="" loading="lazy">
        <dl>
          <div><dt><i class="sky">S</i><b>Slack</b><span class="count">4</span></dt><dd>Four things are waiting for you.</dd></div>
          <div><dt><i class="stone">L</i><b>Linear</b><span class="dot"></span></dt><dd>Something is new, but the app does not say how much. Ingle will not guess a number.</dd></div>
          <div><dt><i class="sand">N</i>Notion<span>quiet</span></dt><dd>Sounds and pop-ups are off until the time you picked.</dd></div>
          <div class="dim"><dt><i class="sage">F</i>Figma<span>asleep</span></dt><dd>Closed to free memory. One click brings back the same page.</dd></div>
          <div><dt><i class="sky">O</i>Ops board<span class="alert">sign in</span></dt><dd>The site signed you out. You find out now, not when a customer asks.</dd></div>
          <div class="dim"><dt><i class="stone">L</i>Linear<span class="alert">stopped</span></dt><dd>The page crashed. The other apps did not notice.</dd></div>
        </dl>
      </div>
    </section>

    <section class="field">
      <h2>One field to go anywhere</h2>
      <p class="lead">Press Ctrl T and type an app, a workspace, a page you saved or any address. The page slides down to make room, so nothing ever covers your work.</p>
      <div class="shot command"><img src="assets/command.png" width="1280" height="420" loading="lazy" alt="The address field with the letter n typed, and four results below it: Notion, Night market, Notes from supplier call, Linear."></div>
    </section>

    <section class="light pair">
      <div>
        <div class="stage tall"><img src="assets/later.png" width="296" height="428" loading="lazy" alt="The Later panel: the current page with the choices This evening, Tomorrow, Monday and No date."></div>
        <h3 class="big">Save it, with a time attached</h3>
        <p>Keep the page you are on and say when it should come back. It returns in the same app, under the same sign-in.</p>
      </div>
      <div>
        <div class="stage tall"><img src="assets/quiet.png" width="296" height="428" loading="lazy" alt="The Quiet panel: choose who is quiet and for how long."></div>
        <h3 class="big">Quiet, and for how long</h3>
        <p>Silence one app, a workspace or everything. The sidebar shows what is quiet, and it ends by itself.</p>
      </div>
    </section>

    <section id="limits">
      <h2>What Ingle will not promise</h2>
      <dl class="limits">
        <div><dt>Google may refuse the sign-in</dt><dd>Google blocks some apps that show web pages. Ingle says so when it happens and opens Gmail in your normal browser. It does not pretend to be Chrome.</dd></div>
        <div><dt>No calls on Linux</dt><dd>The web engine we tested on Ubuntu 24.04 has no call support. Join calls from your normal browser there.</dd></div>
        <div><dt>Sleeping apps are silent</dt><dd>An app you put to sleep cannot alert you until you wake it. Nothing goes to sleep on its own.</dd></div>
        <div><dt>Web apps still use memory</dt><dd>Most of it belongs to the apps themselves. Putting the ones you are not using to sleep is what gives it back.</dd></div>
      </dl>
    </section>

    <section class="light split source" id="source">
      <div>
        <h2>Open source, all of it</h2>
        <p>Rust and Tauri run the window. Your system’s own web engine shows the pages, so the download stays small. The service list builds on the recipes of the Ferdium community.</p>
        <a class="button line" href="https://github.com/tanzir71/ingle">Read the source</a>
      </div>
      <pre tabindex="0"><code>git clone https://github.com/tanzir71/ingle
pnpm install
pnpm tauri dev</code></pre>
    </section>
  </main>

  <footer>
    <p>Made by Tanzir Rahman, <a href="https://tanziro.com">tanziro.com</a>. Service names belong to their owners.</p>
    <a href="https://github.com/tanzir71/ingle">GitHub</a>
    <a href="https://github.com/tanzir71/ingle/blob/main/LICENSE">Licence</a>
    <a href="https://github.com/tanzir71/ingle/blob/main/SECURITY.md">Security</a>
  </footer>
</body>
</html>
```

3. Create `site/style.css` with exactly this content:

```css
@font-face { font-family: "Schibsted Grotesk"; src: url("assets/schibsted-grotesk-latin-wght-normal.woff2") format("woff2"); font-weight: 400 900; font-display: swap; }
@font-face { font-family: "Spline Sans Mono"; src: url("assets/spline-sans-mono-latin-400-normal.woff2") format("woff2"); font-display: swap; }
:root {
  --ground: #e9ecea; --surface: #fff; --hover: #dde2df; --line: #d0d7d3; --ink: #16201c; --ink-2: #56625d; --ink-3: #7c8782;
  --lamp: #ffc52e; --alert: #a8321a;
  --side: max(20px, min(80px, 5.5vw)); --gap: clamp(72px, 7.8vw, 112px);
}
* { box-sizing: border-box; }
html { scroll-behavior: smooth; }
body { margin: 0; background: var(--ground); color: var(--ink); font: 400 16px/25px "Schibsted Grotesk", system-ui, sans-serif; overflow-x: hidden; }
img { display: block; max-width: 100%; height: auto; }
a { color: inherit; }
:focus-visible { outline: 2px solid currentColor; outline-offset: 3px; border-radius: 4px; }
h1, h2, h3, p, dl, dd, pre { margin: 0; }
h1 { font-weight: 600; font-size: clamp(42px, 5.3vw, 76px); line-height: 1.03; letter-spacing: -0.035em; max-width: 12.5em; text-wrap: balance; }
h2 { font-weight: 600; font-size: clamp(27px, 2.5vw, 36px); line-height: 1.17; letter-spacing: -0.02em; }
h3 { font-weight: 500; font-size: 16px; line-height: 25px; }
h3.big { font-weight: 600; font-size: 27px; line-height: 33px; letter-spacing: -0.02em; margin-top: 28px; }
p, dd { color: var(--ink-2); }
.lead { font-size: clamp(16px, 1.32vw, 19px); line-height: 1.58; letter-spacing: -0.005em; max-width: 640px; margin-top: 16px; }
.mono { font: 400 12px/16px "Spline Sans Mono", monospace; }

.nav { display: flex; align-items: center; gap: 32px; height: 72px; padding: 0 var(--side); }
.brand { display: flex; align-items: center; gap: 10px; font-weight: 500; text-decoration: none; margin-right: auto; }
.nav nav { display: flex; gap: 32px; }
.nav nav a, footer a { color: var(--ink-2); text-decoration: none; }
.nav nav a:hover, footer a:hover { color: var(--ink); text-decoration: underline; text-underline-offset: 4px; }
.button { display: inline-flex; align-items: center; justify-content: center; height: 42px; padding: 0 18px; border-radius: 8px; font-weight: 500; text-decoration: none; white-space: nowrap; }
.solid { background: var(--ink); color: var(--surface); }
.solid:hover { background: #2b3833; }
.line { box-shadow: inset 0 0 0 1px var(--ink-3); }
.line:hover { box-shadow: inset 0 0 0 1px var(--ink); }
.buttons { display: flex; gap: 12px; margin: 32px 0 16px; }
.narrow { display: none; }

section { padding: var(--gap) var(--side); scroll-margin-top: 0; }
.light { background: var(--surface); }
.hero { padding-top: clamp(40px, 5vw, 72px); padding-bottom: 96px; }
.hero .lead { max-width: 620px; margin-top: 24px; }
.shot { overflow: hidden; }
.shot img { max-width: none; width: 100%; }
.window { margin-top: 64px; }

.band { background: var(--ink); color: var(--surface); }
.band p { color: rgb(255 255 255 / 0.78); }
.split { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 560px); gap: 64px; align-items: center; }
.stage { display: flex; justify-content: center; align-items: center; min-height: 240px; padding: 20px; border-radius: 12px; background: var(--ground); }
.stage.tall { height: 456px; padding: 28px 20px 0; align-items: flex-start; overflow: hidden; }
.facts { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 48px; margin-top: 72px; }

.states { display: grid; grid-template-columns: 256px minmax(0, 1fr); gap: 80px; margin-top: 56px; align-items: start; }
.states dl > div { display: grid; grid-template-columns: 192px minmax(0, 1fr); gap: 40px; align-items: center; padding: 13px 0; border-top: 1px solid var(--line); }
.states dt { display: flex; align-items: center; gap: 8px; padding: 0 8px 0 4px; font-size: 13px; line-height: 18px; }
.states dt b { font-weight: 500; }
.states dt i { width: 20px; height: 20px; border-radius: 5px; display: grid; place-items: center; font: 600 11px/1 "Schibsted Grotesk", sans-serif; }
.states dt span { margin-left: auto; font-size: 12px; color: var(--ink-2); }
.states dt .count { min-width: 18px; padding: 0 5px; border-radius: 8px; background: var(--lamp); color: var(--ink); font: 400 11px/16px "Spline Sans Mono", monospace; text-align: center; }
.states dt .dot { width: 8px; height: 8px; border-radius: 50%; background: var(--lamp); }
.states dt .alert { color: var(--alert); }
.dim dt i { opacity: 0.45; }
.sky { background: #c6d9e9; } .stone { background: #cdd4d1; } .sand { background: #e9ddb9; } .sage { background: #cbddcf; }

.field { padding-bottom: 0; }
.command { margin-top: 56px; }
.pair { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 48px; }
.pair p { max-width: 520px; margin-top: 8px; }
.limits { margin-top: 40px; }
.limits > div { display: grid; grid-template-columns: 360px minmax(0, 1fr); gap: 48px; padding: 20px 0; border-top: 1px solid var(--line); }
.limits dt { font-weight: 500; }
.source p { max-width: 520px; margin: 16px 0 28px; }
pre { background: var(--ink); color: var(--surface); border-radius: 12px; padding: 28px 24px; overflow-x: auto; font: 400 12px/22px "Spline Sans Mono", monospace; }
pre code { font: inherit; }
footer { display: flex; gap: 32px; padding: 28px var(--side) 40px; background: var(--surface); border-top: 1px solid var(--line); font-size: 13px; line-height: 18px; }
footer p { margin-right: auto; }

@media (max-width: 1000px) {
  .split, .pair { grid-template-columns: minmax(0, 1fr); gap: 36px; }
  .facts { grid-template-columns: minmax(0, 1fr); gap: 32px; margin-top: 40px; }
  .states { grid-template-columns: minmax(0, 1fr); margin-top: 36px; }
  .states .sidebar { display: none; }
  .limits > div { grid-template-columns: minmax(0, 1fr); gap: 4px; padding: 16px 0; }
}
@media (max-width: 720px) {
  .nav { height: 64px; }
  .nav nav, .wide { display: none; }
  .narrow { display: inline; }
  .buttons { flex-direction: column; }
  .button { height: 44px; }
  .hero { padding-bottom: 0; }
  .hero .lead { margin-top: 16px; }
  .shot { margin-right: calc(-1 * var(--side)); margin-top: 40px; }
  .window img { width: 1280px; }
  .window { height: 540px; }
  .command { height: 320px; }
  .command img { width: 1280px; margin: -32px 0 0 -290px; }
  .states dl > div { grid-template-columns: minmax(0, 1fr); gap: 4px; }
  .states dd { padding-left: 32px; }
  .source .button { width: 100%; }
  footer { flex-wrap: wrap; gap: 12px 20px; padding-top: 24px; }
  footer p { width: 100%; }
}
@media (prefers-reduced-motion: reduce) { html { scroll-behavior: auto; } }
```


## Acceptance criteria

- THE SYSTEM SHALL hold this rule: every file the page names exists. (test: "every file the page names exists")
- THE SYSTEM SHALL hold this rule: every link inside the page has a target. (test: "every link inside the page has a target")
- THE SYSTEM SHALL hold this rule: images have sizes and an alt text. (test: "images have sizes and an alt text")
- THE SYSTEM SHALL hold this rule: one headline, and the words of the design. (test: "one headline, and the words of the design")
- THE SYSTEM SHALL hold this rule: loads nothing from other servers. (test: "loads nothing from other servers")

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T046`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T046`

The last line must be `GATE PASS T046`. If it is `GATE FAIL T046 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T046 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not add scripts, analytics, web fonts from other servers, or claims that are not in the text.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T046`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T046: Build the landing page
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```

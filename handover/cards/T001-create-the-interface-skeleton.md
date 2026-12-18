# T001: Create the interface skeleton

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T001 (skeleton), phase 1 |
| Depends on | none |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |

**Create:** `package.json`, `tsconfig.json`, `vite.config.ts`, `svelte.config.js`, `index.html`, `src/main.ts`, `src/App.svelte`, `tests/skeleton.test.ts`

**Modify:** none

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T001`):

1. `pnpm install --frozen-lockfile` -> exit 0
2. `pnpm check` -> exit 0, output contains `0 ERRORS 0 WARNINGS`
3. `pnpm exec vitest run tests/skeleton.test.ts` -> exit 0, output contains `1 passed (1)`
4. `pnpm build` -> exit 0, output contains `built in`
<!-- END GENERATED SCOPE -->

## Goal

The interface installs from the lock file, type-checks, builds and passes one test while showing only the word Ingle.

## Context

First card. `pnpm-lock.yaml`, `src/ui.css`, `src/assets/icons.ts` and `src/contracts/ipc.ts` already exist. T002 adds the Rust side.

## Contracts (do not modify)

None beyond the code in the steps.

## Current state

The files to create do not exist yet.

## Steps

1. Create `package.json` with exactly this content:

```json
{
  "name": "ingle",
  "private": true,
  "version": "0.1.0",
  "type": "module",
  "license": "Apache-2.0",
  "packageManager": "pnpm@10.28.0",
  "scripts": {
    "dev": "vite",
    "build": "vite build",
    "check": "svelte-check --tsconfig ./tsconfig.json --fail-on-warnings",
    "test": "vitest run",
    "tauri": "tauri",
    "smoke": "node scripts/smoke.mjs"
  },
  "dependencies": {
    "@fontsource-variable/schibsted-grotesk": "5.3.1",
    "@fontsource/spline-sans-mono": "5.3.1",
    "@tauri-apps/api": "2.13.0",
    "@tauri-apps/plugin-dialog": "2.9.0"
  },
  "devDependencies": {
    "@sveltejs/vite-plugin-svelte": "7.3.3",
    "@tauri-apps/cli": "2.13.1",
    "@testing-library/svelte": "5.4.2",
    "@testing-library/user-event": "14.6.15",
    "@types/node": "24.10.1",
    "jsdom": "31.3.0",
    "svelte": "5.61.1",
    "svelte-check": "4.8.1",
    "typescript": "6.0.3",
    "vite": "8.4.4",
    "vitest": "5.1.2"
  },
  "pnpm": { "onlyBuiltDependencies": ["esbuild"] }
}
```

2. Create `tsconfig.json` with exactly this content:

```json
{
  "compilerOptions": {
    "target": "ES2022",
    "module": "ESNext",
    "moduleResolution": "bundler",
    "lib": ["ES2023", "DOM", "DOM.Iterable"],
    "types": ["svelte", "vite/client", "node"],
    "strict": true,
    "noUnusedLocals": true,
    "noUnusedParameters": true,
    "verbatimModuleSyntax": true,
    "resolveJsonModule": true,
    "skipLibCheck": true,
    "noEmit": true
  },
  "include": ["src/**/*.ts", "src/**/*.svelte", "tests/**/*.ts", "vite.config.ts"]
}
```

3. Create `vite.config.ts` with exactly this content:

```ts
import { svelte } from "@sveltejs/vite-plugin-svelte";
import { svelteTesting } from "@testing-library/svelte/vite";
import { defineConfig } from "vitest/config";

export default defineConfig({
  plugins: [svelte(), svelteTesting()],
  clearScreen: false,
  server: { port: 1420, strictPort: true },
  build: { target: "es2022" },
  test: { environment: "jsdom", include: ["tests/**/*.test.ts"] },
});
```

4. Create `svelte.config.js` with exactly this content:

```js
import { vitePreprocess } from "@sveltejs/vite-plugin-svelte";

export default { preprocess: vitePreprocess() };
```

5. Create `index.html` with exactly this content:

```html
<!doctype html>
<html lang="en">
  <head>
    <meta charset="UTF-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1.0" />
    <title>Ingle</title>
  </head>
  <body>
    <div id="app"></div>
    <script type="module" src="/src/main.ts"></script>
  </body>
</html>
```

6. Create `src/main.ts` with exactly this content:

```ts
import { mount } from "svelte";
import App from "./App.svelte";
import "./ui.css";

mount(App, { target: document.getElementById("app")! });
```

7. Create `src/App.svelte` with exactly this content:

```svelte
<script lang="ts">
  const name = "Ingle";
</script>

<main class="page"><h1>{name}</h1></main>
```

8. Create `tests/skeleton.test.ts` with exactly this content:

```ts
import { render, screen } from "@testing-library/svelte";
import { expect, test } from "vitest";
import App from "../src/App.svelte";

test("the interface starts", () => {
  render(App);
  expect(document.body.innerHTML).not.toBe("");
  expect(screen).toBeTruthy();
});
```

9. Run `pnpm install --frozen-lockfile`.

## Acceptance criteria

- WHEN `pnpm install --frozen-lockfile` runs THE SYSTEM SHALL install without changing `pnpm-lock.yaml`. (verify-1)
- WHEN the interface is rendered THE SYSTEM SHALL start. (test: "the interface starts")
- WHEN `pnpm build` runs THE SYSTEM SHALL write `dist/index.html`. (verify-4)

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T001`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T001`

The last line must be `GATE PASS T001`. If it is `GATE FAIL T001 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T001 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not run `pnpm add`, `pnpm update` or `npm install`.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T001`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T001: Create the interface skeleton
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```

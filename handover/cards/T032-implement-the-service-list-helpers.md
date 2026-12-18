# T032: Implement the service list helpers

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T032 (build), phase 5 |
| Depends on | T031 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R1 |

**Create:** `src/lib/catalog.ts`, `tests/catalog.test.ts`

**Modify:** none

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T032`):

1. `pnpm exec vitest run tests/catalog.test.ts` -> exit 0, output contains `4 passed (4)`
2. `pnpm check` -> exit 0, output contains `0 ERRORS 0 WARNINGS`
<!-- END GENERATED SCOPE -->

## Goal

The interface can search the services, recognise addresses and colour the tiles.

## Context

Reads `crates/core/catalog.json`, the same file as the core.

## Contracts (do not modify)

None beyond the code in the steps.

## Current state

The files to create do not exist yet.

## Steps

1. Create `tests/catalog.test.ts` with exactly this content:

```ts
import { expect, test } from "vitest";
import { findServices, groups, letterOf, looksLikeAddress, services, tintOf } from "../src/lib/catalog";

test("every service belongs to a known group", () => {
  expect(services).toHaveLength(58);
  for (const s of services) expect(groups).toContain(s.group);
});

test("finds services by part of the name", () => {
  expect(findServices("goo").map((s) => s.id)).toEqual([
    "google-chat", "google-voice", "google-calendar", "google-drive", "google-keep", "google-meet",
  ]);
  expect(findServices("  ")).toHaveLength(58);
  expect(findServices("zzz")).toEqual([]);
});

test("tells addresses from words", () => {
  for (const yes of ["a.com", "https://x.io/y", "localhost:3000", " app.slack.com "]) expect(looksLikeAddress(yes), yes).toBe(true);
  for (const no of ["", "slack", "two words.com", "end.", ".com"]) expect(looksLikeAddress(no), no).toBe(false);
});

test("tiles have a steady colour and letter", () => {
  expect(tintOf("gmail", "Anything")).toBe("clay");
  expect(tintOf(null, "Ops board")).toBe(tintOf(null, "Ops board"));
  expect([letterOf("slack"), letterOf(" élan"), letterOf("")]).toEqual(["S", "É", "?"]);
});
```

2. Then do these steps:

   1. Create `src/lib/catalog.ts`. Start with `import list from "../../crates/core/catalog.json";`.
   2. Export these items exactly:

   ```ts
   export type Tint = "sage" | "sky" | "clay" | "lilac" | "sand" | "stone";
   export interface Service { id: string; name: string; url: string; group: string; tint: Tint }

   export const services = list as Service[];
   export const groups = ["Chat", "Mail and calendar", "Work", "More"];
   const TINTS: Tint[] = ["sage", "sky", "clay", "lilac", "sand", "stone"];
   ```

   3. `export function findServices(text: string): Service[]`: trim and lower-case the text. Return every service whose lower-case name contains it, in list order. An empty text returns all.
   4. `export function looksLikeAddress(text: string): boolean`: trim. False when it is empty or contains white space. True when it matches `/^(https?:\/\/)?localhost(:\d+)?(\/|$)/` or `/[^.]\.[^.]/`. Otherwise false.
   5. `export function tintOf(service: string | null, name: string): Tint`: the `tint` of the service with this id. Without one, add up the code points of `name` and return `TINTS[sum % TINTS.length]`.
   6. `export function letterOf(name: string): string`: the first character of the trimmed name in upper case, or `?` for an empty name. Use `[...name.trim()][0]`, so letters outside the basic range stay whole.

## Acceptance criteria

- THE SYSTEM SHALL hold this rule: every service belongs to a known group. (test: "every service belongs to a known group")
- THE SYSTEM SHALL hold this rule: finds services by part of the name. (test: "finds services by part of the name")
- THE SYSTEM SHALL hold this rule: tells addresses from words. (test: "tells addresses from words")
- THE SYSTEM SHALL hold this rule: tiles have a steady colour and letter. (test: "tiles have a steady colour and letter")

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T032`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T032`

The last line must be `GATE PASS T032`. If it is `GATE FAIL T032 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T032 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not add a package for dates, search or menus.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T032`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T032: Implement the service list helpers
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```

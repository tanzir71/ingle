# T033: Implement words and times

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T033 (build), phase 5 |
| Depends on | T032 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R7, R12, R13 |

**Create:** `src/lib/words.ts`, `tests/words.test.ts`

**Modify:** none

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T033`):

1. `pnpm exec vitest run tests/words.test.ts` -> exit 0, output contains `5 passed (5)`
2. `pnpm check` -> exit 0, output contains `0 ERRORS 0 WARNINGS`
<!-- END GENERATED SCOPE -->

## Goal

States, due dates and choices read naturally.

## Context

All times are local time. Rust only knows milliseconds.

## Contracts (do not modify)

None beyond the code in the steps.

## Current state

The files to create do not exist yet.

## Steps

1. Create `tests/words.test.ts` with exactly this content:

```ts
import { expect, test } from "vitest";
import { clock, dueWord, hostOf, laterOptions, quietOptions, stateWord } from "../src/lib/words";

const at = (y: number, m: number, d: number, h = 0, min = 0) => new Date(y, m - 1, d, h, min).getTime();
const friday = at(2026, 12, 18, 9, 45);

test("one word per state", () => {
  expect(stateWord({ kind: "signIn" })).toBe("sign in");
  expect(stateWord({ kind: "asleep" })).toBe("asleep");
  expect(stateWord({ kind: "quiet" })).toBe("quiet");
  expect(stateWord({ kind: "stopped" })).toBe("stopped");
  expect(stateWord({ kind: "count", value: 3 })).toBeNull();
  expect(stateWord({ kind: "live" })).toBeNull();
});

test("due dates read naturally", () => {
  expect(clock(at(2026, 12, 18, 9, 5))).toBe("9:05");
  expect(dueWord(at(2026, 12, 18, 16), friday)).toBe("16:00");
  expect(dueWord(at(2026, 12, 19, 9), friday)).toBe("Tomorrow");
  expect(dueWord(at(2026, 12, 21, 9), friday)).toBe("Monday");
  expect(dueWord(at(2027, 1, 3, 9), friday)).toBe("3 Jan");
});

test("later options follow the clock", () => {
  expect(laterOptions(friday).map((o) => [o.label, o.at])).toEqual([
    ["This evening", at(2026, 12, 18, 18)],
    ["Tomorrow", at(2026, 12, 19, 9)],
    ["Monday", at(2026, 12, 21, 9)],
    ["No date", null],
  ]);
  expect(laterOptions(at(2026, 12, 18, 17, 30)).map((o) => o.label)).toEqual(["Tomorrow", "Monday", "No date"]);
  expect(laterOptions(at(2026, 12, 20, 10)).map((o) => o.label)).toEqual(["This evening", "Tomorrow", "No date"]);
  expect(laterOptions(at(2026, 12, 21, 10))[2].at).toBe(at(2026, 12, 28, 9));
});

test("quiet options end when they say", () => {
  expect(quietOptions(friday).map((o) => [o.label, o.detail, o.at])).toEqual([
    ["30 minutes", "until 10:15", at(2026, 12, 18, 10, 15)],
    ["1 hour", "until 10:45", at(2026, 12, 18, 10, 45)],
    ["Until tomorrow", "9:00", at(2026, 12, 19, 9)],
    ["Until I turn it off", "", null],
  ]);
});

test("hosts", () => {
  expect(hostOf("https://app.slack.com/x")).toBe("app.slack.com");
  expect(hostOf(null)).toBe("");
});
```

2. Then do these steps:

   1. Create `src/lib/words.ts`. Import the types `Ms` and `Status` from `"../contracts/ipc"` with `import type`.
   2. `export function stateWord(status: Status): string | null`: `quiet` gives `"quiet"`, `asleep` gives `"asleep"`, `signIn` gives `"sign in"`, `stopped` gives `"stopped"`. `live`, `dot` and `count` give `null`.
   3. `export function clock(ms: Ms): string`: local time, 24 hours, no leading zero for the hour, two digits for the minutes: `9:05`, `16:00`.
   4. `export function dueWord(due: Ms, now: Ms): string`: count whole calendar days between the two local dates (compare midnight with midnight and round). 0 or less: `clock(due)`. 1: `"Tomorrow"`. 2 to 6: the weekday, `toLocaleDateString("en-GB", { weekday: "long" })`. More: `toLocaleDateString("en-GB", { day: "numeric", month: "short" })`.
   5. Add `export interface When { label: string; detail: string; at: Ms | null }`.
   6. `export function laterOptions(now: Ms): When[]`, in this order. Build dates with `new Date(year, month, day + n, hour)` in local time:
      - `This evening`, detail `18:00`, today 18:00. Leave it out when the local time is 17:30 or later.
      - `Tomorrow`, detail `9:00`, tomorrow 9:00.
      - `Monday`, detail `9:00`, the next Monday after today at 9:00. On a Monday this is 7 days later. Leave it out on a Sunday, because it equals tomorrow.
      - `No date`, detail is an empty string, `at: null`.
   7. `export function quietOptions(now: Ms): When[]`, in this order:
      - `30 minutes`, detail `until ` + `clock(end)`, now + 30 minutes.
      - `1 hour`, detail `until ` + `clock(end)`, now + 60 minutes.
      - `Until tomorrow`, detail `9:00`, tomorrow 9:00.
      - `Until I turn it off`, detail is an empty string, `at: null`.
   8. `export function hostOf(url: string | null): string`: the `host` of the address, or an empty string when it is null or cannot be parsed.

## Acceptance criteria

- THE SYSTEM SHALL hold this rule: one word per state. (test: "one word per state")
- THE SYSTEM SHALL hold this rule: due dates read naturally. (test: "due dates read naturally")
- THE SYSTEM SHALL hold this rule: later options follow the clock. (test: "later options follow the clock")
- THE SYSTEM SHALL hold this rule: quiet options end when they say. (test: "quiet options end when they say")
- THE SYSTEM SHALL hold this rule: hosts. (test: "hosts")

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T033`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T033`

The last line must be `GATE PASS T033`. If it is `GATE FAIL T033 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T033 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not add a package for dates, search or menus.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T033`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T033: Implement words and times
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```

# T004: Implement reading unread marks from titles

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T004 (build), phase 2 |
| Depends on | T003 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R7 |

**Create:** `crates/core/tests/badge.rs`

**Modify:** `crates/core/src/badge.rs`

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T004`):

1. `cargo test --locked -p ingle-core --test badge` -> exit 0, output contains `test result: ok. 4 passed`
<!-- END GENERATED SCOPE -->

## Goal

A page title such as `(3) WhatsApp` gives the mark `Count(3)`.

## Context

The director uses this for every title change. Gmail puts its number in the middle of the title, hence `anywhere`.

## Contracts (do not modify)

None beyond the code in the steps.

## Current state

`crates/core/src/badge.rs` holds only its first doc comment line.

## Steps

First create the test, then write the code.

1. Create `crates/core/tests/badge.rs` with exactly this content:

```rust
use ingle_core::badge::{read_title, Mark};

#[test]
fn reads_a_count_at_the_start() {
    assert_eq!(read_title("(3) WhatsApp", false), Mark::Count(3));
    assert_eq!(read_title("  (99+) Chat", false), Mark::Count(99));
}

#[test]
fn ignores_a_count_elsewhere_unless_asked() {
    let gmail = "Inbox (12) - me@example.com - Gmail";
    assert_eq!(read_title(gmail, false), Mark::Nothing);
    assert_eq!(read_title(gmail, true), Mark::Count(12));
    assert_eq!(read_title("Plan (draft) (7)", true), Mark::Count(7));
}

#[test]
fn does_not_take_years_or_zero_for_counts() {
    assert_eq!(read_title("(2024) Report", false), Mark::Nothing);
    assert_eq!(read_title("(0) Inbox", false), Mark::Nothing);
    assert_eq!(read_title("() x", true), Mark::Nothing);
}

#[test]
fn reads_a_dot() {
    assert_eq!(read_title("• Discord | general", false), Mark::Dot);
    assert_eq!(read_title("* general - Acme - Slack", false), Mark::Dot);
    assert_eq!(read_title("! general - Acme - Slack", false), Mark::Dot);
    assert_eq!(read_title("*bold* text", false), Mark::Nothing);
    assert_eq!(read_title("", false), Mark::Nothing);
}
```

2. Then do these steps in `crates/core/src/badge.rs`:

   1. Replace the content of `crates/core/src/badge.rs`. Keep the first line `//! Reads an unread mark from a page title.`
   2. Add this type exactly:

   ```rust
   #[derive(Debug, Clone, Copy, PartialEq, Eq)]
   pub enum Mark {
       Nothing,
       Dot,
       Count(u32),
   }
   ```

   3. Write a private `fn count_at_start(text: &str) -> Option<u32>`:
      - The text must start with `(`. Take what stands before the next `)`. With no `)`, return `None`.
      - Remove one `+` at the end of that part. What is left must be one or more ASCII digits, otherwise return `None`.
      - Parse it as `u32`. Return it only if it is from 1 to 999. So `(0)` and `(2024)` give `None`, and `(99+)` gives 99.
   4. Write `pub fn read_title(title: &str, anywhere: bool) -> Mark`:
      - Remove white space at the start of the title.
      - If `count_at_start` gives `n`, return `Mark::Count(n)`.
      - If `anywhere` is true, try `count_at_start` at every `(` in the text, from left to right, and return the first count found.
      - If the first character is `•` or `●`, return `Mark::Dot`.
      - If the first character is `*` or `!` and the second character is a space, return `Mark::Dot`.
      - Otherwise return `Mark::Nothing`.

## Acceptance criteria

- THE SYSTEM SHALL hold this rule: reads a count at the start. (test: "reads_a_count_at_the_start")
- THE SYSTEM SHALL hold this rule: ignores a count elsewhere unless asked. (test: "ignores_a_count_elsewhere_unless_asked")
- THE SYSTEM SHALL hold this rule: does not take years or zero for counts. (test: "does_not_take_years_or_zero_for_counts")
- THE SYSTEM SHALL hold this rule: reads a dot. (test: "reads_a_dot")

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T004`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T004`

The last line must be `GATE PASS T004`. If it is `GATE FAIL T004 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T004 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not touch any other file in `crates/core/src/`.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T004`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T004: Implement reading unread marks from titles
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```

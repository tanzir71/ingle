# T010: Implement parsing of page reports

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T010 (build), phase 2 |
| Depends on | T009 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R7, R16 |

**Create:** `crates/core/tests/report.rs`

**Modify:** `crates/core/src/report.rs`

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T010`):

1. `cargo test --locked -p ingle-core --test report` -> exit 0, output contains `test result: ok. 4 passed`
<!-- END GENERATED SCOPE -->

## Goal

Any text a page sends becomes a small clean report.

## Context

The page script of T025 collects notifications and badge numbers. A hostile page can send anything.

## Contracts (do not modify)

From `crates/core/src/badge.rs` (T004):

```rust
pub enum Mark { Nothing, Dot, Count(u32) }
```

## Current state

`crates/core/src/report.rs` holds only its first doc comment line.

## Steps

First create the test, then write the code.

1. Create `crates/core/tests/report.rs` with exactly this content:

```rust
use ingle_core::badge::Mark;
use ingle_core::report::{parse, Report, MAX_BODY, MAX_NOTES, MAX_TITLE};

#[test]
fn reads_badge_and_notes() {
    let r = parse(r#"{"badge":4,"notes":[{"title":"Mira","body":"Hello"}]}"#);
    assert_eq!(r.badge, Some(Mark::Count(4)));
    assert_eq!((r.notes[0].title.as_str(), r.notes[0].body.as_str()), ("Mira", "Hello"));
    assert_eq!(parse(r#"{"badge":0}"#).badge, Some(Mark::Nothing));
    assert_eq!(parse(r#"{"badge":"dot"}"#).badge, Some(Mark::Dot));
    assert_eq!(parse(r#"{"badge":null}"#).badge, None);
}

#[test]
fn reads_json_inside_a_json_string() {
    assert_eq!(parse(r#""{\"badge\":2}""#).badge, Some(Mark::Count(2)));
}

#[test]
fn broken_input_gives_an_empty_report() {
    for bad in ["", "null", "[]", "{", r#"{"notes":"x"}"#, r#"{"badge":-1}"#] {
        assert_eq!(parse(bad), Report::default(), "{bad}");
    }
}

#[test]
fn limits_what_a_page_can_send() {
    let long = "x".repeat(1000);
    let note = format!(r#"{{"title":"{long}","body":"{long}"}}"#);
    let many = vec![note; 20].join(",");
    let r = parse(&format!(r#"{{"badge":123456,"notes":[{many}]}}"#));
    assert_eq!(r.badge, Some(Mark::Count(999)));
    assert_eq!(r.notes.len(), MAX_NOTES);
    assert_eq!(r.notes[0].title.len(), MAX_TITLE);
    assert_eq!(r.notes[0].body.len(), MAX_BODY);
    let odd = parse(r#"{"notes":[{"title":"a\nb","body":"c\u0007"},{"title":"  "},{"body":"x"}]}"#);
    assert_eq!(odd.notes.len(), 1);
    assert_eq!((odd.notes[0].title.as_str(), odd.notes[0].body.as_str()), ("a b", "c"));
}
```

2. Then do these steps in `crates/core/src/report.rs`:

   1. Replace the content of `crates/core/src/report.rs`. Keep the first line `//! Parses what the page script collected. The page is not trusted: everything is limited.` Import `crate::badge::Mark` and `serde_json::Value`.
   2. Add these items exactly:

   ```rust
   pub const MAX_NOTES: usize = 5;
   pub const MAX_TITLE: usize = 120;
   pub const MAX_BODY: usize = 300;

   #[derive(Debug, Clone, PartialEq, Eq)]
   pub struct Note {
       pub title: String,
       pub body: String,
   }

   #[derive(Debug, Clone, PartialEq, Eq, Default)]
   pub struct Report {
       /// None: the page never called `setAppBadge`.
       pub badge: Option<Mark>,
       pub notes: Vec<Note>,
   }
   ```

   3. Write a private `fn clean(text: &str, max: usize) -> String`: replace every control character by a space, trim, then keep the first `max` characters (`chars().take(max)`).
   4. Write `pub fn parse(json: &str) -> Report`. It never fails and never panics:
      - Parse `json` into a `Value`. On an error use `Value::Null`.
      - If the value is a string, parse that string again into a `Value`. On an error use `Value::Null`. Some engines return the result as JSON inside a JSON string.
      - `badge`: the string `"dot"` gives `Some(Mark::Dot)`. The number 0 gives `Some(Mark::Nothing)`. A positive whole number gives `Some(Mark::Count(n))`, with n at most 999. Everything else, also negative numbers and null, gives `None`.
      - `notes`: if it is an array, go through it in order. Skip an entry whose `title` is not a string or is empty after `clean`. `body` is an empty string when it is missing. Apply `clean` with `MAX_TITLE` and `MAX_BODY`. Stop after `MAX_NOTES` accepted entries. If it is not an array, use an empty list.
      - Read fields with `value["badge"]`. Indexing a `Value` never panics.

## Acceptance criteria

- THE SYSTEM SHALL hold this rule: reads badge and notes. (test: "reads_badge_and_notes")
- THE SYSTEM SHALL hold this rule: reads json inside a json string. (test: "reads_json_inside_a_json_string")
- THE SYSTEM SHALL hold this rule: broken input gives an empty report. (test: "broken_input_gives_an_empty_report")
- THE SYSTEM SHALL hold this rule: limits what a page can send. (test: "limits_what_a_page_can_send")

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T010`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T010`

The last line must be `GATE PASS T010`. If it is `GATE FAIL T010 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T010 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not touch any other file in `crates/core/src/`.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T010`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T010: Implement parsing of page reports
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```

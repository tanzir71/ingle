# T007: Implement the page rectangle

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T007 (build), phase 2 |
| Depends on | T006 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R11, R19 |

**Create:** `crates/core/tests/layout.rs`

**Modify:** `crates/core/src/layout.rs`

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T007`):

1. `cargo test --locked -p ingle-core --test layout` -> exit 0, output contains `test result: ok. 5 passed`
<!-- END GENERATED SCOPE -->

## Goal

The web page gets the right place for every combination of sidebar, panel, strip and command list.

## Context

Web pages are native layers above the interface, so Rust places them in pixels.

## Contracts (do not modify)

From `crates/core/src/contracts/engine.rs`:

```rust
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect { pub x: f64, pub y: f64, pub w: f64, pub h: f64 }
```

## Current state

`crates/core/src/layout.rs` holds only its first doc comment line.

## Steps

First create the test, then write the code.

1. Create `crates/core/tests/layout.rs` with exactly this content:

```rust
use ingle_core::contracts::engine::Rect;
use ingle_core::layout::{page_rect, Frame};

const F: Frame = Frame { window_w: 1280.0, window_h: 768.0, rail: false, panel: false, strip: false, command: 0.0 };

fn r(x: f64, y: f64, w: f64, h: f64) -> Rect {
    Rect { x, y, w, h }
}

#[test]
fn plain_window() {
    assert_eq!(page_rect(&F), r(208.0, 40.0, 1072.0, 728.0));
}

#[test]
fn rail_and_panel_change_the_width() {
    assert_eq!(page_rect(&Frame { rail: true, ..F }), r(48.0, 40.0, 1232.0, 728.0));
    assert_eq!(page_rect(&Frame { panel: true, ..F }), r(208.0, 40.0, 776.0, 728.0));
}

#[test]
fn strip_takes_height() {
    assert_eq!(page_rect(&Frame { strip: true, ..F }), r(208.0, 76.0, 1072.0, 692.0));
}

#[test]
fn command_list_slides_the_page_without_resizing_it() {
    assert_eq!(page_rect(&Frame { command: 172.0, ..F }), r(208.0, 212.0, 1072.0, 728.0));
}

#[test]
fn tiny_window_never_gives_a_negative_size() {
    let tiny = Frame { window_w: 100.0, window_h: 20.0, panel: true, ..F };
    assert_eq!(page_rect(&tiny), r(208.0, 40.0, 1.0, 1.0));
}
```

2. Then do these steps in `crates/core/src/layout.rs`:

   1. Replace the content of `crates/core/src/layout.rs`. Keep the first line ``//! The rectangle a web page gets. Numbers match the Figma variables `shell/*`.`` Import `crate::contracts::engine::Rect`.
   2. Add these items exactly:

   ```rust
   pub const SIDEBAR: f64 = 208.0;
   pub const RAIL: f64 = 48.0;
   pub const TOP_BAR: f64 = 40.0;
   pub const PANEL: f64 = 296.0;
   pub const STRIP: f64 = 36.0;

   #[derive(Debug, Clone, Copy, PartialEq)]
   pub struct Frame {
       pub window_w: f64,
       pub window_h: f64,
       pub rail: bool,
       pub panel: bool,
       pub strip: bool,
       /// Height of the open command list, 0 when closed.
       pub command: f64,
   }
   ```

   3. Write `pub fn page_rect(f: &Frame) -> Rect`:
      - `x` is `RAIL` when `f.rail` is true, else `SIDEBAR`.
      - `top` is `TOP_BAR`, plus `STRIP` when `f.strip` is true.
      - `side` is `PANEL` when `f.panel` is true, else 0.
      - `y` is `top` plus `f.command` (a negative `command` counts as 0).
      - `w` is `window_w - x - side`, at least 1.
      - `h` is `window_h - top`, at least 1. `h` does not depend on `command`: the page slides down and keeps its size, so it does not reflow.

## Acceptance criteria

- THE SYSTEM SHALL hold this rule: plain window. (test: "plain_window")
- THE SYSTEM SHALL hold this rule: rail and panel change the width. (test: "rail_and_panel_change_the_width")
- THE SYSTEM SHALL hold this rule: strip takes height. (test: "strip_takes_height")
- THE SYSTEM SHALL hold this rule: command list slides the page without resizing it. (test: "command_list_slides_the_page_without_resizing_it")
- THE SYSTEM SHALL hold this rule: tiny window never gives a negative size. (test: "tiny_window_never_gives_a_negative_size")

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T007`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T007`

The last line must be `GATE PASS T007`. If it is `GATE FAIL T007 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T007 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not touch any other file in `crates/core/src/`.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T007`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T007: Implement the page rectangle
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```

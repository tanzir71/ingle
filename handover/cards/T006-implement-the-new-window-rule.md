# T006: Implement the new window rule

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T006 (build), phase 2 |
| Depends on | T005 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R15, R16 |

**Create:** `crates/core/tests/links.rs`

**Modify:** `crates/core/src/links.rs`

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T006`):

1. `cargo test --locked -p ingle-core --test links` -> exit 0, output contains `test result: ok. 4 passed`
<!-- END GENERATED SCOPE -->

## Goal

Every link that asks for a new window goes to a small window of ours, to the normal browser, or nowhere.

## Context

Uses `site_of` and `is_identity_page` from T003. The host calls it in T026.

## Contracts (do not modify)

From `crates/core/src/site.rs` (T003):

```rust
pub fn site_of(url: &Url) -> String;
pub fn is_identity_page(url: &Url) -> bool;
```

## Current state

`crates/core/src/links.rs` holds only its first doc comment line.

## Steps

First create the test, then write the code.

1. Create `crates/core/tests/links.rs` with exactly this content:

```rust
use ingle_core::links::{new_window, LinkTo};
use url::Url;

fn to(target: &str, sized: bool, in_browser: bool) -> LinkTo {
    new_window(target, &Url::parse("https://app.slack.com").unwrap(), sized, in_browser)
}

#[test]
fn other_sites_follow_the_setting() {
    assert_eq!(to("https://example.org/a", false, true), LinkTo::Browser);
    assert_eq!(to("https://example.org/a", false, false), LinkTo::Popup);
}

#[test]
fn sign_in_windows_stay_with_us() {
    assert_eq!(to("https://accounts.google.com/o/oauth2/auth", false, true), LinkTo::Popup);
    assert_eq!(to("https://id.example.org/auth", true, true), LinkTo::Popup);
    assert_eq!(to("about:blank", false, true), LinkTo::Popup);
    assert_eq!(to("", false, true), LinkTo::Popup);
}

#[test]
fn the_same_site_keeps_its_sign_in() {
    assert_eq!(to("https://files.slack.com/x.pdf", false, true), LinkTo::Popup);
    assert_eq!(to("blob:https://app.slack.com/1-2", false, true), LinkTo::Popup);
}

#[test]
fn dangerous_or_broken_targets_go_nowhere() {
    for t in ["javascript:alert(1)", "data:text/html,x", "file:///c:/x", "not a url"] {
        assert_eq!(to(t, true, true), LinkTo::Nowhere, "{t}");
    }
    assert_eq!(to("mailto:a@b.co", false, true), LinkTo::Browser);
}
```

2. Then do these steps in `crates/core/src/links.rs`:

   1. Replace the content of `crates/core/src/links.rs`. Keep the first line `//! Where a link goes that asks for a new window.` Import `crate::site::{is_identity_page, site_of}` and `url::Url`.
   2. Add this type exactly:

   ```rust
   #[derive(Debug, Clone, Copy, PartialEq, Eq)]
   pub enum LinkTo {
       /// A small window of ours with the same sign-in.
       Popup,
       Browser,
       Nowhere,
   }
   ```

   3. Write `pub fn new_window(target: &str, app_url: &Url, has_size: bool, links_in_browser: bool) -> LinkTo`. Apply these rules in this order and return at the first match:
      1. `target` is empty, equals `about:blank`, or starts with `blob:`: `Popup`. Sign-in windows often start blank.
      2. `target` cannot be parsed as a URL: `Nowhere`.
      3. The scheme is `mailto` or `tel`: `Browser`.
      4. The scheme is neither `http` nor `https`: `Nowhere`.
      5. `has_size` is true, or `is_identity_page` is true, or `site_of` is the same for target and app: `Popup`.
      6. Otherwise `Browser` if `links_in_browser` is true, else `Popup`.

## Acceptance criteria

- THE SYSTEM SHALL hold this rule: other sites follow the setting. (test: "other_sites_follow_the_setting")
- THE SYSTEM SHALL hold this rule: sign in windows stay with us. (test: "sign_in_windows_stay_with_us")
- THE SYSTEM SHALL hold this rule: the same site keeps its sign in. (test: "the_same_site_keeps_its_sign_in")
- THE SYSTEM SHALL hold this rule: dangerous or broken targets go nowhere. (test: "dangerous_or_broken_targets_go_nowhere")

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T006`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T006`

The last line must be `GATE PASS T006`. If it is `GATE FAIL T006 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T006 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not touch any other file in `crates/core/src/`.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T006`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T006: Implement the new window rule
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```

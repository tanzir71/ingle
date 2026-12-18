# T005: Implement sign-in page detection

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T005 (build), phase 2 |
| Depends on | T004 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R8, R10 |

**Create:** `crates/core/tests/signin.rs`

**Modify:** `crates/core/src/signin.rs`

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T005`):

1. `cargo test --locked -p ingle-core --test signin` -> exit 0, output contains `test result: ok. 5 passed`
<!-- END GENERATED SCOPE -->

## Goal

Any page address is sorted into: the app, a sign-in page, the Google refusal, or another site.

## Context

Uses `site_of` and `is_identity_page` from T003.

## Contracts (do not modify)

From `crates/core/src/site.rs` (T003):

```rust
pub fn site_of(url: &Url) -> String;
pub fn is_identity_page(url: &Url) -> bool;
```

## Current state

`crates/core/src/signin.rs` holds only its first doc comment line.

## Steps

First create the test, then write the code.

1. Create `crates/core/tests/signin.rs` with exactly this content:

```rust
use ingle_core::signin::{page_kind, PageKind};
use url::Url;

fn kind(page: &str, app: &str, hints: &[&str]) -> PageKind {
    let hints: Vec<String> = hints.iter().map(|h| h.to_string()).collect();
    page_kind(&Url::parse(page).unwrap(), &Url::parse(app).unwrap(), &hints)
}

#[test]
fn the_app_itself() {
    assert_eq!(kind("https://app.slack.com/client/T1", "https://app.slack.com", &[]), PageKind::App);
    assert_eq!(kind("https://acme.slack.com/x", "https://app.slack.com", &[]), PageKind::App);
}

#[test]
fn sign_in_by_hint_word_or_identity_host() {
    let hints = ["slack.com/signin"];
    assert_eq!(kind("https://slack.com/signin#/x", "https://app.slack.com", &hints), PageKind::SignIn);
    assert_eq!(kind("https://ops.example.com/login", "https://ops.example.com", &[]), PageKind::SignIn);
    assert_eq!(kind("https://x.com/i/Sign-In", "https://x.com", &[]), PageKind::SignIn);
    assert_eq!(
        kind("https://accounts.google.com/v3/signin/identifier", "https://mail.google.com", &[]),
        PageKind::SignIn
    );
}

#[test]
fn words_must_be_whole_path_parts() {
    assert_eq!(kind("https://a.com/blog/login-tips", "https://a.com", &[]), PageKind::App);
}

#[test]
fn google_refusal_is_its_own_kind() {
    let page = "https://accounts.google.com/v3/signin/rejected?rrk=46";
    assert_eq!(kind(page, "https://mail.google.com", &[]), PageKind::GoogleRefused);
}

#[test]
fn another_site_says_nothing() {
    assert_eq!(kind("https://news.example.org/login", "https://app.slack.com", &[]), PageKind::Elsewhere);
}
```

2. Then do these steps in `crates/core/src/signin.rs`:

   1. Replace the content of `crates/core/src/signin.rs`. Keep the first line `//! Decides what kind of page an app is showing.` Import `crate::site::{is_identity_page, site_of}` and `url::Url`.
   2. Add this type exactly:

   ```rust
   #[derive(Debug, Clone, Copy, PartialEq, Eq)]
   pub enum PageKind {
       /// The app itself, signed in as far as we can tell.
       App,
       SignIn,
       GoogleRefused,
       /// Another site. Says nothing about the sign-in.
       Elsewhere,
   }
   ```

   3. Write `pub fn page_kind(page: &Url, app_url: &Url, hints: &[String]) -> PageKind`. Apply these rules in this order and return at the first match:
      1. The host is `accounts.google.com` and the path contains `/signin/rejected`: `GoogleRefused`.
      2. The text host + path starts with one of `hints`, or `is_identity_page(page)` is true: `SignIn`.
      3. `site_of(page)` differs from `site_of(app_url)`: `Elsewhere`.
      4. One whole path segment, compared in lower case, is `login`, `signin`, `sign-in`, `sign_in`, `log-in`, `logout` or `sso`: `SignIn`. A segment such as `login-tips` does not count. Use `page.path_segments()`.
      5. Otherwise: `App`.

## Acceptance criteria

- THE SYSTEM SHALL hold this rule: the app itself. (test: "the_app_itself")
- THE SYSTEM SHALL hold this rule: sign in by hint word or identity host. (test: "sign_in_by_hint_word_or_identity_host")
- THE SYSTEM SHALL hold this rule: words must be whole path parts. (test: "words_must_be_whole_path_parts")
- THE SYSTEM SHALL hold this rule: google refusal is its own kind. (test: "google_refusal_is_its_own_kind")
- THE SYSTEM SHALL hold this rule: another site says nothing. (test: "another_site_says_nothing")

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T005`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T005`

The last line must be `GATE PASS T005`. If it is `GATE FAIL T005 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T005 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not touch any other file in `crates/core/src/`.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T005`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T005: Implement sign-in page detection
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```

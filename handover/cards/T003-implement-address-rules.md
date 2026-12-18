# T003: Implement address rules

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T003 (build), phase 2 |
| Depends on | C1 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R1 |

**Create:** `crates/core/tests/site.rs`

**Modify:** `crates/core/src/site.rs`

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T003`):

1. `cargo test --locked -p ingle-core --test site` -> exit 0, output contains `test result: ok. 4 passed`
<!-- END GENERATED SCOPE -->

## Goal

Typed text becomes a safe web address, and two addresses can be compared by site.

## Context

First of the small rules. T005 and T006 use `site_of` and `is_identity_page`.

## Contracts (do not modify)

From `crates/core/src/contracts/model.rs`:

```rust
pub enum CoreError { BadUrl, NotFound, BadSetup, Vault, Io(std::io::Error), Engine(String) }
pub type Result<T> = std::result::Result<T, CoreError>;
pub type Id = String;
pub type Ms = i64;
```

## Current state

`crates/core/src/site.rs` holds only its first doc comment line.

## Steps

First create the test, then write the code.

1. Create `crates/core/tests/site.rs` with exactly this content:

```rust
use ingle_core::site::{clean_url, is_identity_page, site_of};
use url::Url;

fn u(s: &str) -> Url {
    Url::parse(s).unwrap()
}

#[test]
fn adds_https_when_missing() {
    assert_eq!(clean_url(" app.slack.com ").unwrap().as_str(), "https://app.slack.com/");
    assert_eq!(clean_url("http://localhost:3000/x").unwrap().as_str(), "http://localhost:3000/x");
    assert_eq!(clean_url("192.168.1.4:8080").unwrap().as_str(), "https://192.168.1.4:8080/");
}

#[test]
fn rejects_what_is_not_a_web_address() {
    for bad in ["", "   ", "slack", "two words.com", "file:///etc/hosts", "javascript:alert(1)", "ftp://a.com"] {
        assert!(clean_url(bad).is_err(), "{bad}");
    }
}

#[test]
fn site_is_the_registrable_domain() {
    assert_eq!(site_of(&u("https://app.slack.com/x")), "slack.com");
    assert_eq!(site_of(&u("https://shop.example.co.uk")), "example.co.uk");
    assert_eq!(site_of(&u("http://localhost:1420")), "localhost");
    assert_eq!(site_of(&u("http://10.0.0.2/")), "10.0.0.2");
}

#[test]
fn knows_identity_pages() {
    assert!(is_identity_page(&u("https://accounts.google.com/v3/signin")));
    assert!(is_identity_page(&u("https://acme.okta.com/app")));
    assert!(is_identity_page(&u("https://github.com/login/oauth")));
    assert!(!is_identity_page(&u("https://github.com/tanzir71")));
}
```

2. Then do these steps in `crates/core/src/site.rs`:

   1. Replace the content of `crates/core/src/site.rs`. Keep the first line `//! Addresses: cleaning what the user typed, and telling sites apart.` Import `crate::contracts::model::{CoreError, Result}` and `url::{Host, Url}`.
   2. Write `pub fn clean_url(input: &str) -> Result<Url>`:
      - Trim the input. If it is empty or contains any whitespace character, return `Err(CoreError::BadUrl)`.
      - If it does not contain `://`, put `https://` in front.
      - Parse with `Url::parse`. A parse error becomes `CoreError::BadUrl`.
      - If the scheme is neither `http` nor `https`, return `Err(CoreError::BadUrl)`.
      - Match `url.host()`: a `Host::Domain` is accepted only if it equals `localhost` or contains a dot. `Host::Ipv4` and `Host::Ipv6` are accepted. Everything else is `CoreError::BadUrl`.
   3. Write `pub fn site_of(url: &Url) -> String`:
      - For `Host::Domain(d)`: lower-case it and return `psl::domain_str(&host)` as a `String`. If that gives `None`, return the lower-case host.
      - For an IP address return it as text with `to_string()`. With no host return an empty string.
      - Never pass an IP address to `psl`. It treats `10.0.0.2` as a domain name.
   4. Write `pub fn is_identity_page(url: &Url) -> bool`: build `place` as host followed by path. Return true if `place` starts with one of `accounts.google.com`, `login.microsoftonline.com`, `login.live.com`, `appleid.apple.com`, `github.com/login`, or if `site_of(url)` equals `okta.com`.

## Acceptance criteria

- THE SYSTEM SHALL hold this rule: adds https when missing. (test: "adds_https_when_missing")
- THE SYSTEM SHALL hold this rule: rejects what is not a web address. (test: "rejects_what_is_not_a_web_address")
- THE SYSTEM SHALL hold this rule: site is the registrable domain. (test: "site_is_the_registrable_domain")
- THE SYSTEM SHALL hold this rule: knows identity pages. (test: "knows_identity_pages")

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T003`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T003`

The last line must be `GATE PASS T003`. If it is `GATE FAIL T003 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T003 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not touch any other file in `crates/core/src/`.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T003`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T003: Implement address rules
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```

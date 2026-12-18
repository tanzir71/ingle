# T008: Implement quiet rules

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T008 (build), phase 2 |
| Depends on | T007 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R13 |

**Create:** `crates/core/tests/quiet.rs`

**Modify:** `crates/core/src/quiet.rs`

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T008`):

1. `cargo test --locked -p ingle-core --test quiet` -> exit 0, output contains `test result: ok. 3 passed`
<!-- END GENERATED SCOPE -->

## Goal

Ingle knows for every app whether it is quiet right now.

## Context

One list of rules covers single apps, workspaces and everything.

## Contracts (do not modify)

From `crates/core/src/contracts/model.rs`:

```rust
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QuietRule { pub scope: Scope, pub until: Option<Ms> }
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Scope { App(Id), Workspace(Id), All }
// App has the fields `id: Id` and `workspace: Id`. Ms is i64, Id is String.
```

## Current state

`crates/core/src/quiet.rs` holds only its first doc comment line.

## Steps

First create the test, then write the code.

1. Create `crates/core/tests/quiet.rs` with exactly this content:

```rust
use ingle_core::contracts::model::{App, Scope};
use ingle_core::quiet::{drop_expired, end, is_quiet, start};

fn app(id: &str, workspace: &str) -> App {
    App {
        id: id.into(),
        workspace: workspace.into(),
        name: id.into(),
        url: "https://a.com".into(),
        service: None,
        profile: id.into(),
        notifications: true,
        show_count: true,
        keep_awake: false,
        asleep: false,
        last_url: None,
        was_signed_in: false,
    }
}

#[test]
fn scopes_cover_the_right_apps() {
    let mut rules = vec![];
    start(&mut rules, Scope::Workspace("w1".into()), None);
    assert!(is_quiet(&rules, &app("a", "w1"), 0));
    assert!(!is_quiet(&rules, &app("b", "w2"), 0));
    start(&mut rules, Scope::App("b".into()), Some(100));
    assert!(is_quiet(&rules, &app("b", "w2"), 99));
    assert!(!is_quiet(&rules, &app("b", "w2"), 100));
    start(&mut rules, Scope::All, None);
    assert!(is_quiet(&rules, &app("c", "w9"), 0));
}

#[test]
fn starting_again_replaces_the_rule() {
    let mut rules = vec![];
    start(&mut rules, Scope::All, Some(10));
    start(&mut rules, Scope::All, Some(50));
    assert_eq!(rules.len(), 1);
    assert_eq!(rules[0].until, Some(50));
}

#[test]
fn end_and_expiry_remove_rules() {
    let mut rules = vec![];
    start(&mut rules, Scope::All, Some(10));
    start(&mut rules, Scope::App("a".into()), None);
    assert!(!drop_expired(&mut rules, 9));
    assert!(drop_expired(&mut rules, 10));
    end(&mut rules, &Scope::App("a".into()));
    assert!(rules.is_empty());
}
```

2. Then do these steps in `crates/core/src/quiet.rs`:

   1. Replace the content of `crates/core/src/quiet.rs`. Keep the first line `//! Quiet rules: who is silent, and until when.` Import `crate::contracts::model::{App, Ms, QuietRule, Scope}`.
   2. Write `pub fn is_quiet(rules: &[QuietRule], app: &App, now: Ms) -> bool`: true if at least one rule covers the app and is still running.
      - `Scope::All` covers every app. `Scope::Workspace(id)` covers apps whose `workspace` equals `id`. `Scope::App(id)` covers the app whose `id` equals `id`.
      - A rule with `until: None` is always running. A rule with `until: Some(t)` is running while `t > now`.
   3. Write `pub fn start(rules: &mut Vec<QuietRule>, scope: Scope, until: Option<Ms>)`: remove every rule with the same scope, then add the new one at the end.
   4. Write `pub fn end(rules: &mut Vec<QuietRule>, scope: &Scope)`: remove every rule with that scope.
   5. Write `pub fn drop_expired(rules: &mut Vec<QuietRule>, now: Ms) -> bool`: keep only running rules. Return true if at least one was removed.

## Acceptance criteria

- THE SYSTEM SHALL hold this rule: scopes cover the right apps. (test: "scopes_cover_the_right_apps")
- THE SYSTEM SHALL hold this rule: starting again replaces the rule. (test: "starting_again_replaces_the_rule")
- THE SYSTEM SHALL hold this rule: end and expiry remove rules. (test: "end_and_expiry_remove_rules")

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T008`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T008`

The last line must be `GATE PASS T008`. If it is `GATE FAIL T008 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T008 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not touch any other file in `crates/core/src/`.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T008`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T008: Implement quiet rules
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```

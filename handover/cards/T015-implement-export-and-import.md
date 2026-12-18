# T015: Implement export and import

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T015 (build), phase 2 |
| Depends on | T014 |
| Effort | max |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R18 |

**Create:** `crates/core/tests/setup.rs`

**Modify:** `crates/core/src/setup.rs`

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T015`):

1. `cargo test --locked -p ingle-core --test setup` -> exit 0, output contains `test result: ok. 3 passed`
<!-- END GENERATED SCOPE -->

## Goal

A setup file moves apps, workspaces and saved pages to another computer, without sign-ins.

## Context

Uses `clean_url` from T003. The director calls it in T016.

## Contracts (do not modify)

From `crates/core/src/contracts/model.rs`:

```rust
pub enum CoreError { BadUrl, NotFound, BadSetup, Vault, Io(std::io::Error), Engine(String) }
pub type Result<T> = std::result::Result<T, CoreError>;
pub type Id = String;
pub type Ms = i64;
```

From `crates/core/src/contracts/engine.rs`:

```rust
pub trait Env { fn now(&self) -> Ms; fn new_id(&self) -> Id; }
```

`Library` has the public lists `workspaces: Vec<Workspace>`, `apps: Vec<App>` and `later: Vec<Saved>`. `App`, `Workspace` and `Saved` implement `Clone`.

## Current state

`crates/core/src/setup.rs` holds only its first doc comment line.

## Steps

First create the test, then write the code.

1. Create `crates/core/tests/setup.rs` with exactly this content:

```rust
use ingle_core::contracts::fakes::FakeEnv;
use ingle_core::contracts::model::{App, Library, Saved, Workspace};
use ingle_core::setup::{export, import};

fn app(id: &str, workspace: &str, url: &str) -> App {
    App {
        id: id.into(),
        workspace: workspace.into(),
        name: id.into(),
        url: url.into(),
        service: None,
        profile: "p1".into(),
        notifications: true,
        show_count: true,
        keep_awake: false,
        asleep: true,
        last_url: Some("https://app.slack.com/client/secret-team".into()),
        was_signed_in: true,
    }
}

/// Two workspaces, two apps that share one sign-in, one saved page of the second app.
fn sample() -> Library {
    let workspace = |id: &str, name: &str| Workspace { id: id.into(), name: name.into() };
    Library {
        workspaces: vec![workspace("w1", "Work"), workspace("w2", "Home")],
        apps: vec![app("a1", "w1", "https://app.slack.com/"), app("a2", "w2", "https://a.com/")],
        later: vec![Saved {
            id: "s1".into(),
            app: "a2".into(),
            title: "Page".into(),
            url: "https://a.com/x".into(),
            saved_at: 1,
            due: Some(5),
            announced: false,
        }],
        ..Library::default()
    }
}

#[test]
fn export_leaves_out_where_you_were() {
    let text = export(&sample());
    assert!(text.contains("\"ingle\": 1"));
    assert!(text.contains("app.slack.com"));
    assert!(!text.contains("secret-team"));
    assert!(text.contains("\"asleep\": false") && text.contains("\"wasSignedIn\": false"));
}

#[test]
fn import_adds_copies_under_new_ids() {
    let library = sample();
    let text = export(&library);
    let mut target = library.clone();
    let env = FakeEnv::default();
    env.ids.set(100);
    assert_eq!(import(&mut target, &text, &env).unwrap(), 2);
    assert_eq!((target.workspaces.len(), target.apps.len(), target.later.len()), (4, 4, 2));
    let mut ids: Vec<_> = target.apps.iter().map(|a| a.id.clone()).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), 4);
    let (x, y) = (&target.apps[2], &target.apps[3]);
    assert_eq!(x.profile, y.profile);
    assert_ne!(x.profile, target.apps[0].profile);
    assert!(target.workspaces.iter().any(|w| w.id == x.workspace));
    assert_eq!(target.later[1].app, y.id);
}

#[test]
fn a_bad_file_changes_nothing() {
    for bad in ["", "{}", r#"{"ingle":2,"workspaces":[],"apps":[],"later":[]}"#] {
        let mut library = sample();
        let before = library.clone();
        assert!(import(&mut library, bad, &FakeEnv::default()).is_err());
        assert_eq!(library, before);
    }
    let evil = export(&sample()).replace("https://app.slack.com/", "file:///etc/passwd");
    let mut library = Library::default();
    assert!(import(&mut library, &evil, &FakeEnv::default()).is_err());
    assert_eq!(library, Library::default());
}
```

2. Then do these steps in `crates/core/src/setup.rs`:

   1. Replace the content of `crates/core/src/setup.rs`. Keep the first line `//! Export and import of apps, workspaces and saved pages. Never contains sign-ins.` Import `crate::contracts::engine::Env`, `crate::contracts::model::{App, CoreError, Id, Library, Result, Saved, Workspace}`, `crate::site::clean_url`, `serde::{Deserialize, Serialize}` and `std::collections::HashMap`.
   2. Add this private type exactly:

   ```rust
   #[derive(Serialize, Deserialize)]
   struct Setup {
       ingle: u32,
       workspaces: Vec<Workspace>,
       apps: Vec<App>,
       later: Vec<Saved>,
   }
   ```

   3. Write `pub fn export(library: &Library) -> String`: build a `Setup` with `ingle: 1` and copies of the workspaces, apps and saved pages. In every app set `last_url: None`, `was_signed_in: false` and `asleep: false`. Return it with `serde_json::to_string_pretty`.
   4. Write `pub fn import(library: &mut Library, text: &str, env: &dyn Env) -> Result<usize>`:
      - Parse `text`. A parse error, or `ingle` different from 1, returns `Err(CoreError::BadSetup)`.
      - Check every app before anything else changes: `clean_url(&app.url)` must succeed and `app.workspace` must be the id of a workspace in the file. Otherwise return `Err(CoreError::BadSetup)`. In every error case `library` stays exactly as it was.
      - Give every old id a new one from `env.new_id()`. Keep one `HashMap<Id, Id>` from old to new for all ids: workspaces, apps, profiles and saved pages. The same old id always gets the same new id. This way two apps that shared a profile still share one.
      - Build the new workspaces, then the new apps (with new `id`, `workspace` and `profile`, and `last_url: None`, `was_signed_in: false`, `asleep: false`), then the new saved pages (with new `id` and `app`). Skip a saved page whose app is not in the file.
      - Add all three lists to the end of the lists in `library`. Return the number of apps added.

## Acceptance criteria

- THE SYSTEM SHALL hold this rule: export leaves out where you were. (test: "export_leaves_out_where_you_were")
- THE SYSTEM SHALL hold this rule: import adds copies under new ids. (test: "import_adds_copies_under_new_ids")
- THE SYSTEM SHALL hold this rule: a bad file changes nothing. (test: "a_bad_file_changes_nothing")

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T015`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T015`

The last line must be `GATE PASS T015`. If it is `GATE FAIL T015 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T015 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not touch any other file in `crates/core/src/`.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T015`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T015: Implement export and import
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```

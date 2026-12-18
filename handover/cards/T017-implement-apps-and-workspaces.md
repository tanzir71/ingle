# T017: Implement apps and workspaces

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T017 (build), phase 3 |
| Depends on | T016 |
| Effort | max |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R1, R2, R6 |

**Create:** `crates/core/tests/director_apps.rs`

**Modify:** `crates/core/src/director/apps.rs`

**Read only:** `crates/core/src/director/mod.rs`, `crates/core/tests/common/mod.rs`

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T017`):

1. `cargo test --locked -p ingle-core --test director_apps -- two_copies_stay_apart_unless_shared select_next_and_previous_wrap_around workspaces_remember_their_last_app move_inside_a_workspace bad_address_is_reported_and_changes_nothing` -> exit 0, output contains `test result: ok. 5 passed`
<!-- END GENERATED SCOPE -->

## Goal

Apps and workspaces can be added, edited, ordered, selected and removed.

## Context

Page handling is still empty, so this card proves five of the ten tests. T018 proves the rest of the file.

## Contracts (do not modify)

The state you work on, from `crates/core/src/director/mod.rs` (T016):

```rust
// self.lib: Library          everything that is saved
// self.live: HashMap<Id, Live>, self.live(id) -> &mut Live
// Live { open, title: String, url: Option<String>, title_mark: Option<Mark>, own_mark: Option<Mark>,
//        signed_out_at: Option<Ms>, strip_hidden, refused, stopped, crashes }
// self.engine: E, self.store: S, self.env: V
// self.asked: Option<View>, self.panel, self.command: f64, self.online: bool, self.badge: u32
// self.queue: VecDeque<Id>, self.last_in: HashMap<Id, Id>
// self.with_active(|d, id| ...)   runs only when an app is active
// `arrange`, `update_badge` and saving run by themselves after every action. Never call them.
```

The exact fields of `App`, `Workspace`, `Saved` and `Library` are in `crates/core/src/contracts/model.rs`.

## Current state

`crates/core/src/director/apps.rs` holds these empty methods. Keep every signature:

```rust
//! Apps and workspaces: add, edit, remove, order, select.
use super::Director;
use crate::contracts::engine::{Engine, Env, Store};
use crate::contracts::ipc::Action;
use crate::contracts::model::{App, CoreError, Id, Result};

impl<E: Engine, S: Store, V: Env> Director<E, S, V> {
    pub(crate) fn app(&self, id: &str) -> Result<&App> {
        self.lib.apps.iter().find(|a| a.id == id).ok_or(CoreError::NotFound)
    }
    pub(crate) fn app_mut(&mut self, id: &str) -> Result<&mut App> {
        self.lib.apps.iter_mut().find(|a| a.id == id).ok_or(CoreError::NotFound)
    }
    pub(crate) fn in_workspace(&self, _workspace: &str) -> Vec<Id> {
        vec![]
    }
    pub(crate) fn add_app(
        &mut self,
        _name: String,
        _url: String,
        _service: Option<String>,
        _workspace: String,
        _share_with: Option<Id>,
    ) -> Result<()> {
        Ok(())
    }
    pub(crate) fn edit_app(&mut self, _action: Action) -> Result<()> {
        Ok(())
    }
    pub(crate) fn remove_app(&mut self, _id: &str) -> Result<()> {
        Ok(())
    }
    pub(crate) fn move_app(&mut self, _id: &str, _index: usize) -> Result<()> {
        Ok(())
    }
    pub(crate) fn select_app(&mut self, _id: &str) -> Result<()> {
        Ok(())
    }
    pub(crate) fn next_app(&mut self, _back: bool) -> Result<()> {
        Ok(())
    }
    pub(crate) fn open_workspace(&mut self, _id: &str) -> Result<()> {
        Ok(())
    }
    pub(crate) fn open_workspace_number(&mut self, _number: usize) -> Result<()> {
        Ok(())
    }
    pub(crate) fn rename_workspace(&mut self, _id: &str, _name: String) -> Result<()> {
        Ok(())
    }
    pub(crate) fn remove_workspace(&mut self, _id: &str) -> Result<()> {
        Ok(())
    }
}
```

## Steps

1. Create `crates/core/tests/director_apps.rs` with exactly this content:

```rust
mod common;
use common::rig;
use ingle_core::contracts::ipc::{Action, View};

#[test]
fn first_run_then_first_app() {
    let mut r = rig();
    assert_eq!(r.d.start().view, View::FirstRun);
    let a = r.add("", "https://www.example.com/app");
    let s = r.snap();
    assert_eq!(s.view, View::Page);
    assert_eq!(s.workspaces[0].name, "Work");
    assert!(s.workspaces[0].open);
    assert_eq!(r.view_of(&a).name, "example.com");
    assert_eq!(r.store.library.borrow().apps.len(), 1);
}

#[test]
fn bad_address_is_reported_and_changes_nothing() {
    let mut r = rig();
    let s = r.d.act(Action::AddApp {
        name: "x".into(),
        url: "nonsense".into(),
        service: None,
        workspace: "new:Work".into(),
        share_with: None,
    });
    assert_eq!(s.error.as_deref(), Some("That is not a web address"));
    assert!(s.workspaces.is_empty());
    assert_eq!(r.snap().error, None);
}

#[test]
fn two_copies_stay_apart_unless_shared() {
    let mut r = rig();
    let a = r.add("Slack", "app.slack.com");
    let b = r.add("Slack 2", "app.slack.com");
    let w = r.snap().workspaces[0].id.clone();
    let c =
        r.d.act(Action::AddApp {
            name: "Cal".into(),
            url: "a.com".into(),
            service: None,
            workspace: w,
            share_with: Some(a.clone()),
        })
        .active
        .unwrap();
    assert!(r.view_of(&b).shares_with.is_empty());
    assert_eq!(r.view_of(&a).shares_with, vec![c]);
}

#[test]
fn select_next_and_previous_wrap_around() {
    let mut r = rig();
    let (a, b, c) = (r.add("A", "a.com"), r.add("B", "b.com"), r.add("C", "c.com"));
    assert_eq!(r.d.act(Action::NextApp { back: false }).active, Some(a.clone()));
    assert_eq!(r.d.act(Action::NextApp { back: true }).active, Some(c));
    assert_eq!(r.d.act(Action::SelectApp { id: b.clone() }).active, Some(b));
    assert_eq!(r.d.act(Action::SelectApp { id: "nope".into() }).error.as_deref(), Some("That item no longer exists"));
}

#[test]
fn workspaces_remember_their_last_app() {
    let mut r = rig();
    let a = r.add("A", "a.com");
    r.add("B", "b.com");
    r.d.act(Action::SelectApp { id: a.clone() });
    let c = r.add_in("new:Home", "C", "c.com", None);
    let s = r.snap();
    assert!(s.workspaces[1].open && !s.workspaces[0].open);
    assert_eq!(r.d.act(Action::OpenWorkspaceNumber { number: 1 }).active, Some(a));
    assert_eq!(r.d.act(Action::OpenWorkspace { id: s.workspaces[1].id.clone() }).active, Some(c.clone()));
    assert_eq!(r.d.act(Action::OpenWorkspaceNumber { number: 9 }).active, Some(c));
}

#[test]
fn move_inside_a_workspace() {
    let mut r = rig();
    let (a, b, c) = (r.add("A", "a.com"), r.add("B", "b.com"), r.add("C", "c.com"));
    let order = |s: &ingle_core::contracts::ipc::Snapshot| -> Vec<String> {
        s.workspaces[0].apps.iter().map(|x| x.id.clone()).collect()
    };
    let s = r.d.act(Action::MoveApp { id: c.clone(), index: 0 });
    assert_eq!(order(&s), vec![c.clone(), a.clone(), b.clone()]);
    let s = r.d.act(Action::MoveApp { id: c.clone(), index: 9 });
    assert_eq!(order(&s), vec![a, b, c]);
}

#[test]
fn removing_the_active_app_selects_its_neighbour_and_clears_the_sign_in() {
    let mut r = rig();
    let (a, b) = (r.add("A", "a.com"), r.add("B", "b.com"));
    r.engine.take();
    let s = r.d.act(Action::RemoveApp { id: b.clone() });
    assert_eq!(s.active, Some(a.clone()));
    let calls = r.engine.take();
    assert!(calls.contains(&format!("close {b}")) && calls.contains(&format!("clear {b}")), "{calls:?}");
    let s = r.d.act(Action::RemoveApp { id: a });
    assert_eq!((s.active, s.view), (None, View::FirstRun));
}

#[test]
fn a_shared_sign_in_survives_removal_of_one_app() {
    let mut r = rig();
    let a = r.add("A", "a.com");
    let w = r.snap().workspaces[0].id.clone();
    let b = r
        .d
        .act(Action::AddApp { name: "B".into(), url: "b.com".into(), service: None, workspace: w, share_with: Some(a) })
        .active
        .unwrap();
    r.engine.take();
    r.d.act(Action::RemoveApp { id: b });
    assert!(!r.engine.take().iter().any(|c| c.starts_with("clear")));
}

#[test]
fn edit_changes_fields_and_a_new_sign_in_reopens_the_page() {
    let mut r = rig();
    let a = r.add("A", "a.com");
    let b = r.add("B", "b.com");
    r.engine.take();
    let w = r.snap().workspaces[0].id.clone();
    let edit = |share_with| Action::EditApp {
        id: b.clone(),
        name: " Beta ".into(),
        url: "b.com".into(),
        workspace: w.clone(),
        share_with,
        notifications: false,
        show_count: false,
        keep_awake: true,
    };
    r.d.act(edit(None));
    let v = r.view_of(&b);
    assert_eq!((v.name.as_str(), v.notifications, v.show_count, v.keep_awake), ("Beta", false, false, true));
    assert!(r.engine.take().is_empty());
    r.d.act(edit(Some(a.clone())));
    let calls = r.engine.take();
    assert_eq!(calls[..3], [format!("close {b}"), format!("clear {b}"), format!("open {b} https://b.com/")]);
    assert_eq!(r.view_of(&b).shares_with, vec![a]);
}

#[test]
fn only_empty_workspaces_can_go() {
    let mut r = rig();
    let a = r.add("A", "a.com");
    let home = r.add_in("new:Home", "C", "c.com", None);
    let ids: Vec<_> = r.snap().workspaces.iter().map(|w| w.id.clone()).collect();
    assert_eq!(r.d.act(Action::RemoveWorkspace { id: ids[1].clone() }).workspaces.len(), 2);
    r.d.act(Action::RemoveApp { id: home });
    let s = r.d.act(Action::RemoveWorkspace { id: ids[1].clone() });
    assert_eq!((s.workspaces.len(), s.active), (1, Some(a)));
    let s = r.d.act(Action::RenameWorkspace { id: ids[0].clone(), name: "Studio".into() });
    assert_eq!(s.workspaces[0].name, "Studio");
}
```

2. Then do these steps in `crates/core/src/director/apps.rs`:

   1. Replace the content of `crates/core/src/director/apps.rs`. Use the header and the signatures from "Current state" above. Remove every underscore in front of a parameter name. Change nothing outside this file.
   2. `app(&self, id)` and `app_mut(&mut self, id)`: the app with this id from `self.lib.apps`, or `Err(CoreError::NotFound)`.
   3. `in_workspace(&self, workspace)`: the ids of the apps of this workspace, in the order of `self.lib.apps`.
   4. Add a private `fn workspace_for(&mut self, key: &str) -> Result<Id>`:
      - `key` starts with `new:`: create a workspace with id `self.env.new_id()` and the trimmed name after `new:`. An empty name becomes `Work`. Push it to `self.lib.workspaces` and return its id.
      - Otherwise `key` must be the id of an existing workspace. Return it, or `Err(CoreError::NotFound)`.
   5. `add_app(name, url, service, workspace, share_with)`, in this order:
      - `clean_url(&url)?` first, so a bad address creates nothing. Then `workspace_for`. Then `let id = self.env.new_id();`.
      - `profile` is the `profile` of the app `share_with`, or the new id itself when `share_with` is `None`.
      - An empty trimmed name becomes the host of the address without a leading `www.`.
      - Push an `App` with `notifications: true`, `show_count: true`, `keep_awake: false`, `asleep: false`, `last_url: None`, `was_signed_in: false`. Then call `self.select_app(&id)`.
   6. `edit_app(action)`: take the fields out of `Action::EditApp { .. }`. Any other action returns `Ok(())`.
      - Clean the address, get the workspace with `workspace_for`, and copy the old app.
      - New profile: the profile of `share_with` if given. Otherwise, if another app uses the old profile, `self.env.new_id()`. Otherwise the old profile.
      - Set the name only if the trimmed name is not empty. If the address changed, set it and set `last_url` to `None`. Set `notifications`, `show_count`, `keep_awake` and `workspace`.
      - If the profile changed: set it, set `was_signed_in` to false and `last_url` to `None`, then call `self.close_page(&id)?` and `self.drop_profile_if_unused(&old.profile)?`.
      - If this is the active app, set `self.lib.open_workspace` to its workspace.
   7. `remove_app(id)`: copy the app. Call `self.close_page(id)?`. Remember its position among `in_workspace(&app.workspace)`. Remove it from `lib.apps`, remove its entries from `lib.later`, `self.live` and `self.queue`. Call `self.drop_profile_if_unused(&app.profile)?`. If it was the active app, the new active app is the one now at the same position in that workspace, or the last one there, or `None`.
   8. `move_app(id, index)`: take the app out of `lib.apps`. `index` counts only apps of the same workspace. Insert it in front of the app that is now number `index` there. If `index` is past the end, insert it right after the last app of that workspace. If the workspace has no other app, put it back where it was.
   9. `select_app(id)`: the app must exist. Set its `asleep` to false, make it `active_app`, make its workspace `open_workspace`, set `self.asked = None` and `self.command = 0.0`.
   10. `next_app(back)`: step through `in_workspace` of the open workspace, with wrap-around at both ends, and call `select_app`. If the active app is not in the list, take the first. With no open workspace or no apps, do nothing.
   11. `open_workspace(id)`: an unknown id is `CoreError::NotFound`. If it is already open, do nothing. Otherwise store the current active app in `self.last_in` under the current workspace, then open the new one. The new active app is, in this order: the app in `self.last_in` for this workspace if it is still there, the first app that is not asleep, the first app, `None`. Set `self.asked = None` and `self.command = 0.0`. Do not wake an app here.
   12. `open_workspace_number(number)`: 1 is the first workspace. Any number without a workspace does nothing.
   13. `rename_workspace(id, name)`: unknown id is `CoreError::NotFound`. Ignore an empty trimmed name.
   14. `remove_workspace(id)`: do nothing if it still has apps. If the removed one was open, open the first that is left.

## Acceptance criteria

- THE SYSTEM SHALL hold this rule: two copies stay apart unless shared. (test: "two_copies_stay_apart_unless_shared")
- THE SYSTEM SHALL hold this rule: select next and previous wrap around. (test: "select_next_and_previous_wrap_around")
- THE SYSTEM SHALL hold this rule: workspaces remember their last app. (test: "workspaces_remember_their_last_app")
- THE SYSTEM SHALL hold this rule: move inside a workspace. (test: "move_inside_a_workspace")
- THE SYSTEM SHALL hold this rule: bad address is reported and changes nothing. (test: "bad_address_is_reported_and_changes_nothing")

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T017`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T017`

The last line must be `GATE PASS T017`. If it is `GATE FAIL T017 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T017 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not change `mod.rs`, `snapshot.rs` or another part of the director.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T017`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T017: Implement apps and workspaces
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```

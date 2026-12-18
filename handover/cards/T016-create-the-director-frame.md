# T016: Create the director frame

<!-- BEGIN GENERATED SCOPE -->
| Field | Value |
|---|---|
| Card | T016 (skeleton), phase 3 |
| Depends on | C2 |
| Effort | high |
| Budget | 3 non-test files, ~300 changed lines, 40 turns, 3 fix attempts |
| Requirements | R17 |

**Create:** `crates/core/src/director/snapshot.rs`, `crates/core/src/director/apps.rs`, `crates/core/src/director/pages.rs`, `crates/core/src/director/life.rs`, `crates/core/src/director/attention.rs`, `crates/core/src/director/closing.rs`, `crates/core/tests/common/mod.rs`, `crates/core/tests/director_frame.rs`

**Modify:** `crates/core/src/director/mod.rs`

**Read only:** none

**Forbidden:** every contract file (`crates/core/src/contracts/mod.rs`, `crates/core/src/contracts/model.rs`, `crates/core/src/contracts/engine.rs`, `crates/core/src/contracts/ipc.rs`, `crates/core/src/contracts/fakes.rs`, `src/contracts/ipc.ts`), everything under `handover/` except PROGRESS.md and BLOCKED.md.

**Verify** (run `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T016`):

1. `cargo test --locked -p ingle-core --test director_frame` -> exit 0, output contains `test result: ok. 3 passed`
<!-- END GENERATED SCOPE -->

## Goal

The director compiles, routes every action and signal, saves changes and returns snapshots. Its parts are still empty.

## Context

The director is the only thing that changes state. T017 to T021 fill one part each. Every part is an `impl` block on the same struct.

## Contracts (do not modify)

None beyond the code in the steps.

## Current state

`crates/core/src/director/mod.rs` holds only its first doc comment line.

## Steps

1. Replace the content of `crates/core/src/director/mod.rs` with exactly this content:

```rust
//! The one place that changes state. One call in, engine calls and a snapshot out.
mod apps;
mod attention;
mod closing;
mod life;
mod pages;
mod snapshot;

use crate::badge::Mark;
use crate::contracts::engine::{Engine, Env, Rect, Signal, Store};
use crate::contracts::ipc::{Action, Panel, Snapshot, View};
use crate::contracts::model::{CoreError, Id, Library, Ms, Result};
use crate::crash::CrashLog;
use std::collections::{HashMap, VecDeque};

/// What is true about an app right now. Never saved.
#[derive(Default)]
pub(crate) struct Live {
    /// The engine has a page for this app.
    pub open: bool,
    pub title: String,
    pub url: Option<String>,
    pub title_mark: Option<Mark>,
    /// From `setAppBadge`. Wins over the title.
    pub own_mark: Option<Mark>,
    pub signed_out_at: Option<Ms>,
    pub strip_hidden: bool,
    pub refused: bool,
    pub stopped: bool,
    pub crashes: CrashLog,
}

pub(crate) struct Closing {
    pub waiting: Vec<Id>,
    pub total: usize,
    pub deadline: Ms,
}

pub struct Director<E: Engine, S: Store, V: Env> {
    pub(crate) engine: E,
    pub(crate) store: S,
    pub(crate) env: V,
    pub(crate) lib: Library,
    saved: Library,
    pub(crate) live: HashMap<Id, Live>,
    pub(crate) size: (f64, f64),
    /// A shell page the user asked for: add app or settings.
    pub(crate) asked: Option<View>,
    pub(crate) panel: Option<Panel>,
    pub(crate) command: f64,
    pub(crate) online: bool,
    /// The page that is visible, and where.
    pub(crate) shown: Option<(Id, Rect)>,
    /// Apps to open in the background, one per tick.
    pub(crate) queue: VecDeque<Id>,
    /// Pages that are saving before they go to sleep, with a deadline.
    pub(crate) retiring: HashMap<Id, Ms>,
    pub(crate) closing: Option<Closing>,
    pub(crate) done: bool,
    /// Workspace id to the app last used there.
    pub(crate) last_in: HashMap<Id, Id>,
    pub(crate) ticks: u64,
    pub(crate) badge: u32,
    pub(crate) error: Option<String>,
    last: Option<Snapshot>,
}

impl<E: Engine, S: Store, V: Env> Director<E, S, V> {
    /// Loads the library. `size` is the inner window size in logical pixels.
    pub fn new(engine: E, store: S, env: V, size: (f64, f64)) -> Result<Self> {
        let lib = store.load()?;
        Ok(Director {
            engine,
            store,
            env,
            saved: lib.clone(),
            lib,
            live: HashMap::new(),
            size,
            asked: None,
            panel: None,
            command: 0.0,
            online: true,
            shown: None,
            queue: VecDeque::new(),
            retiring: HashMap::new(),
            closing: None,
            done: false,
            last_in: HashMap::new(),
            ticks: 0,
            badge: 0,
            error: None,
            last: None,
        })
    }

    /// Opens the active page now and queues the others.
    pub fn start(&mut self) -> Snapshot {
        if self.lib.settings.reopen_apps {
            let active = self.lib.active_app.clone();
            self.queue = self
                .lib
                .apps
                .iter()
                .filter(|a| !a.asleep && Some(&a.id) != active.as_ref())
                .map(|a| a.id.clone())
                .collect();
        }
        self.settle();
        self.snapshot()
    }

    pub fn act(&mut self, action: Action) -> Snapshot {
        self.error = None;
        if let Err(e) = self.run(action) {
            self.error = Some(e.to_string());
        }
        self.settle();
        let snapshot = self.snapshot();
        self.last = Some(snapshot.clone());
        snapshot
    }

    /// Some when the shell has something new to draw.
    pub fn signal(&mut self, signal: Signal) -> Option<Snapshot> {
        if let Err(e) = self.receive(signal) {
            self.error = Some(e.to_string());
        }
        self.settle();
        let snapshot = self.snapshot();
        if self.last.as_ref() == Some(&snapshot) {
            return None;
        }
        self.last = Some(snapshot.clone());
        Some(snapshot)
    }

    fn run(&mut self, action: Action) -> Result<()> {
        if self.closing.is_some() && action != Action::QuitNow {
            return Ok(());
        }
        match action {
            Action::Hello => Ok(()),
            Action::AddApp { name, url, service, workspace, share_with } => {
                self.add_app(name, url, service, workspace, share_with)
            }
            Action::EditApp { .. } => self.edit_app(action),
            Action::RemoveApp { id } => self.remove_app(&id),
            Action::MoveApp { id, index } => self.move_app(&id, index),
            Action::SelectApp { id } => self.select_app(&id),
            Action::NextApp { back } => self.next_app(back),
            Action::OpenWorkspace { id } => self.open_workspace(&id),
            Action::OpenWorkspaceNumber { number } => self.open_workspace_number(number),
            Action::RenameWorkspace { id, name } => self.rename_workspace(&id, name),
            Action::RemoveWorkspace { id } => self.remove_workspace(&id),
            Action::Back => self.with_active(|d, id| d.engine.back(id)),
            Action::Forward => self.with_active(|d, id| d.engine.forward(id)),
            Action::Reload => self.with_active(|d, id| d.engine.reload(id)),
            Action::Go { url } => self.go(&url),
            Action::OpenInBrowser => self.open_in_browser(),
            Action::Sleep { id } => self.sleep(&id),
            Action::Wake { id } => self.wake(&id),
            Action::Restart { id } => self.restart(&id),
            Action::SignOut { id } => self.sign_out(&id),
            Action::Command { height } => {
                self.command = height.clamp(0.0, 400.0);
                Ok(())
            }
            Action::Show { view } => {
                self.asked = matches!(view, View::AddApp | View::Settings).then_some(view);
                self.command = 0.0;
                Ok(())
            }
            Action::Panel { panel } => {
                self.panel = panel;
                Ok(())
            }
            Action::DismissStrip => self.dismiss_strip(),
            Action::SaveLater { due } => self.save_later(due),
            Action::OpenSaved { id } => self.open_saved(&id),
            Action::RemoveSaved { id } => {
                self.lib.later.retain(|s| s.id != id);
                Ok(())
            }
            Action::StartQuiet { scope, until } => {
                crate::quiet::start(&mut self.lib.quiet, scope, until);
                Ok(())
            }
            Action::EndQuiet { scope } => {
                crate::quiet::end(&mut self.lib.quiet, &scope);
                Ok(())
            }
            Action::SetSettings { settings } => {
                self.lib.settings = settings;
                Ok(())
            }
            Action::ExportSetup { path } => {
                std::fs::write(path, crate::setup::export(&self.lib)).map_err(CoreError::Io)
            }
            Action::ImportSetup { path } => {
                let text = std::fs::read_to_string(path)?;
                crate::setup::import(&mut self.lib, &text, &self.env).map(|_| ())
            }
            Action::Online { online } => {
                self.online = online;
                Ok(())
            }
            Action::Quit => self.quit(),
            Action::QuitNow => self.finish(),
        }
    }

    fn receive(&mut self, signal: Signal) -> Result<()> {
        match signal {
            Signal::Tick => self.tick(),
            Signal::Title { app, title } => self.title(&app, title),
            Signal::Loaded { app, url } => self.loaded(&app, &url),
            Signal::Report { app, json } => self.report(&app, &json),
            Signal::Crashed { app } => self.crashed(&app),
            Signal::EngineLost => self.engine_lost(),
            Signal::Resized { w, h } => {
                self.size = (w, h);
                Ok(())
            }
            Signal::WindowClose => {
                if self.lib.settings.close_to_tray {
                    self.engine.hide_window()
                } else {
                    self.quit()
                }
            }
        }
    }

    fn tick(&mut self) -> Result<()> {
        self.ticks += 1;
        if self.closing.is_some() {
            return self.closing_tick();
        }
        self.retiring_tick()?;
        self.attention_tick()?;
        self.pages_tick()
    }

    /// Makes the engine match the state, then saves.
    fn settle(&mut self) {
        if self.done {
            return;
        }
        if let Err(e) = self.arrange().and_then(|_| self.update_badge()) {
            self.error = Some(e.to_string());
        }
        if self.lib != self.saved {
            match self.store.save(&self.lib) {
                Ok(()) => self.saved = self.lib.clone(),
                Err(e) => self.error = Some(e.to_string()),
            }
        }
    }

    pub(crate) fn live(&mut self, id: &str) -> &mut Live {
        self.live.entry(id.to_string()).or_default()
    }

    pub(crate) fn with_active(&mut self, f: impl FnOnce(&mut Self, &str) -> Result<()>) -> Result<()> {
        match self.lib.active_app.clone() {
            Some(id) => f(self, &id),
            None => Ok(()),
        }
    }
}
```

2. Create `crates/core/src/director/snapshot.rs` with exactly this content:

```rust
//! Turns the state into what the shell draws.
use super::Director;
use crate::contracts::engine::{Engine, Env, Store};
use crate::contracts::ipc::{AppView, QuietView, SavedView, Snapshot, Status, View, WorkspaceView};
use crate::contracts::model::Scope;

impl<E: Engine, S: Store, V: Env> Director<E, S, V> {
    /// What fills the page area right now.
    pub(crate) fn view(&self) -> View {
        if self.closing.is_some() {
            return View::Closing;
        }
        if let Some(view) = self.asked {
            return view;
        }
        if self.lib.apps.is_empty() {
            return View::FirstRun;
        }
        let Some(app) = self.lib.active_app.as_ref().and_then(|id| self.app(id).ok()) else {
            return View::AddApp;
        };
        if app.asleep {
            return View::Asleep;
        }
        match self.live.get(&app.id) {
            Some(l) if l.stopped => View::Stopped,
            Some(l) if l.refused => View::GoogleRefused,
            _ => View::Page,
        }
    }

    pub(crate) fn snapshot(&self) -> Snapshot {
        let now = self.env.now();
        let workspaces = self
            .lib
            .workspaces
            .iter()
            .map(|w| {
                let apps: Vec<AppView> = self
                    .lib
                    .apps
                    .iter()
                    .filter(|a| a.workspace == w.id)
                    .map(|a| AppView {
                        id: a.id.clone(),
                        name: a.name.clone(),
                        url: a.url.clone(),
                        service: a.service.clone(),
                        status: self.status_of(a),
                        shares_with: self
                            .lib
                            .apps
                            .iter()
                            .filter(|b| b.profile == a.profile && b.id != a.id)
                            .map(|b| b.id.clone())
                            .collect(),
                        notifications: a.notifications,
                        show_count: a.show_count,
                        keep_awake: a.keep_awake,
                    })
                    .collect();
                let count = apps.iter().map(|a| if let Status::Count(n) = a.status { n } else { 0 }).sum();
                WorkspaceView {
                    id: w.id.clone(),
                    name: w.name.clone(),
                    open: self.lib.open_workspace.as_deref() == Some(&w.id),
                    count,
                    dot: apps.iter().any(|a| a.status == Status::Dot),
                    apps,
                }
            })
            .collect();
        let active = self.lib.active_app.as_ref().and_then(|id| self.app(id).ok());
        let live = active.and_then(|a| self.live.get(&a.id));
        let mut later: Vec<SavedView> = self
            .lib
            .later
            .iter()
            .map(|s| SavedView {
                id: s.id.clone(),
                title: s.title.clone(),
                app: s.app.clone(),
                app_name: self.app(&s.app).map(|a| a.name.clone()).unwrap_or_default(),
                saved_at: s.saved_at,
                due: s.due,
                is_back: s.due.is_some_and(|t| t <= now),
            })
            .collect();
        later.sort_by_key(|s| (s.due.is_none(), s.due.unwrap_or(0), -s.saved_at));
        let quiet = self
            .lib
            .quiet
            .iter()
            .map(|r| QuietView {
                name: match &r.scope {
                    Scope::All => "All apps".into(),
                    Scope::App(id) => self.app(id).map(|a| a.name.clone()).unwrap_or_default(),
                    Scope::Workspace(id) => self
                        .lib
                        .workspaces
                        .iter()
                        .find(|w| w.id == *id)
                        .map(|w| format!("Everything in {}", w.name))
                        .unwrap_or_default(),
                },
                scope: r.scope.clone(),
                until: r.until,
            })
            .collect();
        Snapshot {
            workspaces,
            active: active.map(|a| a.id.clone()),
            view: self.view(),
            panel: self.panel,
            strip: self.strip(),
            url: live.and_then(|l| l.url.clone()).or(active.map(|a| a.last_url.clone().unwrap_or(a.url.clone()))),
            title: live.map(|l| l.title.clone()).unwrap_or_default(),
            later,
            quiet,
            settings: self.lib.settings.clone(),
            closing: self.closing.as_ref().map(|c| (c.total - c.waiting.len(), c.total)),
            error: self.error.clone(),
        }
    }
}
```

3. Create `crates/core/src/director/apps.rs` with exactly this content:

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

4. Create `crates/core/src/director/pages.rs` with exactly this content:

```rust
//! Web pages: which one is visible, where, opening and closing.
use super::Director;
use crate::contracts::engine::{Engine, Env, Store};
use crate::contracts::model::Result;

impl<E: Engine, S: Store, V: Env> Director<E, S, V> {
    pub(crate) fn arrange(&mut self) -> Result<()> {
        Ok(())
    }
    pub(crate) fn close_page(&mut self, _id: &str) -> Result<()> {
        Ok(())
    }
    pub(crate) fn go(&mut self, _url: &str) -> Result<()> {
        Ok(())
    }
    pub(crate) fn open_in_browser(&mut self) -> Result<()> {
        Ok(())
    }
    pub(crate) fn sign_out(&mut self, _id: &str) -> Result<()> {
        Ok(())
    }
    pub(crate) fn drop_profile_if_unused(&mut self, _profile: &str) -> Result<()> {
        Ok(())
    }
}
```

5. Create `crates/core/src/director/life.rs` with exactly this content:

```rust
//! The life of a page: sleep, wake, load, crash, time passing.
use super::Director;
use crate::contracts::engine::{Engine, Env, Store};
use crate::contracts::model::Result;

impl<E: Engine, S: Store, V: Env> Director<E, S, V> {
    pub(crate) fn sleep(&mut self, _id: &str) -> Result<()> {
        Ok(())
    }
    pub(crate) fn wake(&mut self, _id: &str) -> Result<()> {
        Ok(())
    }
    pub(crate) fn restart(&mut self, _id: &str) -> Result<()> {
        Ok(())
    }
    pub(crate) fn crashed(&mut self, _id: &str) -> Result<()> {
        Ok(())
    }
    pub(crate) fn loaded(&mut self, _id: &str, _url: &str) -> Result<()> {
        Ok(())
    }
    pub(crate) fn engine_lost(&mut self) -> Result<()> {
        Ok(())
    }
    pub(crate) fn retiring_tick(&mut self) -> Result<()> {
        Ok(())
    }
    pub(crate) fn pages_tick(&mut self) -> Result<()> {
        Ok(())
    }
}
```

6. Create `crates/core/src/director/attention.rs` with exactly this content:

```rust
//! Unread marks, notifications, saved pages that come back.
use super::Director;
use crate::contracts::engine::{Engine, Env, Store};
use crate::contracts::ipc::{Status, Strip};
use crate::contracts::model::{App, Ms, Result};

impl<E: Engine, S: Store, V: Env> Director<E, S, V> {
    pub(crate) fn title(&mut self, _id: &str, _title: String) -> Result<()> {
        Ok(())
    }
    pub(crate) fn report(&mut self, _id: &str, _json: &str) -> Result<()> {
        Ok(())
    }
    pub(crate) fn status_of(&self, _app: &App) -> Status {
        Status::Live
    }
    pub(crate) fn strip(&self) -> Option<Strip> {
        None
    }
    pub(crate) fn dismiss_strip(&mut self) -> Result<()> {
        Ok(())
    }
    pub(crate) fn update_badge(&mut self) -> Result<()> {
        Ok(())
    }
    pub(crate) fn save_later(&mut self, _due: Option<Ms>) -> Result<()> {
        Ok(())
    }
    pub(crate) fn open_saved(&mut self, _id: &str) -> Result<()> {
        Ok(())
    }
    pub(crate) fn attention_tick(&mut self) -> Result<()> {
        Ok(())
    }
}
```

7. Create `crates/core/src/director/closing.rs` with exactly this content:

```rust
//! Safe close: every page gets a moment to save before the process ends.
use super::Director;
use crate::contracts::engine::{Engine, Env, Store};
use crate::contracts::model::Result;

impl<E: Engine, S: Store, V: Env> Director<E, S, V> {
    pub(crate) fn quit(&mut self) -> Result<()> {
        Ok(())
    }
    pub(crate) fn closing_tick(&mut self) -> Result<()> {
        Ok(())
    }
    pub(crate) fn finish(&mut self) -> Result<()> {
        Ok(())
    }
}
```

8. Create `crates/core/tests/common/mod.rs` with exactly this content:

```rust
//! A director with fake ports, shared by the director tests.
#![allow(dead_code)]
use ingle_core::contracts::engine::Signal;
use ingle_core::contracts::fakes::{FakeEngine, FakeEnv, FakeStore};
use ingle_core::contracts::ipc::{Action, AppView, Snapshot, Status};
use ingle_core::director::Director;

pub struct Rig {
    pub d: Director<FakeEngine, FakeStore, FakeEnv>,
    pub engine: FakeEngine,
    pub store: FakeStore,
    pub env: FakeEnv,
}

/// A window of 1280 x 768 and an empty library. The clock stands at 1000.
pub fn rig() -> Rig {
    let (engine, store, env) = (FakeEngine::default(), FakeStore::default(), FakeEnv::default());
    env.time.set(1000);
    let d = Director::new(engine.clone(), store.clone(), env.clone(), (1280.0, 768.0)).unwrap();
    Rig { d, engine, store, env }
}

impl Rig {
    /// Adds an app in workspace "Work" (created on first use) and returns its id.
    pub fn add(&mut self, name: &str, url: &str) -> String {
        let work = self.snap().workspaces.first().map(|w| w.id.clone());
        self.add_in(&work.unwrap_or("new:Work".into()), name, url, None)
    }
    pub fn add_in(&mut self, workspace: &str, name: &str, url: &str, service: Option<&str>) -> String {
        let s = self.d.act(Action::AddApp {
            name: name.into(),
            url: url.into(),
            service: service.map(|s| s.into()),
            workspace: workspace.into(),
            share_with: None,
        });
        assert_eq!(s.error, None);
        s.active.unwrap()
    }
    pub fn snap(&mut self) -> Snapshot {
        self.d.act(Action::Hello)
    }
    pub fn view_of(&mut self, id: &str) -> AppView {
        let s = self.snap();
        s.workspaces.iter().flat_map(|w| &w.apps).find(|a| a.id == id).unwrap().clone()
    }
    pub fn status(&mut self, id: &str) -> Status {
        self.view_of(id).status
    }
    pub fn loaded(&mut self, id: &str, url: &str) {
        self.d.signal(Signal::Loaded { app: id.into(), url: url.into() });
    }
    pub fn title(&mut self, id: &str, title: &str) {
        self.d.signal(Signal::Title { app: id.into(), title: title.into() });
    }
    pub fn tick(&mut self, ms: i64) {
        self.env.time.set(self.env.time.get() + ms);
        self.d.signal(Signal::Tick);
    }
}
```

9. Create `crates/core/tests/director_frame.rs` with exactly this content:

```rust
mod common;
use common::rig;
use ingle_core::contracts::ipc::{Action, Panel, View};

#[test]
fn an_empty_library_starts_with_the_first_run() {
    let mut r = rig();
    let s = r.d.start();
    assert_eq!((s.view, s.active, s.workspaces.len()), (View::FirstRun, None, 0));
}

#[test]
fn shell_pages_and_panels_are_remembered() {
    let mut r = rig();
    assert_eq!(r.d.act(Action::Show { view: View::Settings }).view, View::Settings);
    assert_eq!(r.d.act(Action::Panel { panel: Some(Panel::Quiet) }).panel, Some(Panel::Quiet));
    assert_eq!(r.d.act(Action::Show { view: View::Page }).view, View::FirstRun);
}

#[test]
fn changes_are_saved_once() {
    let mut r = rig();
    r.snap();
    assert_eq!(r.store.saves.get(), 0);
    let mut settings = r.snap().settings;
    settings.rail = true;
    r.d.act(Action::SetSettings { settings });
    r.snap();
    assert_eq!(r.store.saves.get(), 1);
}
```

Warnings about unused code are expected until T021.

## Acceptance criteria

- THE SYSTEM SHALL hold this rule: an empty library starts with the first run. (test: "an_empty_library_starts_with_the_first_run")
- THE SYSTEM SHALL hold this rule: shell pages and panels are remembered. (test: "shell_pages_and_panels_are_remembered")
- THE SYSTEM SHALL hold this rule: changes are saved once. (test: "changes_are_saved_once")

## Verify

Run one of these two commands. Both do the same checks:

- `node handover/ide.mjs check T016`
- `powershell -NoProfile -ExecutionPolicy Bypass -File handover/verify.ps1 -Card T016`

The last line must be `GATE PASS T016`. If it is `GATE FAIL T016 scope`, you changed a file that is not in your list: undo that change. If it is `GATE FAIL T016 verify-<n>`, read the log it names, fix only your files, and run it again.

## Do NOT

- Do not fill in the empty methods. Their cards come next.
- Do not edit any contract file, lock file, or file under `handover/` except the two ledgers.
- Do not add, remove or update a dependency.
- Do not delete, skip or weaken a test.

## Done when

- The gate prints `GATE PASS T016`.
- No file outside the scope block changed.
- Your report is appended to `handover/PROGRESS.md`.

## Report

Append to `handover/PROGRESS.md` under `## Log`:

```markdown
### T016: Create the director frame
- Result: GATE PASS | GATE FAIL <step>
- Files changed: <list>
- Commands run: <command> -> <result>
- Deviations: none | <each choice the card did not dictate>
- Learnings: none | <one line>
```

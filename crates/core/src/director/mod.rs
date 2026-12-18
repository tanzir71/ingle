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
use crate::contracts::model::{CoreError, Id, KeptCookie, Library, Ms, Result};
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
    /// Last successful snapshot per profile. A failed read blocks replacement until recovery.
    cookie_snapshots: HashMap<Id, Vec<KeptCookie>>,
    cookie_errors: HashMap<Id, String>,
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
            cookie_snapshots: HashMap::new(),
            cookie_errors: HashMap::new(),
            ticks: 0,
            badge: 0,
            error: None,
            last: None,
        })
    }

    /// Opens the active page now and queues the others.
    pub fn start(&mut self) -> Snapshot {
        self.restore_selection();
        // Migrate the old single-open layout once. An explicit all-collapsed layout is valid.
        for w in &mut self.lib.workspaces {
            w.expanded.get_or_insert(self.lib.open_workspace.as_ref() == Some(&w.id));
        }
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
            Action::CreateWorkspace { name } => self.create_workspace(&name),
            Action::OpenWorkspace { id } => self.open_workspace(&id),
            Action::ToggleWorkspace { id } => self.toggle_workspace(&id),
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
                self.panel = None;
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
                if self.lib.settings.keep_short_cookies && !settings.keep_short_cookies {
                    self.cookie_snapshots.clear();
                }
                self.lib.settings = settings;
                Ok(())
            }
            Action::ExportSetup { path } => {
                std::fs::write(path, crate::setup::export(&self.lib)).map_err(CoreError::Io)
            }
            Action::ImportSetup { path } => {
                let text = std::fs::read_to_string(path)?;
                let first = self.lib.workspaces.len();
                crate::setup::import(&mut self.lib, &text, &self.env)?;
                if let Some(id) = self.lib.workspaces.get(first).map(|w| w.id.clone()) {
                    self.open_workspace(&id)?;
                }
                Ok(())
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
            Signal::PopupRefused { app } => {
                if let Some(page) = self.live.get_mut(&app).filter(|p| p.open) {
                    page.refused = true;
                }
                Ok(())
            }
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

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
        if self.lib.workspaces.is_empty() {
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
                    expanded: w.expanded.unwrap_or(self.lib.open_workspace.as_ref() == Some(&w.id)),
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
            error: self.error.clone().or_else(|| {
                if self.lib.settings.keep_short_cookies {
                    self.cookie_errors.values().next().cloned()
                } else {
                    None
                }
            }),
        }
    }
}

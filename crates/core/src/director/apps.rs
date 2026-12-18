//! Apps and workspaces: add, edit, remove, order, select.
use super::Director;
use crate::contracts::engine::{Engine, Env, Store};
use crate::contracts::ipc::Action;
use crate::contracts::model::{App, CoreError, Id, Result, Scope, Workspace};
use crate::site::clean_url;

impl<E: Engine, S: Store, V: Env> Director<E, S, V> {
    pub(crate) fn app(&self, id: &str) -> Result<&App> {
        self.lib.apps.iter().find(|a| a.id == id).ok_or(CoreError::NotFound)
    }
    pub(crate) fn app_mut(&mut self, id: &str) -> Result<&mut App> {
        self.lib.apps.iter_mut().find(|a| a.id == id).ok_or(CoreError::NotFound)
    }
    pub(crate) fn in_workspace(&self, workspace: &str) -> Vec<Id> {
        self.lib.apps.iter().filter(|a| a.workspace == workspace).map(|a| a.id.clone()).collect()
    }
    fn workspace_for(&mut self, key: &str) -> Result<Id> {
        if let Some(rest) = key.strip_prefix("new:") {
            let trimmed = rest.trim();
            let name = if trimmed.is_empty() { "Work".to_string() } else { trimmed.to_string() };
            let id = self.env.new_id();
            self.lib.workspaces.push(Workspace { id: id.clone(), name, expanded: Some(true) });
            return Ok(id);
        }
        if self.lib.workspaces.iter().any(|w| w.id == key) {
            Ok(key.to_string())
        } else {
            Err(CoreError::NotFound)
        }
    }
    pub(crate) fn create_workspace(&mut self, name: &str) -> Result<()> {
        if name.trim().is_empty() {
            return Ok(());
        }
        let id = self.workspace_for(&format!("new:{name}"))?;
        self.open_workspace(&id)
    }

    pub(crate) fn toggle_workspace(&mut self, id: &str) -> Result<()> {
        let w = self.lib.workspaces.iter_mut().find(|w| w.id == id).ok_or(CoreError::NotFound)?;
        w.expanded = Some(!w.expanded.unwrap_or(self.lib.open_workspace.as_deref() == Some(id)));
        Ok(())
    }

    // Restore selection without waking an app or changing sidebar visibility.
    pub(crate) fn restore_selection(&mut self) {
        if let Some(active) = self.lib.active_app.as_ref().and_then(|id| self.app(id).ok()) {
            self.lib.open_workspace = Some(active.workspace.clone());
            return;
        }
        self.lib.active_app = None;
        let open = self.lib.open_workspace.take();
        if let Some(w) =
            self.lib.workspaces.iter().find(|w| Some(&w.id) == open.as_ref()).or_else(|| self.lib.workspaces.first())
        {
            let id = w.id.clone();
            let _ = self.open_workspace(&id);
        }
    }

    pub(crate) fn add_app(
        &mut self,
        name: String,
        url: String,
        service: Option<String>,
        workspace: String,
        share_with: Option<Id>,
    ) -> Result<()> {
        let url = clean_url(&url)?;
        let workspace = self.workspace_for(&workspace)?;
        let id = self.env.new_id();
        let profile = match share_with {
            Some(other) => self.app(&other)?.profile.clone(),
            None => id.clone(),
        };
        let trimmed = name.trim();
        let name = if trimmed.is_empty() {
            let host = url.host_str().unwrap_or("");
            host.strip_prefix("www.").unwrap_or(host).to_string()
        } else {
            trimmed.to_string()
        };
        self.lib.apps.push(App {
            id: id.clone(),
            workspace,
            name,
            url: url.as_str().to_string(),
            service,
            profile,
            notifications: true,
            show_count: true,
            keep_awake: false,
            asleep: false,
            last_url: None,
            was_signed_in: false,
        });
        self.select_app(&id)
    }
    pub(crate) fn edit_app(&mut self, action: Action) -> Result<()> {
        let Action::EditApp { id, name, url, workspace, share_with, notifications, show_count, keep_awake } = action
        else {
            return Ok(());
        };
        let url = clean_url(&url)?;
        let workspace = self.workspace_for(&workspace)?;
        let old = self.app(&id)?.clone();
        let profile = match share_with {
            Some(other) => self.app(&other)?.profile.clone(),
            None => {
                let shared = self.lib.apps.iter().any(|a| a.id != id && a.profile == old.profile);
                if shared {
                    self.env.new_id()
                } else {
                    old.profile.clone()
                }
            }
        };
        let trimmed_name = name.trim().to_string();
        {
            let app = self.app_mut(&id)?;
            if !trimmed_name.is_empty() {
                app.name = trimmed_name;
            }
            if url.as_str() != app.url {
                app.url = url.as_str().to_string();
                app.last_url = None;
            }
            app.notifications = notifications;
            app.show_count = show_count;
            app.keep_awake = keep_awake;
            app.workspace = workspace.clone();
        }
        if profile != old.profile {
            {
                let app = self.app_mut(&id)?;
                app.profile = profile;
                app.was_signed_in = false;
                app.last_url = None;
            }
            self.close_page(&id)?;
            self.drop_profile_if_unused(&old.profile)?;
        }
        if self.lib.active_app.as_deref() == Some(id.as_str()) {
            self.lib.open_workspace = Some(workspace);
        }
        Ok(())
    }
    pub(crate) fn remove_app(&mut self, id: &str) -> Result<()> {
        let app = self.app(id)?.clone();
        self.close_page(id)?;
        let position = self.in_workspace(&app.workspace).iter().position(|x| x == id);
        self.lib.apps.retain(|a| a.id != id);
        self.lib.later.retain(|s| s.app != id);
        crate::quiet::end(&mut self.lib.quiet, &Scope::App(id.to_string()));
        self.last_in.retain(|_, app| app != id);
        self.live.remove(id);
        self.queue.retain(|x| x != id);
        self.drop_profile_if_unused(&app.profile)?;
        if self.lib.active_app.as_deref() == Some(id) {
            let list = self.in_workspace(&app.workspace);
            let next = match position {
                Some(pos) if pos < list.len() => Some(list[pos].clone()),
                _ => list.last().cloned(),
            };
            self.lib.active_app = next;
        }
        Ok(())
    }
    pub(crate) fn move_app(&mut self, id: &str, index: usize) -> Result<()> {
        let original = self.lib.apps.iter().position(|a| a.id == id).ok_or(CoreError::NotFound)?;
        let app = self.lib.apps.remove(original);
        let positions: Vec<usize> =
            self.lib.apps.iter().enumerate().filter(|(_, a)| a.workspace == app.workspace).map(|(i, _)| i).collect();
        let at = if positions.is_empty() {
            original.min(self.lib.apps.len())
        } else if index < positions.len() {
            positions[index]
        } else {
            positions[positions.len() - 1] + 1
        };
        self.lib.apps.insert(at, app);
        Ok(())
    }
    pub(crate) fn select_app(&mut self, id: &str) -> Result<()> {
        let workspace = self.app(id)?.workspace.clone();
        self.remember_active();
        self.app_mut(id)?.asleep = false;
        self.lib.active_app = Some(id.to_string());
        self.lib.open_workspace = Some(workspace);
        self.asked = None;
        self.command = 0.0;
        Ok(())
    }
    pub(crate) fn next_app(&mut self, back: bool) -> Result<()> {
        let Some(open) = self.lib.open_workspace.clone() else {
            return Ok(());
        };
        let list = self.in_workspace(&open);
        if list.is_empty() {
            return Ok(());
        }
        let next = match self.lib.active_app.as_ref().and_then(|a| list.iter().position(|x| x == a)) {
            Some(i) if back => (i + list.len() - 1) % list.len(),
            Some(i) => (i + 1) % list.len(),
            None => 0,
        };
        let id = list[next].clone();
        self.select_app(&id)
    }
    fn remember_active(&mut self) {
        if let (Some(old), Some(active)) = (&self.lib.open_workspace, &self.lib.active_app) {
            self.last_in.insert(old.clone(), active.clone());
        }
    }
    pub(crate) fn open_workspace(&mut self, id: &str) -> Result<()> {
        if !self.lib.workspaces.iter().any(|w| w.id == id) {
            return Err(CoreError::NotFound);
        }
        self.panel = None;
        self.remember_active();
        let apps = self.in_workspace(id);
        let remembered = self.last_in.get(id).filter(|x| apps.contains(x)).cloned();
        let chosen = remembered
            .or_else(|| self.lib.apps.iter().find(|a| a.workspace == id && !a.asleep).map(|a| a.id.clone()))
            .or_else(|| apps.first().cloned());
        self.lib.open_workspace = Some(id.to_string());
        self.lib.active_app = chosen;
        self.asked = None;
        self.command = 0.0;
        Ok(())
    }
    pub(crate) fn open_workspace_number(&mut self, number: usize) -> Result<()> {
        let Some(index) = number.checked_sub(1) else {
            return Ok(());
        };
        if let Some(id) = self.lib.workspaces.get(index).map(|w| w.id.clone()) {
            self.open_workspace(&id)?;
        }
        Ok(())
    }
    pub(crate) fn rename_workspace(&mut self, id: &str, name: String) -> Result<()> {
        let workspace = self.lib.workspaces.iter_mut().find(|w| w.id == id).ok_or(CoreError::NotFound)?;
        let trimmed = name.trim();
        if !trimmed.is_empty() {
            workspace.name = trimmed.to_string();
        }
        Ok(())
    }
    pub(crate) fn remove_workspace(&mut self, id: &str) -> Result<()> {
        if self.lib.apps.iter().any(|a| a.workspace == id) {
            return Ok(());
        }
        let was_open = self.lib.open_workspace.as_deref() == Some(id);
        self.lib.workspaces.retain(|w| w.id != id);
        self.last_in.remove(id);
        crate::quiet::end(&mut self.lib.quiet, &Scope::Workspace(id.to_string()));
        if was_open {
            let first = self.lib.workspaces.first().map(|w| w.id.clone());
            match first {
                Some(next) => self.open_workspace(&next)?,
                None => self.lib.open_workspace = None,
            }
        }
        Ok(())
    }
}

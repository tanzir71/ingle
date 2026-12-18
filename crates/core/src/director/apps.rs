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

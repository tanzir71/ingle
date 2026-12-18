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

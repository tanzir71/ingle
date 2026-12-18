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

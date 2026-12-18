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

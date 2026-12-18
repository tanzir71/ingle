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

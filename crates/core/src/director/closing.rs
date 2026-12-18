//! Safe close: every page gets a moment to save before the process ends.
use super::{Closing, Director};
use crate::contracts::engine::{Engine, Env, Store};
use crate::contracts::model::Result;
use crate::director::pages::{BLANK, SAVE_TIME};

impl<E: Engine, S: Store, V: Env> Director<E, S, V> {
    pub(crate) fn quit(&mut self) -> Result<()> {
        if self.closing.is_some() {
            return Ok(());
        }
        let open: Vec<String> =
            self.lib.apps.iter().map(|a| a.id.clone()).filter(|id| self.live.get(id).is_some_and(|l| l.open)).collect();
        for id in &open {
            // A failure here must never block the exit.
            let _ = self.keep_cookies(id);
        }
        if !self.lib.settings.safe_close || open.is_empty() {
            return self.finish();
        }
        for id in &open {
            let _ = self.engine.go(id, BLANK);
        }
        self.closing = Some(Closing { total: open.len(), waiting: open, deadline: self.env.now() + SAVE_TIME });
        Ok(())
    }

    pub(crate) fn closing_tick(&mut self) -> Result<()> {
        let over = self.closing.as_ref().is_some_and(|c| c.waiting.is_empty() || c.deadline <= self.env.now());
        if over {
            self.finish()
        } else {
            Ok(())
        }
    }

    /// Closes what is left and ends the process. Runs once.
    pub(crate) fn finish(&mut self) -> Result<()> {
        if self.done {
            return Ok(());
        }
        self.done = true;
        let open: Vec<String> =
            self.lib.apps.iter().map(|a| a.id.clone()).filter(|id| self.live.get(id).is_some_and(|l| l.open)).collect();
        for id in open {
            let _ = self.engine.close(&id);
        }
        let _ = self.store.save(&self.lib);
        self.engine.exit()
    }
}

//! The life of a page: sleep, wake, load, crash, time passing.
use super::{Director, Live};
use crate::catalog;
use crate::contracts::engine::{Engine, Env, Store};
use crate::contracts::model::Result;
use crate::crash::Verdict;
use crate::director::pages::{BLANK, SAVE_TIME};
use crate::signin::{page_kind, PageKind};
use url::Url;

const POLL_EVERY: u64 = 4;
const KEEP_COOKIES_EVERY: u64 = 600;

impl<E: Engine, S: Store, V: Env> Director<E, S, V> {
    /// Lets the page save, then closes it. The last address stays.
    pub(crate) fn sleep(&mut self, id: &str) -> Result<()> {
        self.app_mut(id)?.asleep = true;
        self.queue.retain(|q| q != id);
        if !self.live(id).open {
            return Ok(());
        }
        self.keep_cookies(id)?;
        self.engine.hide(id)?;
        self.engine.go(id, BLANK)?;
        if self.shown.as_ref().is_some_and(|(s, _)| s == id) {
            self.shown = None;
            self.engine.focus_shell()?;
        }
        self.live.insert(id.to_string(), Live::default());
        let deadline = self.env.now() + SAVE_TIME;
        self.retiring.insert(id.to_string(), deadline);
        Ok(())
    }

    pub(crate) fn wake(&mut self, id: &str) -> Result<()> {
        self.app_mut(id)?.asleep = false;
        Ok(())
    }

    pub(crate) fn restart(&mut self, id: &str) -> Result<()> {
        self.app(id)?;
        self.close_page(id)
    }

    pub(crate) fn keep_cookies(&mut self, id: &str) -> Result<()> {
        if !self.lib.settings.keep_short_cookies {
            return Ok(());
        }
        let profile = self.app(id)?.profile.clone();
        let cookies = self.engine.short_cookies(id)?;
        self.store.save_cookies(&profile, &cookies)
    }

    pub(crate) fn loaded(&mut self, id: &str, url: &str) -> Result<()> {
        if url == BLANK {
            if let Some(c) = &mut self.closing {
                c.waiting.retain(|w| w != id);
            } else if self.retiring.remove(id).is_some() {
                self.engine.close(id)?;
            }
            return Ok(());
        }
        let Ok(page) = Url::parse(url) else {
            return Ok(());
        };
        let now = self.env.now();
        let app = self.app(id)?.clone();
        let Ok(home) = Url::parse(&app.url) else {
            return Ok(());
        };
        let hints = app.service.as_deref().and_then(catalog::find).map_or(vec![], |s| s.sign_in.clone());
        let kind = page_kind(&page, &home, &hints);
        let live = self.live(id);
        live.url = Some(url.to_string());
        match kind {
            PageKind::App => {
                live.signed_out_at = None;
                live.strip_hidden = false;
                live.refused = false;
                let app = self.app_mut(id)?;
                app.was_signed_in = true;
                app.last_url = Some(url.to_string());
            }
            PageKind::SignIn => {
                live.title_mark = None;
                live.own_mark = None;
                if app.was_signed_in && live.signed_out_at.is_none() {
                    live.signed_out_at = Some(now);
                }
            }
            PageKind::GoogleRefused => live.refused = true,
            PageKind::Elsewhere => {}
        }
        Ok(())
    }

    pub(crate) fn crashed(&mut self, id: &str) -> Result<()> {
        if let Some(c) = &mut self.closing {
            c.waiting.retain(|w| w != id);
            return Ok(());
        }
        if self.app(id).is_err() || !self.live(id).open {
            return Ok(());
        }
        let now = self.env.now();
        match self.live(id).crashes.record(now) {
            Verdict::Reload => self.engine.reload(id),
            Verdict::Stop => {
                self.close_page(id)?;
                self.live(id).stopped = true;
                Ok(())
            }
        }
    }

    /// Every page is gone: forget them and open them again, the active one first.
    pub(crate) fn engine_lost(&mut self) -> Result<()> {
        self.shown = None;
        self.retiring.clear();
        let open: Vec<String> =
            self.lib.apps.iter().map(|a| a.id.clone()).filter(|id| self.live.get(id).is_some_and(|l| l.open)).collect();
        for id in &open {
            self.engine.close(id)?;
            self.live(id).open = false;
        }
        self.queue = open.into();
        Ok(())
    }

    pub(crate) fn retiring_tick(&mut self) -> Result<()> {
        let now = self.env.now();
        let late: Vec<String> = self.retiring.iter().filter(|(_, t)| **t <= now).map(|(id, _)| id.clone()).collect();
        for id in late {
            self.retiring.remove(&id);
            self.engine.close(&id)?;
        }
        Ok(())
    }

    /// Opens one queued page per tick, polls pages every 2 s, keeps cookies every 5 min.
    pub(crate) fn pages_tick(&mut self) -> Result<()> {
        if let Some(id) = self.queue.pop_front() {
            let awake = self.app(&id).is_ok_and(|a| !a.asleep);
            if awake && !self.live(&id).open {
                self.open_page(&id)?;
            }
        }
        let open: Vec<String> = self.live.iter().filter(|(_, l)| l.open).map(|(id, _)| id.clone()).collect();
        for id in open {
            if self.ticks.is_multiple_of(POLL_EVERY) {
                self.engine.poll(&id)?;
            }
            if self.ticks.is_multiple_of(KEEP_COOKIES_EVERY) {
                self.keep_cookies(&id)?;
            }
        }
        Ok(())
    }
}

//! Web pages: which one is visible, where, opening and closing.
use super::{Director, Live};
use crate::contracts::engine::{Engine, Env, PageSpec, Store};
use crate::contracts::ipc::View;
use crate::contracts::model::{Ms, Result};
use crate::layout::{page_rect, Frame};
use crate::site::clean_url;

pub(crate) const BLANK: &str = "about:blank";
pub(crate) const SAVE_TIME: Ms = 3000;

impl<E: Engine, S: Store, V: Env> Director<E, S, V> {
    /// Makes the visible page match the state. Safe to call at any time.
    pub(crate) fn arrange(&mut self) -> Result<()> {
        let want = match self.view() {
            View::Page => self.lib.active_app.clone(),
            _ => None,
        };
        let old = self.shown.as_ref().map(|(id, _)| id.clone());
        if old != want {
            if let Some(id) = old {
                if self.live(&id).open {
                    self.engine.hide(&id)?;
                }
                self.shown = None;
                if want.is_none() {
                    self.engine.focus_shell()?;
                }
            }
        }
        let Some(id) = want else {
            return Ok(());
        };
        if self.retiring.contains_key(&id) {
            return Ok(());
        }
        let rect = page_rect(&Frame {
            window_w: self.size.0,
            window_h: self.size.1,
            rail: self.lib.settings.rail,
            panel: self.panel.is_some(),
            strip: self.strip().is_some(),
            command: self.command,
        });
        if !self.live(&id).open {
            self.open_page(&id)?;
            self.shown = None;
        }
        match &self.shown {
            None => self.engine.show(&id, rect)?,
            Some((_, r)) if *r != rect => self.engine.place(&id, rect)?,
            Some(_) => {}
        }
        self.shown = Some((id, rect));
        Ok(())
    }

    /// Creates the hidden page with its own sign-in, at the address it was left on.
    pub(crate) fn open_page(&mut self, id: &str) -> Result<()> {
        let app = self.app(id)?.clone();
        // Never replay an older snapshot into a profile already in use.
        let shared = self.lib.apps.iter().any(|other| {
            other.profile == app.profile
                && (self.live.get(&other.id).is_some_and(|l| l.open) || self.retiring.contains_key(&other.id))
        });
        let cookies = if self.lib.settings.keep_short_cookies && !shared {
            match self.store.load_cookies(&app.profile) {
                Ok(cookies) => {
                    self.cookie_errors.remove(&app.profile);
                    self.cookie_snapshots.insert(app.profile.clone(), cookies.clone());
                    cookies
                }
                Err(error) => {
                    self.cookie_errors.insert(
                        app.profile.clone(),
                        format!("{} · {error}. Check your keychain and restart Ingle.", app.name),
                    );
                    vec![]
                }
            }
        } else {
            vec![]
        };
        let rect = page_rect(&Frame {
            window_w: self.size.0,
            window_h: self.size.1,
            rail: self.lib.settings.rail,
            panel: false,
            strip: false,
            command: 0.0,
        });
        let url = app.last_url.unwrap_or(app.url);
        self.engine.open(&PageSpec { app: app.id, profile: app.profile, url, rect, cookies })?;
        let live = self.live(id);
        live.open = true;
        live.stopped = false;
        self.queue.retain(|q| q != id);
        Ok(())
    }

    /// Destroys the page at once. Use `sleep` when the app has time to save.
    pub(crate) fn close_page(&mut self, id: &str) -> Result<()> {
        if self.retiring.remove(id).is_some() || self.live(id).open {
            self.engine.close(id)?;
        }
        if self.shown.as_ref().is_some_and(|(s, _)| s == id) {
            self.shown = None;
        }
        self.live.insert(id.to_string(), Live::default());
        Ok(())
    }

    pub(crate) fn go(&mut self, url: &str) -> Result<()> {
        let url = clean_url(url)?.to_string();
        self.asked = None;
        self.command = 0.0;
        self.with_active(|d, id| {
            if d.live(id).open {
                d.engine.go(id, &url)
            } else {
                d.app_mut(id)?.last_url = Some(url);
                Ok(())
            }
        })
    }

    pub(crate) fn open_in_browser(&mut self) -> Result<()> {
        self.with_active(|d, id| {
            d.refresh_url(id)?;
            let app = d.app(id)?.clone();
            let refused = d.live(id).refused;
            let here = d.live(id).url.clone().filter(|_| !refused);
            d.engine.open_in_browser(&here.unwrap_or(app.url))
        })
    }

    /// Gives this app, and every app that shares its sign-in, a fresh empty profile.
    pub(crate) fn sign_out(&mut self, id: &str) -> Result<()> {
        let old = self.app(id)?.profile.clone();
        let fresh = self.env.new_id();
        let ids: Vec<String> = self.lib.apps.iter().filter(|a| a.profile == old).map(|a| a.id.clone()).collect();
        for other in &ids {
            self.close_page(other)?;
            let app = self.app_mut(other)?;
            app.profile = fresh.clone();
            app.was_signed_in = false;
            app.last_url = None;
        }
        self.drop_profile_if_unused(&old)
    }

    pub(crate) fn drop_profile_if_unused(&mut self, profile: &str) -> Result<()> {
        if self.lib.apps.iter().any(|a| a.profile == profile) {
            return Ok(());
        }
        self.cookie_snapshots.remove(profile);
        self.cookie_errors.remove(profile);
        self.store.forget_cookies(profile)?;
        self.engine.clear_profile(profile)
    }
}

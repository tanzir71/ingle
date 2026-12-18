//! Unread marks, notifications, saved pages that come back.
use super::Director;
use crate::badge::{read_title, Mark};
use crate::catalog;
use crate::contracts::engine::{Engine, Env, Store};
use crate::contracts::ipc::{Status, Strip};
use crate::contracts::model::{App, CoreError, Ms, Result, Saved};
use crate::quiet;
use crate::report;

impl<E: Engine, S: Store, V: Env> Director<E, S, V> {
    pub(crate) fn title(&mut self, id: &str, title: String) -> Result<()> {
        let app = self.app(id)?.clone();
        let place = app.service.as_deref().and_then(catalog::find).map(|s| s.badge.as_str()).unwrap_or("start");
        let mark = if place == "none" { Mark::Nothing } else { read_title(&title, place == "anywhere") };
        let live = self.live(id);
        live.title = title;
        live.title_mark = Some(mark);
        Ok(())
    }
    pub(crate) fn report(&mut self, id: &str, json: &str) -> Result<()> {
        let parsed = report::parse(json);
        let app = self.app(id)?.clone();
        if let Some(badge) = parsed.badge {
            self.live(id).own_mark = Some(badge);
        }
        let now = self.env.now();
        if app.notifications && !quiet::is_quiet(&self.lib.quiet, &app, now) {
            for note in &parsed.notes {
                self.engine.notify(&format!("{}: {}", app.name, note.title), &note.body)?;
            }
        }
        Ok(())
    }
    pub(crate) fn mark_of(&self, app: &App) -> Mark {
        if !app.show_count {
            return Mark::Nothing;
        }
        match self.live.get(&app.id) {
            Some(live) => live.own_mark.or(live.title_mark).unwrap_or(Mark::Nothing),
            None => Mark::Nothing,
        }
    }
    pub(crate) fn status_of(&self, app: &App) -> Status {
        if let Some(live) = self.live.get(&app.id) {
            if live.stopped {
                return Status::Stopped;
            }
            if live.signed_out_at.is_some() || live.refused {
                return Status::SignIn;
            }
        }
        if app.asleep {
            return Status::Asleep;
        }
        match self.mark_of(app) {
            Mark::Count(n) => return Status::Count(n),
            Mark::Dot => return Status::Dot,
            Mark::Nothing => {}
        }
        if quiet::is_quiet(&self.lib.quiet, app, self.env.now()) {
            return Status::Quiet;
        }
        Status::Live
    }
    pub(crate) fn strip(&self) -> Option<Strip> {
        if !self.online {
            return Some(Strip::Offline);
        }
        if self.view() != crate::contracts::ipc::View::Page {
            return None;
        }
        let app = self.lib.active_app.as_ref().and_then(|id| self.app(id).ok())?;
        let live = self.live.get(&app.id)?;
        if let Some(at) = live.signed_out_at {
            if !live.strip_hidden {
                return Some(Strip::SignedOut(at));
            }
        }
        None
    }
    pub(crate) fn dismiss_strip(&mut self) -> Result<()> {
        if let Some(id) = self.lib.active_app.clone() {
            self.live(&id).strip_hidden = true;
        }
        Ok(())
    }
    pub(crate) fn update_badge(&mut self) -> Result<()> {
        let sum: u32 = self.lib.apps.iter().map(|a| if let Status::Count(n) = self.status_of(a) { n } else { 0 }).sum();
        if sum != self.badge {
            self.badge = sum;
            self.engine.set_badge(sum)?;
        }
        Ok(())
    }
    pub(crate) fn save_later(&mut self, due: Option<Ms>) -> Result<()> {
        let id = self.lib.active_app.clone().ok_or(CoreError::NotFound)?;
        let app = self.app(&id)?.clone();
        self.refresh_url(&id)?;
        let (live_url, live_title) = {
            let live = self.live(&id);
            (live.url.clone(), live.title.trim().to_string())
        };
        let url = live_url.unwrap_or_else(|| app.url.clone());
        let title = if live_title.is_empty() { app.name } else { live_title };
        let saved =
            Saved { id: self.env.new_id(), app: id, title, url, saved_at: self.env.now(), due, announced: false };
        self.lib.later.push(saved);
        Ok(())
    }
    pub(crate) fn open_saved(&mut self, id: &str) -> Result<()> {
        let item = self.lib.later.iter().position(|s| s.id == id).ok_or(CoreError::NotFound)?;
        let saved = self.lib.later[item].clone();
        crate::site::clean_url(&saved.url)?;
        self.select_app(&saved.app)?;
        if self.retiring.contains_key(&saved.app) {
            // Queue the address for wake, but keep the bookmark until the page can open.
            return self.go(&saved.url);
        }
        if self.live(&saved.app).stopped || self.live(&saved.app).refused {
            self.restart(&saved.app)?;
        }
        self.go(&saved.url)?;
        self.arrange()?;
        self.lib.later.remove(item);
        Ok(())
    }
    pub(crate) fn attention_tick(&mut self) -> Result<()> {
        let now = self.env.now();
        quiet::drop_expired(&mut self.lib.quiet, now);
        for saved in &mut self.lib.later {
            if saved.announced || saved.due.is_none_or(|due| due > now) {
                continue;
            }
            if let Some(app) = self.lib.apps.iter().find(|a| a.id == saved.app) {
                if !quiet::is_quiet(&self.lib.quiet, app, now) {
                    self.engine.notify(&saved.title, &format!("Saved from {}. It is back.", app.name))?;
                    saved.announced = true;
                }
            }
        }
        Ok(())
    }
}

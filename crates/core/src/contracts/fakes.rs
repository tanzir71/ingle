//! In-memory stand-ins for every port. Used by tests only.
use super::engine::{Engine, Env, PageSpec, Rect, Store};
use super::model::{Id, KeptCookie, Library, Ms, Result};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

/// Writes every call as one line, for example `open a1`, `show a1 208,40 1072x728`.
#[derive(Clone, Default)]
pub struct FakeEngine {
    pub calls: Rc<RefCell<Vec<String>>>,
    pub urls: Rc<RefCell<HashMap<Id, String>>>,
    pub specs: Rc<RefCell<Vec<PageSpec>>>,
    pub cookies: Rc<RefCell<HashMap<Id, Vec<KeptCookie>>>>,
}
impl FakeEngine {
    /// Returns the calls since the last `take` and clears the list.
    pub fn take(&self) -> Vec<String> {
        self.calls.borrow_mut().drain(..).collect()
    }
    fn log(&self, line: String) -> Result<()> {
        self.calls.borrow_mut().push(line);
        Ok(())
    }
}
fn at(r: Rect) -> String {
    format!("{},{} {}x{}", r.x, r.y, r.w, r.h)
}
impl Engine for FakeEngine {
    fn open(&mut self, spec: &PageSpec) -> Result<()> {
        self.specs.borrow_mut().push(spec.clone());
        self.log(format!("open {} {}", spec.app, spec.url))
    }
    fn show(&mut self, app: &str, rect: Rect) -> Result<()> {
        self.log(format!("show {app} {}", at(rect)))
    }
    fn place(&mut self, app: &str, rect: Rect) -> Result<()> {
        self.log(format!("place {app} {}", at(rect)))
    }
    fn hide(&mut self, app: &str) -> Result<()> {
        self.log(format!("hide {app}"))
    }
    fn close(&mut self, app: &str) -> Result<()> {
        self.log(format!("close {app}"))
    }
    fn current_url(&self, app: &str) -> Result<Option<String>> {
        Ok(self.urls.borrow().get(app).cloned())
    }
    fn go(&mut self, app: &str, url: &str) -> Result<()> {
        self.log(format!("go {app} {url}"))
    }
    fn back(&mut self, app: &str) -> Result<()> {
        self.log(format!("back {app}"))
    }
    fn forward(&mut self, app: &str) -> Result<()> {
        self.log(format!("forward {app}"))
    }
    fn reload(&mut self, app: &str) -> Result<()> {
        self.log(format!("reload {app}"))
    }
    /// Not logged: it happens all the time.
    fn poll(&mut self, _app: &str) -> Result<()> {
        Ok(())
    }
    fn short_cookies(&mut self, app: &str) -> Result<Vec<KeptCookie>> {
        Ok(self.cookies.borrow().get(app).cloned().unwrap_or_default())
    }
    fn clear_profile(&mut self, profile: &str) -> Result<()> {
        self.log(format!("clear {profile}"))
    }
    fn open_in_browser(&mut self, url: &str) -> Result<()> {
        self.log(format!("browser {url}"))
    }
    fn notify(&mut self, title: &str, body: &str) -> Result<()> {
        self.log(format!("notify {title} / {body}"))
    }
    fn set_badge(&mut self, count: u32) -> Result<()> {
        self.log(format!("badge {count}"))
    }
    fn focus_shell(&mut self) -> Result<()> {
        self.log("focus shell".into())
    }
    fn hide_window(&mut self) -> Result<()> {
        self.log("hide window".into())
    }
    fn exit(&mut self) -> Result<()> {
        self.log("exit".into())
    }
}

#[derive(Clone, Default)]
pub struct FakeStore {
    pub library: Rc<RefCell<Library>>,
    pub cookies: Rc<RefCell<HashMap<Id, Vec<KeptCookie>>>>,
    pub saves: Rc<Cell<u32>>,
}
impl Store for FakeStore {
    fn load(&self) -> Result<Library> {
        Ok(self.library.borrow().clone())
    }
    fn save(&self, library: &Library) -> Result<()> {
        self.saves.set(self.saves.get() + 1);
        *self.library.borrow_mut() = library.clone();
        Ok(())
    }
    fn load_cookies(&self, profile: &str) -> Result<Vec<KeptCookie>> {
        Ok(self.cookies.borrow().get(profile).cloned().unwrap_or_default())
    }
    fn save_cookies(&self, profile: &str, cookies: &[KeptCookie]) -> Result<()> {
        self.cookies.borrow_mut().insert(profile.into(), cookies.to_vec());
        Ok(())
    }
    fn forget_cookies(&self, profile: &str) -> Result<()> {
        self.cookies.borrow_mut().remove(profile);
        Ok(())
    }
}

/// A clock you set by hand, and ids `id1`, `id2`, ...
#[derive(Clone, Default)]
pub struct FakeEnv {
    pub time: Rc<Cell<Ms>>,
    pub ids: Rc<Cell<u32>>,
}
impl Env for FakeEnv {
    fn now(&self) -> Ms {
        self.time.get()
    }
    fn new_id(&self) -> Id {
        self.ids.set(self.ids.get() + 1);
        format!("id{}", self.ids.get())
    }
}

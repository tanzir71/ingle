//! Ports: what the core needs from the outside, and what the outside reports back.
use super::model::{Id, KeptCookie, Library, Ms, Result};

/// Logical pixels inside the window.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PageSpec {
    pub app: Id,
    pub profile: Id,
    pub url: String,
    pub rect: Rect,
    /// Set into the profile before the first page loads.
    pub cookies: Vec<KeptCookie>,
}

/// The web engine. Every call is made from the host thread, never from the UI thread.
/// A page is created hidden. Calls for an app that has no page do nothing and return Ok.
pub trait Engine {
    fn open(&mut self, spec: &PageSpec) -> Result<()>;
    /// Place the page, make it visible and give it keyboard focus.
    fn show(&mut self, app: &str, rect: Rect) -> Result<()>;
    fn place(&mut self, app: &str, rect: Rect) -> Result<()>;
    fn hide(&mut self, app: &str) -> Result<()>;
    /// Destroy the page. The profile on disk stays.
    fn close(&mut self, app: &str) -> Result<()>;
    /// Current address reported by the native webview, including history changes.
    fn current_url(&self, app: &str) -> Result<Option<String>>;
    fn go(&mut self, app: &str, url: &str) -> Result<()>;
    fn back(&mut self, app: &str) -> Result<()>;
    fn forward(&mut self, app: &str) -> Result<()>;
    fn reload(&mut self, app: &str) -> Result<()>;
    /// Ask the page for its report. The answer arrives later as `Signal::Report`.
    fn poll(&mut self, app: &str) -> Result<()>;
    /// Cookies without an expiry date in this app's profile.
    fn short_cookies(&mut self, app: &str) -> Result<Vec<KeptCookie>>;
    /// Delete everything the profile stored. Only called when no page uses it.
    fn clear_profile(&mut self, profile: &str) -> Result<()>;
    fn open_in_browser(&mut self, url: &str) -> Result<()>;
    fn notify(&mut self, title: &str, body: &str) -> Result<()>;
    /// Number on the taskbar or Dock icon. 0 removes it.
    fn set_badge(&mut self, count: u32) -> Result<()>;
    /// Give keyboard focus to Ingle's own interface.
    fn focus_shell(&mut self) -> Result<()>;
    fn hide_window(&mut self) -> Result<()>;
    /// End the process. Called once, last.
    fn exit(&mut self) -> Result<()>;
}

/// Events from pages, the window and the clock.
#[derive(Debug, Clone, PartialEq)]
pub enum Signal {
    /// Sent every 500 ms.
    Tick,
    Title {
        app: Id,
        title: String,
    },
    /// A page finished loading.
    Loaded {
        app: Id,
        url: String,
    },
    /// JSON text from the page script, see `report::parse`.
    Report {
        app: Id,
        json: String,
    },
    PopupRefused {
        app: Id,
    },
    Crashed {
        app: Id,
    },
    /// The engine process behind every page died (Windows).
    EngineLost,
    Resized {
        w: f64,
        h: f64,
    },
    /// The user closed the window with the system button.
    WindowClose,
}

pub trait Store {
    /// A missing file gives `Library::default()`.
    fn load(&self) -> Result<Library>;
    fn save(&self, library: &Library) -> Result<()>;
    /// Kept cookies per profile id, decrypted.
    fn load_cookies(&self, profile: &str) -> Result<Vec<KeptCookie>>;
    fn save_cookies(&self, profile: &str, cookies: &[KeptCookie]) -> Result<()>;
    fn forget_cookies(&self, profile: &str) -> Result<()>;
}

pub trait Env {
    fn now(&self) -> Ms;
    fn new_id(&self) -> Id;
}

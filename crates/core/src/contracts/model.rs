//! What Ingle remembers. Saved as one JSON document (see `Store`).
use serde::{Deserialize, Serialize};

/// 32 lowercase hex characters, random, never derived from a URL or a name.
pub type Id = String;
/// Milliseconds since 1970-01-01 UTC. The core never converts to local time.
pub type Ms = i64;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Library {
    pub version: u32,
    pub workspaces: Vec<Workspace>,
    /// Order in this list is the order in the sidebar.
    pub apps: Vec<App>,
    pub later: Vec<Saved>,
    pub quiet: Vec<QuietRule>,
    pub settings: Settings,
    pub open_workspace: Option<Id>,
    pub active_app: Option<Id>,
}
impl Default for Library {
    fn default() -> Self {
        Library {
            version: 1,
            workspaces: vec![],
            apps: vec![],
            later: vec![],
            quiet: vec![],
            settings: Settings::default(),
            open_workspace: None,
            active_app: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Workspace {
    pub id: Id,
    pub name: String,
    /// Absent in older libraries where only the current workspace could expand.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expanded: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct App {
    pub id: Id,
    pub workspace: Id,
    pub name: String,
    /// Start page, always http or https.
    pub url: String,
    /// Catalogue id ("slack"), or None for a pasted address.
    pub service: Option<String>,
    /// Two apps with the same profile share one sign-in. Default: equal to `id`.
    pub profile: Id,
    pub notifications: bool,
    pub show_count: bool,
    /// true: "Put to sleep" from the menu still works, nothing else may put it to sleep.
    pub keep_awake: bool,
    pub asleep: bool,
    /// Page to return to after sleep or restart.
    pub last_url: Option<String>,
    /// Set once the app has shown a page that is not a sign-in page.
    pub was_signed_in: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Saved {
    pub id: Id,
    pub app: Id,
    pub title: String,
    pub url: String,
    pub saved_at: Ms,
    pub due: Option<Ms>,
    /// true after the "it is back" notification was sent.
    pub announced: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuietRule {
    pub scope: Scope,
    /// None: until the user ends it.
    pub until: Option<Ms>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind", content = "id")]
pub enum Scope {
    App(Id),
    Workspace(Id),
    All,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub open_at_login: bool,
    pub reopen_apps: bool,
    pub close_to_tray: bool,
    pub keep_short_cookies: bool,
    pub safe_close: bool,
    pub links_in_browser: bool,
    /// "system", "light" or "dark".
    pub theme: String,
    pub rail: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Settings {
            open_at_login: false,
            reopen_apps: true,
            close_to_tray: true,
            keep_short_cookies: true,
            safe_close: true,
            links_in_browser: true,
            theme: "system".into(),
            rail: false,
        }
    }
}

/// One cookie without an expiry date, kept so a sign-in survives a restart.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KeptCookie {
    pub name: String,
    pub value: String,
    pub domain: String,
    pub path: String,
    pub secure: bool,
    pub http_only: bool,
    /// "Strict", "Lax", "None" or "" when the site set nothing.
    pub same_site: String,
}

#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    #[error("That is not a web address")]
    BadUrl,
    #[error("That item no longer exists")]
    NotFound,
    #[error("This file is not an Ingle setup")]
    BadSetup,
    #[error("The saved sign-ins could not be read")]
    Vault,
    #[error("Short-lived sign-ins cannot be saved securely")]
    Keychain,
    #[error("Could not save: {0}")]
    Io(#[from] std::io::Error),
    #[error("Web engine: {0}")]
    Engine(String),
}
pub type Result<T> = std::result::Result<T, CoreError>;

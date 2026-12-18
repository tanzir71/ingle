//! The only two messages between the Svelte shell and Rust.
//! Shell to Rust: command `act` with one `Action`, answered by a fresh `Snapshot`.
//! Rust to shell: event `snapshot` with a `Snapshot`, sent whenever it changed.
use super::model::{Id, Ms, Scope, Settings};
use serde::{Deserialize, Serialize};

pub const EVENT_SNAPSHOT: &str = "snapshot";
/// Payload "command" (open the command list) or "later" (open the Later panel).
pub const EVENT_SHORTCUT: &str = "shortcut";

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase", tag = "type")]
pub enum Action {
    /// Returns the snapshot and changes nothing.
    Hello,
    /// `workspace`: an id, or a new name after "new:" ("new:Work").
    /// `share_with`: use the sign-in of this app.
    AddApp {
        name: String,
        url: String,
        service: Option<String>,
        workspace: String,
        share_with: Option<Id>,
    },
    EditApp {
        id: Id,
        name: String,
        url: String,
        workspace: Id,
        share_with: Option<Id>,
        notifications: bool,
        show_count: bool,
        keep_awake: bool,
    },
    RemoveApp {
        id: Id,
    },
    /// Put the app at `index` inside its workspace.
    MoveApp {
        id: Id,
        index: usize,
    },
    SelectApp {
        id: Id,
    },
    NextApp {
        back: bool,
    },
    CreateWorkspace {
        name: String,
    },
    OpenWorkspace {
        id: Id,
    },
    ToggleWorkspace {
        id: Id,
    },
    /// 1 to 9, as in the shortcut.
    OpenWorkspaceNumber {
        number: usize,
    },
    RenameWorkspace {
        id: Id,
        name: String,
    },
    /// Only an empty workspace can be removed.
    RemoveWorkspace {
        id: Id,
    },
    Back,
    Forward,
    Reload,
    /// Address typed by the user: opens in the active app.
    Go {
        url: String,
    },
    OpenInBrowser,
    Sleep {
        id: Id,
    },
    Wake {
        id: Id,
    },
    /// "Start it again" after a crash.
    Restart {
        id: Id,
    },
    SignOut {
        id: Id,
    },
    /// The command list is `height` px tall. 0 closes it.
    Command {
        height: f64,
    },
    Show {
        view: View,
    },
    Panel {
        panel: Option<Panel>,
    },
    DismissStrip,
    SaveLater {
        due: Option<Ms>,
    },
    OpenSaved {
        id: Id,
    },
    RemoveSaved {
        id: Id,
    },
    StartQuiet {
        scope: Scope,
        until: Option<Ms>,
    },
    EndQuiet {
        scope: Scope,
    },
    SetSettings {
        settings: Settings,
    },
    ExportSetup {
        path: String,
    },
    ImportSetup {
        path: String,
    },
    /// The shell noticed that the connection went away or came back.
    Online {
        online: bool,
    },
    Quit,
    /// Skip the safe close that is running.
    QuitNow,
}

/// What fills the page area. `Page` means: nothing from the shell, the web page is there.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum View {
    Page,
    FirstRun,
    AddApp,
    Settings,
    Asleep,
    Stopped,
    GoogleRefused,
    Closing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Panel {
    Later,
    Quiet,
    App,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", tag = "kind", content = "value")]
pub enum Strip {
    SignedOut(Ms),
    Offline,
}

/// The one thing an app row says on its right side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", tag = "kind", content = "value")]
pub enum Status {
    Live,
    Count(u32),
    Dot,
    Quiet,
    Asleep,
    SignIn,
    Stopped,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub workspaces: Vec<WorkspaceView>,
    pub active: Option<Id>,
    pub view: View,
    pub panel: Option<Panel>,
    pub strip: Option<Strip>,
    /// Address of the active page, or its start page while asleep.
    pub url: Option<String>,
    pub title: String,
    pub later: Vec<SavedView>,
    pub quiet: Vec<QuietView>,
    pub settings: Settings,
    /// Safe close progress: (done, total).
    pub closing: Option<(usize, usize)>,
    /// Last thing that went wrong, for a short message. Cleared by the next action.
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceView {
    pub id: Id,
    pub name: String,
    /// The current workspace for shortcuts, Add app and Quiet.
    pub open: bool,
    /// Whether to show the app rows in the sidebar.
    pub expanded: bool,
    pub count: u32,
    pub dot: bool,
    pub apps: Vec<AppView>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppView {
    pub id: Id,
    pub name: String,
    pub url: String,
    pub service: Option<String>,
    pub status: Status,
    /// Other apps that use the same sign-in.
    pub shares_with: Vec<Id>,
    pub notifications: bool,
    pub show_count: bool,
    pub keep_awake: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedView {
    pub id: Id,
    pub title: String,
    pub app: Id,
    pub app_name: String,
    pub saved_at: Ms,
    pub due: Option<Ms>,
    pub is_back: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuietView {
    pub scope: Scope,
    pub name: String,
    pub until: Option<Ms>,
}

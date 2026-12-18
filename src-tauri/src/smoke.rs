//! `ingle --smoke <dir> <port> <step>`: proves on this computer that sign-ins survive.
//! scripts/smoke.mjs runs the steps and serves the test page.
use ingle_core::contracts::ipc::{Action, Snapshot, Status};
use ingle_core::mailbox::Mailbox;
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

pub struct Plan {
    pub dir: PathBuf,
    port: u16,
    step: String,
}

impl Plan {
    pub fn from_args() -> Option<Plan> {
        let args: Vec<String> = std::env::args().collect();
        if args.get(1).map(String::as_str) != Some("--smoke") {
            return None;
        }
        Some(Plan { dir: args.get(2)?.into(), port: args.get(3)?.parse().ok()?, step: args.get(4)?.clone() })
    }

    pub fn start(self, mailbox: Mailbox, handle: tauri::AppHandle) {
        thread::spawn(move || {
            let result = self.run(&mailbox);
            #[cfg(windows)]
            let result = result.and_then(|_| self.check_extensions(&handle, &mailbox));
            #[cfg(not(windows))]
            let _ = handle;
            match &result {
                Ok(()) => println!("SMOKE PASS {}", self.step),
                Err(e) => println!("SMOKE FAIL {}: {e}", self.step),
            }
            if self.step == "hold" && result.is_ok() {
                // The script kills this process now. No safe close.
                thread::sleep(Duration::from_secs(60));
            }
            let _ = mailbox.ask(Action::Quit);
            thread::sleep(Duration::from_secs(15));
            println!("SMOKE FAIL {}: the safe close did not finish", self.step);
            std::process::exit(1);
        });
    }

    #[cfg(windows)]
    fn check_extensions(&self, handle: &tauri::AppHandle, mailbox: &Mailbox) -> Result<(), String> {
        use crate::extensions::{run, Operation};
        use tauri::Manager;
        let apps = &mailbox.ask(Action::Hello)?.workspaces[0].apps;
        let page = |index: usize| {
            handle.get_webview(&format!("page-{}", apps[index].id)).ok_or_else(|| "missing test webview".to_string())
        };
        let a = page(0)?;
        let b = page(1)?;
        if self.step == "first" {
            let path = self.dir.join("test-extension");
            std::fs::create_dir(&path).map_err(|e| e.to_string())?;
            let folder = path.to_string_lossy().into_owned();
            if run(&a, Operation::Add { path: folder.clone() }).is_ok() {
                return Err("An empty extension directory was accepted".into());
            }
            let manifest = serde_json::json!({
                "manifest_version": 3, "name": "Ingle smoke", "version": "1.0",
                "content_scripts": [{
                    "matches": ["http://127.0.0.1/*"], "js": ["mark.js"], "run_at": "document_start"
                }]
            });
            std::fs::write(path.join("manifest.json"), manifest.to_string()).map_err(|e| e.to_string())?;
            std::fs::write(
                path.join("mark.js"),
                "document.addEventListener('DOMContentLoaded',()=>document.documentElement.dataset.ingleTest='loaded')",
            )
            .map_err(|e| e.to_string())?;
            run(&a, Operation::Add { path: folder })?;
        }
        let entries = run(&a, Operation::List)?;
        let other = run(&b, Operation::List)?;
        if other.iter().any(|e| e.name == "Ingle smoke") {
            return Err("Extension crossed profiles".into());
        }
        if matches!(self.step.as_str(), "first" | "restart") {
            let entry =
                entries.iter().find(|e| e.enabled && e.name == "Ingle smoke").ok_or("Missing test extension")?;
            if self.step == "restart" {
                run(&a, Operation::Remove { id: entry.id.clone() })?;
                if run(&a, Operation::List)?.iter().any(|e| e.name == "Ingle smoke") {
                    return Err("Extension still installed".into());
                }
            }
        } else if entries.iter().any(|e| e.name == "Ingle smoke") {
            return Err("Removed extension returned".into());
        }
        Ok(())
    }

    fn run(&self, mailbox: &Mailbox) -> Result<(), String> {
        if self.step == "first" {
            for who in ["a", "b"] {
                let workspace =
                    if who == "a" { "new:Work".into() } else { first_workspace(&mailbox.ask(Action::Hello)?) };
                mailbox.ask(Action::AddApp {
                    name: who.into(),
                    url: format!("http://127.0.0.1:{}/app?who={who}", self.port),
                    service: None,
                    workspace,
                    share_with: None,
                })?;
            }
        }
        // Check that several sidebar groups can remain visible, or all be hidden,
        // even while the current app changes and the process is restarted.
        if self.step == "first" {
            for name in ["Home", "Studio"] {
                mailbox.ask(Action::CreateWorkspace { name: name.into() })?;
            }
            mailbox.ask(Action::OpenWorkspaceNumber { number: 1 })?;
        }
        let groups = mailbox.ask(Action::Hello)?.workspaces;
        let visible = groups.iter().map(|w| w.expanded).collect::<Vec<_>>();
        let expected_layout = match self.step.as_str() {
            "first" => [true, true, true],
            "restart" => [false, false, false],
            _ => [true, false, true],
        };
        if visible != expected_layout {
            return Err(format!("unexpected sidebar layout {visible:?}"));
        }
        for (i, w) in groups.iter().enumerate() {
            if self.step == "first" || (self.step == "restart" && i != 1) {
                mailbox.ask(Action::ToggleWorkspace { id: w.id.clone() })?;
            }
        }
        let expected = |who: &str| match self.step.as_str() {
            "first" => format!("(3) {who} seen=null saved=null path=/app cookie="),
            "afterkill" => {
                format!("(3) {who} seen={who} saved={who} path=/thread cookie=fresh={who},sid={who}-refreshed")
            }
            _ => format!("(3) {who} seen={who} saved={who} path=/app cookie=sid={who}"),
        };
        let end = Instant::now() + Duration::from_secs(40);
        let ids: Vec<(String, String)> =
            mailbox.ask(Action::Hello)?.workspaces[0].apps.iter().map(|a| (a.id.clone(), a.name.clone())).collect();
        if ids.len() != 2 {
            return Err(format!("expected 2 apps, found {}", ids.len()));
        }
        for (id, who) in ids {
            mailbox.ask(Action::SelectApp { id: id.clone() })?;
            loop {
                let s = mailbox.ask(Action::Hello)?;
                let counted = s.workspaces[0].apps.iter().any(|a| a.id == id && a.status == Status::Count(3));
                if counted && s.title == expected(&who) {
                    break;
                }
                if Instant::now() > end {
                    return Err(format!("app {who}: wanted \"{}\", the title is \"{}\"", expected(&who), s.title));
                }
                thread::sleep(Duration::from_millis(200));
            }
        }
        Ok(())
    }
}

fn first_workspace(s: &Snapshot) -> String {
    s.workspaces[0].id.clone()
}

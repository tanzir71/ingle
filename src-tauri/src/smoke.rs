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

    pub fn start(self, mailbox: Mailbox) {
        thread::spawn(move || {
            let result = self.run(&mailbox);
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
        let expected = |who: &str| match self.step.as_str() {
            "first" => format!("(3) {who} seen=null saved=null cookie="),
            _ => format!("(3) {who} seen={who} saved={who} cookie=sid={who}"),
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

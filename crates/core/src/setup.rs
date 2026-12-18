//! Export and import of apps, workspaces and saved pages. Never contains sign-ins.
use crate::contracts::engine::Env;
use crate::contracts::model::{App, CoreError, Id, Library, Result, Saved, Workspace};
use crate::site::clean_url;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Serialize, Deserialize)]
struct Setup {
    ingle: u32,
    workspaces: Vec<Workspace>,
    apps: Vec<App>,
    later: Vec<Saved>,
}

pub fn export(library: &Library) -> String {
    let apps = library
        .apps
        .iter()
        .map(|a| {
            let mut copy = a.clone();
            copy.last_url = None;
            copy.was_signed_in = false;
            copy.asleep = false;
            copy
        })
        .collect();
    let setup = Setup {
        ingle: 1,
        workspaces: library.workspaces.clone(),
        apps,
        later: library.later.clone(),
    };
    serde_json::to_string_pretty(&setup).unwrap_or_default()
}

pub fn import(library: &mut Library, text: &str, env: &dyn Env) -> Result<usize> {
    let setup: Setup = serde_json::from_str(text).map_err(|_| CoreError::BadSetup)?;
    if setup.ingle != 1 {
        return Err(CoreError::BadSetup);
    }
    let workspace_ids: Vec<&str> = setup.workspaces.iter().map(|w| w.id.as_str()).collect();
    for a in &setup.apps {
        clean_url(&a.url).map_err(|_| CoreError::BadSetup)?;
        if !workspace_ids.contains(&a.workspace.as_str()) {
            return Err(CoreError::BadSetup);
        }
    }
    let mut map: HashMap<Id, Id> = HashMap::new();
    let mut next_id = |old: &str| -> Id {
        map.entry(old.to_string()).or_insert_with(|| env.new_id()).clone()
    };
    let workspaces: Vec<Workspace> = setup
        .workspaces
        .iter()
        .map(|w| Workspace { id: next_id(&w.id), name: w.name.clone() })
        .collect();
    let apps: Vec<App> = setup
        .apps
        .iter()
        .map(|a| {
            let mut copy = a.clone();
            copy.id = next_id(&a.id);
            copy.workspace = next_id(&a.workspace);
            copy.profile = next_id(&a.profile);
            copy.last_url = None;
            copy.was_signed_in = false;
            copy.asleep = false;
            copy
        })
        .collect();
    let app_ids: Vec<&str> = setup.apps.iter().map(|a| a.id.as_str()).collect();
    let later: Vec<Saved> = setup
        .later
        .iter()
        .filter(|s| app_ids.contains(&s.app.as_str()))
        .map(|s| {
            let mut copy = s.clone();
            copy.id = next_id(&s.id);
            copy.app = next_id(&s.app);
            copy
        })
        .collect();
    let count = apps.len();
    library.workspaces.extend(workspaces);
    library.apps.extend(apps);
    library.later.extend(later);
    Ok(count)
}

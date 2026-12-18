//! Quiet rules: who is silent, and until when.
use crate::contracts::model::{App, Ms, QuietRule, Scope};

fn covers(scope: &Scope, app: &App) -> bool {
    match scope {
        Scope::All => true,
        Scope::Workspace(id) => &app.workspace == id,
        Scope::App(id) => &app.id == id,
    }
}

fn running(rule: &QuietRule, now: Ms) -> bool {
    match rule.until {
        None => true,
        Some(t) => t > now,
    }
}

pub fn is_quiet(rules: &[QuietRule], app: &App, now: Ms) -> bool {
    rules.iter().any(|rule| covers(&rule.scope, app) && running(rule, now))
}

pub fn start(rules: &mut Vec<QuietRule>, scope: Scope, until: Option<Ms>) {
    rules.retain(|rule| rule.scope != scope);
    rules.push(QuietRule { scope, until });
}

pub fn end(rules: &mut Vec<QuietRule>, scope: &Scope) {
    rules.retain(|rule| &rule.scope != scope);
}

pub fn drop_expired(rules: &mut Vec<QuietRule>, now: Ms) -> bool {
    let before = rules.len();
    rules.retain(|rule| running(rule, now));
    rules.len() < before
}

//! Parses what the page script collected. The page is not trusted: everything is limited.
use crate::badge::Mark;
use serde_json::Value;

pub const MAX_NOTES: usize = 5;
pub const MAX_TITLE: usize = 120;
pub const MAX_BODY: usize = 300;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    pub title: String,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Report {
    /// None: the page never called `setAppBadge`.
    pub badge: Option<Mark>,
    pub notes: Vec<Note>,
}

fn clean(text: &str, max: usize) -> String {
    let replaced: String = text.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    replaced.trim().chars().take(max).collect()
}

pub fn parse(json: &str) -> Report {
    let mut value = serde_json::from_str::<Value>(json).unwrap_or(Value::Null);
    if let Value::String(inner) = &value {
        value = serde_json::from_str::<Value>(inner).unwrap_or(Value::Null);
    }
    let badge = match &value["badge"] {
        Value::String(s) if s == "dot" => Some(Mark::Dot),
        Value::Number(n) => match n.as_u64() {
            Some(0) => Some(Mark::Nothing),
            Some(v) => Some(Mark::Count(v.min(999) as u32)),
            None => None,
        },
        _ => None,
    };
    let mut notes = Vec::new();
    if let Value::Array(items) = &value["notes"] {
        for item in items {
            if notes.len() >= MAX_NOTES {
                break;
            }
            let title = match item["title"].as_str() {
                Some(t) => clean(t, MAX_TITLE),
                None => continue,
            };
            if title.is_empty() {
                continue;
            }
            let body = item["body"].as_str().map(|b| clean(b, MAX_BODY)).unwrap_or_default();
            notes.push(Note { title, body });
        }
    }
    Report { badge, notes }
}

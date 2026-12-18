//! The built-in list of services, read from `catalog.json`.
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Service {
    pub id: String,
    pub name: String,
    pub url: String,
    pub group: String,
    pub tint: String,
    /// "start", "anywhere" or "none": where the title shows a count.
    pub badge: String,
    /// Starts of `host + path` that mean "signed out".
    pub sign_in: Vec<String>,
}

pub fn all() -> &'static [Service] {
    static LIST: OnceLock<Vec<Service>> = OnceLock::new();
    LIST.get_or_init(|| serde_json::from_str(include_str!("../catalog.json")).expect("catalog.json is valid"))
}

pub fn find(id: &str) -> Option<&'static Service> {
    all().iter().find(|s| s.id == id)
}

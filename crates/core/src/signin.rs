//! Decides what kind of page an app is showing.
use crate::site::{is_identity_page, site_of};
use url::Url;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageKind {
    /// The app itself, signed in as far as we can tell.
    App,
    SignIn,
    GoogleRefused,
    /// Another site. Says nothing about the sign-in.
    Elsewhere,
}

pub fn google_refused(page: &Url) -> bool {
    page.host_str() == Some("accounts.google.com") && page.path().contains("/signin/rejected")
}

pub fn page_kind(page: &Url, app_url: &Url, hints: &[String]) -> PageKind {
    let host = page.host_str().unwrap_or("");
    let path = page.path();
    if google_refused(page) {
        return PageKind::GoogleRefused;
    }
    let place = format!("{host}{path}");
    if hints.iter().any(|h| place.starts_with(h.as_str())) || is_identity_page(page) {
        return PageKind::SignIn;
    }
    if site_of(page) != site_of(app_url) {
        return PageKind::Elsewhere;
    }
    const WORDS: [&str; 7] = ["login", "signin", "sign-in", "sign_in", "log-in", "logout", "sso"];
    for segment in page.path_segments().into_iter().flatten() {
        let lower = segment.to_lowercase();
        if WORDS.contains(&lower.as_str()) {
            return PageKind::SignIn;
        }
    }
    PageKind::App
}

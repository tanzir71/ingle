//! Where a link goes that asks for a new window.
use crate::site::{is_identity_page, site_of};
use url::Url;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkTo {
    /// A small window of ours with the same sign-in.
    Popup,
    Browser,
    Nowhere,
}

pub fn new_window(target: &str, app_url: &Url, has_size: bool, links_in_browser: bool) -> LinkTo {
    if target.is_empty() || target == "about:blank" || target.starts_with("blob:") {
        return LinkTo::Popup;
    }
    let Ok(url) = Url::parse(target) else {
        return LinkTo::Nowhere;
    };
    let scheme = url.scheme();
    if scheme == "mailto" || scheme == "tel" {
        return LinkTo::Browser;
    }
    if scheme != "http" && scheme != "https" {
        return LinkTo::Nowhere;
    }
    if has_size || is_identity_page(&url) || site_of(&url) == site_of(app_url) {
        return LinkTo::Popup;
    }
    if links_in_browser {
        LinkTo::Browser
    } else {
        LinkTo::Popup
    }
}

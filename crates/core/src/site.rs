//! Addresses: cleaning what the user typed, and telling sites apart.
use crate::contracts::model::{CoreError, Result};
use url::{Host, Url};

pub fn clean_url(input: &str) -> Result<Url> {
    let trimmed = input.trim();
    if trimmed.is_empty() || trimmed.chars().any(char::is_whitespace) {
        return Err(CoreError::BadUrl);
    }
    let with_scheme = if trimmed.contains("://") { trimmed.to_string() } else { format!("https://{trimmed}") };
    let url = Url::parse(&with_scheme).map_err(|_| CoreError::BadUrl)?;
    if url.scheme() != "http" && url.scheme() != "https" {
        return Err(CoreError::BadUrl);
    }
    match url.host() {
        Some(Host::Domain(d)) => {
            if d == "localhost" || d.contains('.') {
                Ok(url)
            } else {
                Err(CoreError::BadUrl)
            }
        }
        Some(Host::Ipv4(_)) | Some(Host::Ipv6(_)) => Ok(url),
        _ => Err(CoreError::BadUrl),
    }
}

pub fn site_of(url: &Url) -> String {
    match url.host() {
        Some(Host::Domain(d)) => {
            let lower = d.to_lowercase();
            match psl::domain_str(&lower) {
                Some(domain) => domain.to_string(),
                None => lower,
            }
        }
        Some(Host::Ipv4(ip)) => ip.to_string(),
        Some(Host::Ipv6(ip)) => ip.to_string(),
        None => String::new(),
    }
}

pub fn is_identity_page(url: &Url) -> bool {
    let host = url.host_str().unwrap_or("");
    let place = format!("{host}{}", url.path());
    const PREFIXES: [&str; 5] = [
        "accounts.google.com",
        "login.microsoftonline.com",
        "login.live.com",
        "appleid.apple.com",
        "github.com/login",
    ];
    PREFIXES.iter().any(|p| place.starts_with(p)) || site_of(url) == "okta.com"
}

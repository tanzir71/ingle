use ingle_core::signin::{page_kind, PageKind};
use url::Url;

fn kind(page: &str, app: &str, hints: &[&str]) -> PageKind {
    let hints: Vec<String> = hints.iter().map(|h| h.to_string()).collect();
    page_kind(&Url::parse(page).unwrap(), &Url::parse(app).unwrap(), &hints)
}

#[test]
fn the_app_itself() {
    assert_eq!(kind("https://app.slack.com/client/T1", "https://app.slack.com", &[]), PageKind::App);
    assert_eq!(kind("https://acme.slack.com/x", "https://app.slack.com", &[]), PageKind::App);
}

#[test]
fn sign_in_by_hint_word_or_identity_host() {
    let hints = ["slack.com/signin"];
    assert_eq!(kind("https://slack.com/signin#/x", "https://app.slack.com", &hints), PageKind::SignIn);
    assert_eq!(kind("https://ops.example.com/login", "https://ops.example.com", &[]), PageKind::SignIn);
    assert_eq!(kind("https://x.com/i/Sign-In", "https://x.com", &[]), PageKind::SignIn);
    assert_eq!(
        kind("https://accounts.google.com/v3/signin/identifier", "https://mail.google.com", &[]),
        PageKind::SignIn
    );
}

#[test]
fn words_must_be_whole_path_parts() {
    assert_eq!(kind("https://a.com/blog/login-tips", "https://a.com", &[]), PageKind::App);
}

#[test]
fn google_refusal_is_its_own_kind() {
    let page = "https://accounts.google.com/v3/signin/rejected?rrk=46";
    assert_eq!(kind(page, "https://mail.google.com", &[]), PageKind::GoogleRefused);
}

#[test]
fn another_site_says_nothing() {
    assert_eq!(kind("https://news.example.org/login", "https://app.slack.com", &[]), PageKind::Elsewhere);
}

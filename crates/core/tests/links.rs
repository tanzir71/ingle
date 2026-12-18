use ingle_core::links::{new_window, LinkTo};
use url::Url;

fn to(target: &str, sized: bool, in_browser: bool) -> LinkTo {
    new_window(target, &Url::parse("https://app.slack.com").unwrap(), sized, in_browser)
}

#[test]
fn other_sites_follow_the_setting() {
    assert_eq!(to("https://example.org/a", false, true), LinkTo::Browser);
    assert_eq!(to("https://example.org/a", false, false), LinkTo::Popup);
}

#[test]
fn sign_in_windows_stay_with_us() {
    assert_eq!(to("https://accounts.google.com/o/oauth2/auth", false, true), LinkTo::Popup);
    assert_eq!(to("https://id.example.org/auth", true, true), LinkTo::Popup);
    assert_eq!(to("about:blank", false, true), LinkTo::Popup);
    assert_eq!(to("", false, true), LinkTo::Popup);
}

#[test]
fn the_same_site_keeps_its_sign_in() {
    assert_eq!(to("https://files.slack.com/x.pdf", false, true), LinkTo::Popup);
    assert_eq!(to("blob:https://app.slack.com/1-2", false, true), LinkTo::Popup);
}

#[test]
fn dangerous_or_broken_targets_go_nowhere() {
    for t in ["javascript:alert(1)", "data:text/html,x", "file:///c:/x", "not a url"] {
        assert_eq!(to(t, true, true), LinkTo::Nowhere, "{t}");
    }
    assert_eq!(to("mailto:a@b.co", false, true), LinkTo::Browser);
}

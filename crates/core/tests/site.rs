use ingle_core::site::{clean_url, is_identity_page, site_of};
use url::Url;

fn u(s: &str) -> Url {
    Url::parse(s).unwrap()
}

#[test]
fn adds_https_when_missing() {
    assert_eq!(clean_url("http://intranet/docs").unwrap().as_str(), "http://intranet/docs");
    assert_eq!(clean_url("[::1]:3333").unwrap().as_str(), "https://[::1]:3333/");
    assert_eq!(clean_url(" app.slack.com ").unwrap().as_str(), "https://app.slack.com/");
    assert_eq!(clean_url("http://localhost:3000/x").unwrap().as_str(), "http://localhost:3000/x");
    assert_eq!(clean_url("192.168.1.4:8080").unwrap().as_str(), "https://192.168.1.4:8080/");
}

#[test]
fn rejects_what_is_not_a_web_address() {
    for bad in ["", "   ", "slack", "two words.com", "file:///etc/hosts", "javascript:alert(1)", "ftp://a.com"] {
        assert!(clean_url(bad).is_err(), "{bad}");
    }
}

#[test]
fn site_is_the_registrable_domain() {
    assert_eq!(site_of(&u("https://app.slack.com/x")), "slack.com");
    assert_eq!(site_of(&u("https://shop.example.co.uk")), "example.co.uk");
    assert_eq!(site_of(&u("http://localhost:1420")), "localhost");
    assert_eq!(site_of(&u("http://10.0.0.2/")), "10.0.0.2");
}

#[test]
fn knows_identity_pages() {
    assert!(is_identity_page(&u("https://accounts.google.com/v3/signin")));
    assert!(is_identity_page(&u("https://acme.okta.com/app")));
    assert!(is_identity_page(&u("https://github.com/login/oauth")));
    assert!(!is_identity_page(&u("https://github.com/tanzir71")));
}

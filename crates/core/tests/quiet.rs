use ingle_core::contracts::model::{App, Scope};
use ingle_core::quiet::{drop_expired, end, is_quiet, start};

fn app(id: &str, workspace: &str) -> App {
    App {
        id: id.into(),
        workspace: workspace.into(),
        name: id.into(),
        url: "https://a.com".into(),
        service: None,
        profile: id.into(),
        notifications: true,
        show_count: true,
        keep_awake: false,
        asleep: false,
        last_url: None,
        was_signed_in: false,
    }
}

#[test]
fn scopes_cover_the_right_apps() {
    let mut rules = vec![];
    start(&mut rules, Scope::Workspace("w1".into()), None);
    assert!(is_quiet(&rules, &app("a", "w1"), 0));
    assert!(!is_quiet(&rules, &app("b", "w2"), 0));
    start(&mut rules, Scope::App("b".into()), Some(100));
    assert!(is_quiet(&rules, &app("b", "w2"), 99));
    assert!(!is_quiet(&rules, &app("b", "w2"), 100));
    start(&mut rules, Scope::All, None);
    assert!(is_quiet(&rules, &app("c", "w9"), 0));
}

#[test]
fn starting_again_replaces_the_rule() {
    let mut rules = vec![];
    start(&mut rules, Scope::All, Some(10));
    start(&mut rules, Scope::All, Some(50));
    assert_eq!(rules.len(), 1);
    assert_eq!(rules[0].until, Some(50));
}

#[test]
fn end_and_expiry_remove_rules() {
    let mut rules = vec![];
    start(&mut rules, Scope::All, Some(10));
    start(&mut rules, Scope::App("a".into()), None);
    assert!(!drop_expired(&mut rules, 9));
    assert!(drop_expired(&mut rules, 10));
    end(&mut rules, &Scope::App("a".into()));
    assert!(rules.is_empty());
}

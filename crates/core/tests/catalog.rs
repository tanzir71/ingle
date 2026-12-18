use ingle_core::catalog::{all, find};
use ingle_core::site::clean_url;
use std::collections::HashSet;

#[test]
fn every_service_is_complete() {
    assert_eq!(all().len(), 58);
    let mut ids = HashSet::new();
    for s in all() {
        assert!(ids.insert(&s.id), "double id {}", s.id);
        assert!(clean_url(&s.url).is_ok(), "{}", s.url);
        assert!(["Chat", "Mail and calendar", "Work", "More"].contains(&s.group.as_str()), "{}", s.group);
        assert!(["sage", "sky", "clay", "lilac", "sand", "stone"].contains(&s.tint.as_str()), "{}", s.tint);
        assert!(["start", "anywhere", "none"].contains(&s.badge.as_str()), "{}", s.badge);
    }
}

#[test]
fn finds_by_id() {
    assert_eq!(find("slack").unwrap().name, "Slack");
    assert_eq!(find("gmail").unwrap().badge, "anywhere");
    assert!(find("nope").is_none());
}

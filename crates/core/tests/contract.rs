//! Both sides of the app read the same sample messages.
use ingle_core::contracts::ipc::{Action, Snapshot};
use serde_json::Value;
use std::collections::HashSet;

#[test]
fn every_action_is_understood() {
    let raw: Vec<Value> = serde_json::from_str(include_str!("../../../contracts/fixtures/actions.json")).unwrap();
    let mut kinds = HashSet::new();
    for value in &raw {
        let action: Action = serde_json::from_value(value.clone()).unwrap_or_else(|e| panic!("{value}: {e}"));
        kinds.insert(std::mem::discriminant(&action));
    }
    assert_eq!((raw.len(), kinds.len()), (36, 36));
}

#[test]
fn the_snapshot_survives_a_round_trip() {
    let raw: Value = serde_json::from_str(include_str!("../../../contracts/fixtures/snapshot.json")).unwrap();
    let snapshot: Snapshot = serde_json::from_value(raw.clone()).unwrap();
    assert_eq!(serde_json::to_value(snapshot).unwrap(), raw);
}

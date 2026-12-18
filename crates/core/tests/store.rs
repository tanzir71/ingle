use ingle_core::contracts::engine::Store;
use ingle_core::contracts::model::{KeptCookie, Library, Workspace};
use ingle_core::store::FileStore;
use std::fs;

const KEY: Option<[u8; 32]> = Some([3; 32]);

fn library(name: &str) -> Library {
    Library { workspaces: vec![Workspace { id: "w1".into(), name: name.into(), expanded: None }], ..Library::default() }
}

fn cookie() -> KeptCookie {
    KeptCookie {
        name: "sid".into(),
        value: "secret-value".into(),
        domain: "a.com".into(),
        path: "/".into(),
        secure: true,
        http_only: true,
        same_site: "Lax".into(),
    }
}

#[test]
fn starts_empty_and_round_trips() {
    let dir = tempfile::tempdir().unwrap();
    let store = FileStore::new(dir.path(), KEY).unwrap();
    assert_eq!(store.load().unwrap(), Library::default());
    store.save(&library("Work")).unwrap();
    store.save(&library("Home")).unwrap();
    assert_eq!(store.load().unwrap(), library("Home"));
    assert!(!dir.path().join("library.tmp").exists());
}

#[test]
fn falls_back_to_the_backup() {
    let dir = tempfile::tempdir().unwrap();
    let store = FileStore::new(dir.path(), KEY).unwrap();
    store.save(&library("Work")).unwrap();
    store.save(&library("Home")).unwrap();
    fs::write(dir.path().join("library.json"), "{ broken").unwrap();
    assert_eq!(store.load().unwrap(), library("Work"));
    store.save(&library("Recovered")).unwrap();
    fs::write(dir.path().join("library.json"), "{ broken again").unwrap();
    assert_eq!(store.load().unwrap(), library("Work"));
}

#[test]
fn two_broken_files_are_an_error_not_an_empty_library() {
    let dir = tempfile::tempdir().unwrap();
    let store = FileStore::new(dir.path(), KEY).unwrap();
    fs::write(dir.path().join("library.json"), "{").unwrap();
    fs::write(dir.path().join("library.bak"), "{").unwrap();
    assert!(store.load().is_err());
}

#[test]
fn unknown_and_missing_fields_are_accepted() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("library.json"), r#"{"version":1,"future":true}"#).unwrap();
    let store = FileStore::new(dir.path(), KEY).unwrap();
    assert_eq!(store.load().unwrap(), Library::default());
}

#[test]
fn cookies_are_encrypted_on_disk() {
    let dir = tempfile::tempdir().unwrap();
    let store = FileStore::new(dir.path(), KEY).unwrap();
    assert!(store.load_cookies("p1").unwrap().is_empty());
    store.save_cookies("p1", &[cookie()]).unwrap();
    assert_eq!(store.load_cookies("p1").unwrap(), vec![cookie()]);
    let raw = fs::read(dir.path().join("cookies").join("p1.bin")).unwrap();
    assert!(!raw.windows(6).any(|w| w == b"secret"));
    store.forget_cookies("p1").unwrap();
    assert!(store.load_cookies("p1").unwrap().is_empty());
    store.forget_cookies("p1").unwrap();
}

#[test]
fn without_a_key_nothing_is_written() {
    let dir = tempfile::tempdir().unwrap();
    let store = FileStore::new(dir.path(), None).unwrap();
    assert!(store.save_cookies("p1", &[cookie()]).is_err());
    assert!(store.load_cookies("p1").is_err());
    assert_eq!(fs::read_dir(dir.path().join("cookies")).unwrap().count(), 0);
}

use ingle_core::contracts::fakes::FakeEnv;
use ingle_core::contracts::model::{App, Library, Saved, Workspace};
use ingle_core::setup::{export, import};

fn app(id: &str, workspace: &str, url: &str) -> App {
    App {
        id: id.into(),
        workspace: workspace.into(),
        name: id.into(),
        url: url.into(),
        service: None,
        profile: "p1".into(),
        notifications: true,
        show_count: true,
        keep_awake: false,
        asleep: true,
        last_url: Some("https://app.slack.com/client/secret-team".into()),
        was_signed_in: true,
    }
}

/// Two workspaces, two apps that share one sign-in, one saved page of the second app.
fn sample() -> Library {
    let workspace = |id: &str, name: &str| Workspace { id: id.into(), name: name.into(), expanded: None };
    Library {
        workspaces: vec![workspace("w1", "Work"), workspace("w2", "Home")],
        apps: vec![app("a1", "w1", "https://app.slack.com/"), app("a2", "w2", "https://a.com/")],
        later: vec![Saved {
            id: "s1".into(),
            app: "a2".into(),
            title: "Page".into(),
            url: "https://a.com/x".into(),
            saved_at: 1,
            due: Some(5),
            announced: false,
        }],
        ..Library::default()
    }
}

#[test]
fn export_leaves_out_where_you_were() {
    let text = export(&sample());
    assert!(text.contains("\"ingle\": 1"));
    assert!(text.contains("app.slack.com"));
    assert!(!text.contains("secret-team"));
    assert!(text.contains("\"asleep\": false") && text.contains("\"wasSignedIn\": false"));
}

#[test]
fn import_adds_copies_under_new_ids() {
    let library = sample();
    let text = export(&library);
    let mut target = library.clone();
    let env = FakeEnv::default();
    env.ids.set(100);
    assert_eq!(import(&mut target, &text, &env).unwrap(), 2);
    assert_eq!((target.workspaces.len(), target.apps.len(), target.later.len()), (4, 4, 2));
    let mut ids: Vec<_> = target.apps.iter().map(|a| a.id.clone()).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), 4);
    let (x, y) = (&target.apps[2], &target.apps[3]);
    assert_eq!(x.profile, y.profile);
    assert_ne!(x.profile, target.apps[0].profile);
    assert!(target.workspaces.iter().any(|w| w.id == x.workspace));
    assert_eq!(target.later[1].app, y.id);
}

#[test]
fn a_bad_file_changes_nothing() {
    for bad in ["", "{}", r#"{"ingle":2,"workspaces":[],"apps":[],"later":[]}"#] {
        let mut library = sample();
        let before = library.clone();
        assert!(import(&mut library, bad, &FakeEnv::default()).is_err());
        assert_eq!(library, before);
    }
    let evil = export(&sample()).replace("https://app.slack.com/", "file:///etc/passwd");
    let mut library = Library::default();
    assert!(import(&mut library, &evil, &FakeEnv::default()).is_err());
    assert_eq!(library, Library::default());
}

#[test]
fn portable_links_retain_paths_without_authentication_parameters() {
    let mut library = sample();
    library.apps[0].url = "https://user:marker@app.slack.com/client?token=marker#marker".into();
    library.later[0].url = "https://a.com/login?code=marker#access_token=marker".into();
    let text = export(&library);
    assert!(!text.contains("marker"));
    assert!(text.contains("https://app.slack.com/client"));
    assert!(text.contains("https://a.com/login"));
}

#[test]
fn portable_workspaces_keep_independent_visibility_with_new_ids() {
    let mut source = sample();
    source.workspaces[0].expanded = Some(false);
    source.workspaces[1].expanded = Some(true);
    let mut target = Library::default();
    import(&mut target, &export(&source), &FakeEnv::default()).unwrap();
    assert_ne!(target.workspaces[0].id, source.workspaces[0].id);
    assert_eq!(target.workspaces[0].expanded, Some(false));
    assert_eq!(target.workspaces[1].expanded, Some(true));
}

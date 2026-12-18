mod common;
use common::rig;
use ingle_core::contracts::ipc::{Action, View};

#[test]
fn first_run_then_first_app() {
    let mut r = rig();
    assert_eq!(r.d.start().view, View::FirstRun);
    let a = r.add("", "https://www.example.com/app");
    let s = r.snap();
    assert_eq!(s.view, View::Page);
    assert_eq!(s.workspaces[0].name, "Work");
    assert!(s.workspaces[0].open);
    assert_eq!(r.view_of(&a).name, "example.com");
    assert_eq!(r.store.library.borrow().apps.len(), 1);
}

#[test]
fn bad_address_is_reported_and_changes_nothing() {
    let mut r = rig();
    let s = r.d.act(Action::AddApp {
        name: "x".into(),
        url: "nonsense".into(),
        service: None,
        workspace: "new:Work".into(),
        share_with: None,
    });
    assert_eq!(s.error.as_deref(), Some("That is not a web address"));
    assert!(s.workspaces.is_empty());
    assert_eq!(r.snap().error, None);
}

#[test]
fn two_copies_stay_apart_unless_shared() {
    let mut r = rig();
    let a = r.add("Slack", "app.slack.com");
    let b = r.add("Slack 2", "app.slack.com");
    let w = r.snap().workspaces[0].id.clone();
    let c =
        r.d.act(Action::AddApp {
            name: "Cal".into(),
            url: "a.com".into(),
            service: None,
            workspace: w,
            share_with: Some(a.clone()),
        })
        .active
        .unwrap();
    assert!(r.view_of(&b).shares_with.is_empty());
    assert_eq!(r.view_of(&a).shares_with, vec![c]);
}

#[test]
fn select_next_and_previous_wrap_around() {
    let mut r = rig();
    let (a, b, c) = (r.add("A", "a.com"), r.add("B", "b.com"), r.add("C", "c.com"));
    assert_eq!(r.d.act(Action::NextApp { back: false }).active, Some(a.clone()));
    assert_eq!(r.d.act(Action::NextApp { back: true }).active, Some(c));
    assert_eq!(r.d.act(Action::SelectApp { id: b.clone() }).active, Some(b));
    assert_eq!(r.d.act(Action::SelectApp { id: "nope".into() }).error.as_deref(), Some("That item no longer exists"));
}

#[test]
fn workspaces_remember_their_last_app() {
    let mut r = rig();
    let a = r.add("A", "a.com");
    r.add("B", "b.com");
    r.d.act(Action::SelectApp { id: a.clone() });
    let c = r.add_in("new:Home", "C", "c.com", None);
    let s = r.snap();
    assert!(s.workspaces[1].open && !s.workspaces[0].open);
    assert_eq!(r.d.act(Action::OpenWorkspaceNumber { number: 1 }).active, Some(a));
    assert_eq!(r.d.act(Action::OpenWorkspace { id: s.workspaces[1].id.clone() }).active, Some(c.clone()));
    assert_eq!(r.d.act(Action::OpenWorkspaceNumber { number: 9 }).active, Some(c));
}

#[test]
fn move_inside_a_workspace() {
    let mut r = rig();
    let (a, b, c) = (r.add("A", "a.com"), r.add("B", "b.com"), r.add("C", "c.com"));
    let order = |s: &ingle_core::contracts::ipc::Snapshot| -> Vec<String> {
        s.workspaces[0].apps.iter().map(|x| x.id.clone()).collect()
    };
    let s = r.d.act(Action::MoveApp { id: c.clone(), index: 0 });
    assert_eq!(order(&s), vec![c.clone(), a.clone(), b.clone()]);
    let s = r.d.act(Action::MoveApp { id: c.clone(), index: 9 });
    assert_eq!(order(&s), vec![a, b, c]);
}

#[test]
fn removing_the_active_app_selects_its_neighbour_and_clears_the_sign_in() {
    let mut r = rig();
    let (a, b) = (r.add("A", "a.com"), r.add("B", "b.com"));
    r.engine.take();
    let s = r.d.act(Action::RemoveApp { id: b.clone() });
    assert_eq!(s.active, Some(a.clone()));
    let calls = r.engine.take();
    assert!(calls.contains(&format!("close {b}")) && calls.contains(&format!("clear {b}")), "{calls:?}");
    let s = r.d.act(Action::RemoveApp { id: a });
    assert_eq!((s.active, s.view), (None, View::AddApp));
}

#[test]
fn a_shared_sign_in_survives_removal_of_one_app() {
    let mut r = rig();
    let a = r.add("A", "a.com");
    let w = r.snap().workspaces[0].id.clone();
    let b = r
        .d
        .act(Action::AddApp { name: "B".into(), url: "b.com".into(), service: None, workspace: w, share_with: Some(a) })
        .active
        .unwrap();
    r.engine.take();
    r.d.act(Action::RemoveApp { id: b });
    assert!(!r.engine.take().iter().any(|c| c.starts_with("clear")));
}

#[test]
fn edit_changes_fields_and_a_new_sign_in_reopens_the_page() {
    let mut r = rig();
    let a = r.add("A", "a.com");
    let b = r.add("B", "b.com");
    r.engine.take();
    let w = r.snap().workspaces[0].id.clone();
    let edit = |share_with| Action::EditApp {
        id: b.clone(),
        name: " Beta ".into(),
        url: "b.com".into(),
        workspace: w.clone(),
        share_with,
        notifications: false,
        show_count: false,
        keep_awake: true,
    };
    r.d.act(edit(None));
    let v = r.view_of(&b);
    assert_eq!((v.name.as_str(), v.notifications, v.show_count, v.keep_awake), ("Beta", false, false, true));
    assert!(r.engine.take().is_empty());
    r.d.act(edit(Some(a.clone())));
    let calls = r.engine.take();
    assert_eq!(calls[..3], [format!("close {b}"), format!("clear {b}"), format!("open {b} https://b.com/")]);
    assert_eq!(r.view_of(&b).shares_with, vec![a]);
}

#[test]
fn only_empty_workspaces_can_go() {
    let mut r = rig();
    let a = r.add("A", "a.com");
    let home = r.add_in("new:Home", "C", "c.com", None);
    let ids: Vec<_> = r.snap().workspaces.iter().map(|w| w.id.clone()).collect();
    assert_eq!(r.d.act(Action::RemoveWorkspace { id: ids[1].clone() }).workspaces.len(), 2);
    r.d.act(Action::RemoveApp { id: home });
    let s = r.d.act(Action::RemoveWorkspace { id: ids[1].clone() });
    assert_eq!((s.workspaces.len(), s.active), (1, Some(a)));
    let s = r.d.act(Action::RenameWorkspace { id: ids[0].clone(), name: "Studio".into() });
    assert_eq!(s.workspaces[0].name, "Studio");
}

#[test]
fn standalone_creation_direct_jumps_and_cleanup() {
    use ingle_core::contracts::model::Scope;
    let mut r = rig();
    r.add("A", "a.com");
    let b = r.add("B", "b.com");
    let s = r.d.act(Action::CreateWorkspace { name: " Home ".into() });
    assert_eq!(s.view, View::AddApp);
    let home = &s.workspaces[1];
    assert!(home.open && home.name == "Home");
    let c = r.add_in(&home.id, "C", "c.com", None);
    r.d.act(Action::SelectApp { id: b.clone() });
    r.d.act(Action::SelectApp { id: c.clone() });
    assert_eq!(r.d.act(Action::OpenWorkspaceNumber { number: 1 }).active, Some(b));
    for scope in [Scope::Workspace(home.id.clone()), Scope::App(c.clone())] {
        r.d.act(Action::StartQuiet { scope, until: None });
    }
    r.d.act(Action::RemoveApp { id: c });
    assert!(r.d.act(Action::RemoveWorkspace { id: home.id.clone() }).quiet.is_empty());
}

#[test]
fn an_import_opens_the_new_workspace_from_settings() {
    let mut source = rig();
    source.add("Work mail", "mail.example");
    let file = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(file.path(), ingle_core::setup::export(&source.store.library.borrow())).unwrap();
    let mut r = rig();
    r.d.act(Action::Show { view: View::Settings });
    let s = r.d.act(Action::ImportSetup { path: file.path().to_string_lossy().into() });
    assert_eq!(s.view, View::Page);
    assert!(s.workspaces[0].open);
    assert_eq!(s.active.as_ref(), Some(&s.workspaces[0].apps[0].id));
}

#[test]
fn every_sidebar_combination_is_independent_of_selection_and_survives_a_restart() {
    use ingle_core::director::Director;
    for mask in 0..8 {
        let mut r = rig();
        let a = r.add("A", "a.com");
        r.add_in("new:Home", "B", "b.com", None);
        let c = r.add_in("new:Studio", "C", "c.com", None);
        let original = r.snap();
        assert!(original.workspaces.iter().all(|w| w.expanded));
        let expected: Vec<bool> = (0..3).map(|i| mask & (1 << i) != 0).collect();
        let layout =
            |s: &ingle_core::contracts::ipc::Snapshot| s.workspaces.iter().map(|w| w.expanded).collect::<Vec<_>>();
        r.engine.take();
        for (i, w) in original.workspaces.iter().enumerate() {
            if !expected[i] {
                let s = r.d.act(Action::ToggleWorkspace { id: w.id.clone() });
                assert_eq!(s.active.as_ref(), Some(&c));
                assert!(s.workspaces[2].open);
            }
        }
        assert!(r.engine.take().is_empty());
        assert_eq!(layout(&r.d.act(Action::SelectApp { id: a })), expected);
        assert_eq!(layout(&r.d.act(Action::OpenWorkspaceNumber { number: 2 })), expected);
        let mut restored = Director::new(r.engine, r.store, r.env, (1280.0, 768.0)).unwrap();
        let s = restored.start();
        assert_eq!(layout(&s), expected);
        assert!(s.workspaces[1].open);
    }
}

#[test]
fn old_libraries_keep_their_layout_and_new_workspaces_leave_it_alone() {
    use ingle_core::director::Director;
    let mut r = rig();
    r.add("A", "a.com");
    r.add_in("new:Home", "B", "b.com", None);
    for w in &mut r.store.library.borrow_mut().workspaces {
        w.expanded = None;
    }
    let mut restored = Director::new(r.engine, r.store, r.env, (1280.0, 768.0)).unwrap();
    let s = restored.start();
    assert!(!s.workspaces[0].expanded && s.workspaces[1].expanded);
    let s = restored.act(Action::CreateWorkspace { name: "Studio".into() });
    assert_eq!(s.workspaces.iter().map(|w| w.expanded).collect::<Vec<_>>(), [false, true, true]);
    let s = restored.act(Action::ToggleWorkspace { id: "missing".into() });
    assert!(s.error.is_some());
}

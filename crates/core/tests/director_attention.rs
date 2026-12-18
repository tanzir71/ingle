mod common;
use common::rig;
use ingle_core::contracts::engine::Signal;
use ingle_core::contracts::ipc::{Action, Status, Strip};
use ingle_core::contracts::model::Scope;

#[test]
fn counts_reach_the_row_the_workspace_and_the_taskbar() {
    let mut r = rig();
    let a = r.add("A", "a.com");
    let b = r.add_in("new:Home", "Mail", "mail.google.com", Some("gmail"));
    r.engine.take();
    r.title(&a, "(4) Chat");
    r.title(&b, "Inbox (12) - me - Gmail");
    assert_eq!(r.engine.take(), ["badge 4", "badge 16"]);
    let s = r.snap();
    assert_eq!((s.workspaces[0].count, s.workspaces[1].count), (4, 12));
    r.title(&a, "• Chat");
    let s = r.snap();
    assert_eq!((r.status(&a), s.workspaces[0].count, s.workspaces[0].dot), (Status::Dot, 0, true));
    assert_eq!(r.engine.take(), ["badge 12"]);
}

#[test]
fn the_apps_own_badge_beats_the_title() {
    let mut r = rig();
    let a = r.add("A", "a.com");
    r.title(&a, "(4) Chat");
    r.d.signal(Signal::Report { app: a.clone(), json: r#"{"badge":7,"notes":[]}"#.into() });
    assert_eq!(r.status(&a), Status::Count(7));
    r.d.signal(Signal::Report { app: a.clone(), json: r#"{"badge":null,"notes":[]}"#.into() });
    assert_eq!(r.status(&a), Status::Count(7));
    r.d.signal(Signal::Report { app: a.clone(), json: r#"{"badge":0}"#.into() });
    assert_eq!(r.status(&a), Status::Live);
}

#[test]
fn notifications_respect_quiet_and_the_switch() {
    let mut r = rig();
    let a = r.add("Chat", "a.com");
    let note = Signal::Report { app: a.clone(), json: r#"{"notes":[{"title":"Mira","body":"Hi"}]}"#.into() };
    r.engine.take();
    r.d.signal(note.clone());
    assert_eq!(r.engine.take(), ["notify Chat: Mira / Hi"]);
    r.d.act(Action::StartQuiet { scope: Scope::All, until: Some(5000) });
    assert_eq!(r.status(&a), Status::Quiet);
    r.d.signal(note.clone());
    assert!(r.engine.take().is_empty());
    r.title(&a, "(2) Chat");
    assert_eq!(r.status(&a), Status::Count(2));
    r.title(&a, "Chat");
    r.engine.take();
    r.tick(5000);
    assert_eq!((r.status(&a), r.snap().quiet.len()), (Status::Live, 0));
    r.d.signal(note);
    assert_eq!(r.engine.take(), ["notify Chat: Mira / Hi"]);
}

#[test]
fn quiet_names_are_ready_to_show() {
    let mut r = rig();
    let a = r.add("Chat", "a.com");
    let w = r.snap().workspaces[0].id.clone();
    r.d.act(Action::StartQuiet { scope: Scope::App(a), until: None });
    r.d.act(Action::StartQuiet { scope: Scope::Workspace(w.clone()), until: None });
    let names: Vec<_> = r.snap().quiet.iter().map(|q| q.name.clone()).collect();
    assert_eq!(names, ["Chat", "Everything in Work"]);
    assert_eq!(r.d.act(Action::EndQuiet { scope: Scope::Workspace(w) }).quiet.len(), 1);
}

#[test]
fn saved_pages_come_back_once() {
    let mut r = rig();
    let a = r.add("Notion", "notion.so");
    r.loaded(&a, "https://www.notion.so/returns");
    r.title(&a, "Returns policy");
    r.d.act(Action::SaveLater { due: None });
    r.env.time.set(1500);
    let s = r.d.act(Action::SaveLater { due: Some(9000) });
    assert_eq!((s.later[0].due, s.later[1].due), (Some(9000), None));
    assert_eq!((s.later[0].title.as_str(), s.later[0].app_name.as_str()), ("Returns policy", "Notion"));
    r.engine.take();
    r.tick(7499);
    assert!(r.engine.take().is_empty());
    r.tick(1);
    r.tick(500);
    assert_eq!(r.engine.take(), ["notify Returns policy / Saved from Notion. It is back."]);
    let s = r.snap();
    assert!(s.later[0].is_back && !s.later[1].is_back);
    let s = r.d.act(Action::OpenSaved { id: s.later[0].id.clone() });
    assert_eq!((s.later.len(), s.active), (1, Some(a.clone())));
    assert_eq!(r.engine.take(), [format!("go {a} https://www.notion.so/returns")]);
    assert!(r.d.act(Action::RemoveSaved { id: s.later[0].id.clone() }).later.is_empty());
}

#[test]
fn a_saved_page_wakes_its_app_on_that_page() {
    let mut r = rig();
    let a = r.add("Notion", "notion.so");
    r.loaded(&a, "https://www.notion.so/returns");
    let id = r.d.act(Action::SaveLater { due: None }).later[0].id.clone();
    r.loaded(&a, "https://www.notion.so/other");
    r.d.act(Action::Sleep { id: a.clone() });
    r.loaded(&a, "about:blank");
    r.engine.take();
    r.d.act(Action::OpenSaved { id });
    assert_eq!(r.engine.take()[0], format!("open {a} https://www.notion.so/returns"));
}

#[test]
fn offline_shows_a_strip() {
    let mut r = rig();
    r.add("A", "a.com");
    assert_eq!(r.d.act(Action::Online { online: false }).strip, Some(Strip::Offline));
    assert_eq!(r.d.act(Action::Online { online: true }).strip, None);
}

#[test]
fn nothing_new_gives_no_snapshot() {
    let mut r = rig();
    r.add("A", "a.com");
    r.snap();
    assert!(r.d.signal(Signal::Tick).is_none());
}

#[test]
fn quiet_defers_a_due_notification_but_keeps_the_reminder_visible() {
    let mut r = rig();
    let a = r.add("Mail", "mail.example");
    let w = r.snap().workspaces[0].id.clone();
    for scope in [Scope::App(a), Scope::Workspace(w), Scope::All] {
        let now = r.env.time.get();
        r.d.act(Action::SaveLater { due: Some(now + 500) });
        r.d.act(Action::StartQuiet { scope, until: Some(now + 1000) });
        r.engine.take();
        r.tick(500);
        assert!(r.snap().later.iter().all(|entry| entry.is_back));
        assert!(r.engine.take().is_empty());
        r.tick(500);
        r.tick(500);
        assert_eq!(r.engine.take(), ["notify Mail / Saved from Mail. It is back."]);
    }
}

#[test]
fn save_uses_the_current_route_even_before_the_next_tick_and_restarts_a_stopped_app() {
    use ingle_core::contracts::ipc::View;
    let mut r = rig();
    let a = r.add("A", "a.com");
    r.loaded(&a, "https://a.com/app");
    r.engine.urls.borrow_mut().insert(a.clone(), "https://a.com/thread".into());
    let saved = r.d.act(Action::SaveLater { due: None }).later[0].id.clone();
    assert_eq!(r.store.library.borrow().later[0].url, "https://a.com/thread");
    for _ in 0..4 {
        r.d.signal(Signal::Crashed { app: a.clone() });
    }
    assert_eq!(r.snap().view, View::Stopped);
    let opened = r.d.act(Action::OpenSaved { id: saved });
    assert_eq!(opened.view, View::Page);
    assert!(opened.later.is_empty());
    assert_eq!(r.engine.specs.borrow().last().unwrap().url, "https://a.com/thread");
}

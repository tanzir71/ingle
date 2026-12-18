mod common;
use common::rig;
use ingle_core::contracts::engine::Signal;
use ingle_core::contracts::ipc::{Action, Panel, Status, Strip, View};

const FULL: &str = "208,40 1072x728";

#[test]
fn opens_shows_and_switches_with_one_visible_page() {
    let mut r = rig();
    let a = r.add("A", "a.com");
    assert_eq!(r.engine.take(), [format!("open {a} https://a.com/"), format!("show {a} {FULL}")]);
    let b = r.add("B", "b.com");
    assert_eq!(r.engine.take(), [format!("hide {a}"), format!("open {b} https://b.com/"), format!("show {b} {FULL}")]);
    r.d.act(Action::SelectApp { id: a.clone() });
    assert_eq!(r.engine.take(), [format!("hide {b}"), format!("show {a} {FULL}")]);
}

#[test]
fn panels_and_the_command_list_move_the_page() {
    let mut r = rig();
    let a = r.add("A", "a.com");
    r.engine.take();
    r.d.act(Action::Panel { panel: Some(Panel::Later) });
    r.d.act(Action::Panel { panel: None });
    r.d.act(Action::Command { height: 172.0 });
    r.d.act(Action::Command { height: 0.0 });
    r.d.signal(Signal::Resized { w: 1000.0, h: 768.0 });
    assert_eq!(
        r.engine.take(),
        [
            format!("place {a} 208,40 776x728"),
            format!("place {a} {FULL}"),
            format!("place {a} 208,212 1072x728"),
            format!("place {a} {FULL}"),
            format!("place {a} 208,40 792x728"),
        ]
    );
}

#[test]
fn shell_pages_hide_the_web_page() {
    let mut r = rig();
    let a = r.add("A", "a.com");
    r.engine.take();
    assert_eq!(r.d.act(Action::Show { view: View::Settings }).view, View::Settings);
    assert_eq!(r.engine.take(), [format!("hide {a}"), "focus shell".into()]);
    assert_eq!(r.d.act(Action::Show { view: View::Page }).view, View::Page);
    assert_eq!(r.engine.take(), [format!("show {a} {FULL}")]);
}

#[test]
fn start_opens_the_active_app_first_and_one_more_per_tick() {
    let mut r = rig();
    let (a, b, c) = (r.add("A", "a.com"), r.add("B", "b.com"), r.add("C", "c.com"));
    let mut again = rig();
    *again.store.library.borrow_mut() = r.store.library.borrow().clone();
    again.d = ingle_core::director::Director::new(
        again.engine.clone(),
        again.store.clone(),
        again.env.clone(),
        (1280.0, 768.0),
    )
    .unwrap();
    again.d.start();
    assert_eq!(again.engine.take(), [format!("open {c} https://c.com/"), format!("show {c} {FULL}")]);
    again.tick(500);
    assert_eq!(again.engine.take(), [format!("open {a} https://a.com/")]);
    again.tick(500);
    assert_eq!(again.engine.take(), [format!("open {b} https://b.com/")]);
}

#[test]
fn sleep_lets_the_page_save_then_closes_it() {
    let mut r = rig();
    let a = r.add("A", "a.com");
    r.loaded(&a, "https://a.com/inbox/7");
    r.engine.take();
    assert_eq!(r.d.act(Action::Sleep { id: a.clone() }).view, View::Asleep);
    assert_eq!(r.engine.take(), [format!("hide {a}"), format!("go {a} about:blank"), "focus shell".into()]);
    assert_eq!(r.status(&a), Status::Asleep);
    r.loaded(&a, "about:blank");
    assert_eq!(r.engine.take(), [format!("close {a}")]);
    assert_eq!(r.d.act(Action::Wake { id: a.clone() }).view, View::Page);
    assert_eq!(r.engine.take(), [format!("open {a} https://a.com/inbox/7"), format!("show {a} {FULL}")]);
}

#[test]
fn a_page_that_never_answers_is_closed_after_three_seconds() {
    let mut r = rig();
    let a = r.add("A", "a.com");
    r.d.act(Action::Sleep { id: a.clone() });
    r.engine.take();
    r.tick(2999);
    assert!(r.engine.take().is_empty());
    r.tick(1);
    assert_eq!(r.engine.take(), [format!("close {a}")]);
}

#[test]
fn waking_at_once_waits_for_the_page_that_is_saving() {
    let mut r = rig();
    let a = r.add("A", "a.com");
    r.d.act(Action::Sleep { id: a.clone() });
    r.engine.take();
    r.d.act(Action::SelectApp { id: a.clone() });
    assert!(r.engine.take().is_empty());
    r.loaded(&a, "about:blank");
    assert_eq!(r.engine.take(), [format!("close {a}"), format!("open {a} https://a.com/"), format!("show {a} {FULL}")]);
}

#[test]
fn signed_out_is_noticed_only_after_a_sign_in() {
    let mut r = rig();
    let a = r.add("Ops", "ops.example.com");
    r.loaded(&a, "https://ops.example.com/login");
    assert_eq!(r.status(&a), Status::Live);
    r.loaded(&a, "https://ops.example.com/board");
    r.title(&a, "(5) Board");
    assert_eq!(r.status(&a), Status::Count(5));
    r.env.time.set(2000);
    r.loaded(&a, "https://ops.example.com/login");
    assert_eq!(r.status(&a), Status::SignIn);
    assert_eq!(r.snap().strip, Some(Strip::SignedOut(2000)));
    assert_eq!(r.d.act(Action::DismissStrip).strip, None);
    assert_eq!(r.status(&a), Status::SignIn);
    r.loaded(&a, "https://ops.example.com/board");
    assert_eq!(r.status(&a), Status::Live);
}

#[test]
fn google_refusal_has_its_own_page_and_a_way_out() {
    let mut r = rig();
    let w = "new:Work";
    let a = r.add_in(w, "Gmail", "mail.google.com", Some("gmail"));
    r.loaded(&a, "https://accounts.google.com/v3/signin/rejected?rrk=46");
    assert_eq!(r.snap().view, View::GoogleRefused);
    assert_eq!(r.status(&a), Status::SignIn);
    r.engine.take();
    r.d.act(Action::OpenInBrowser);
    assert_eq!(r.engine.take(), ["browser https://mail.google.com/"]);
    assert_eq!(r.d.act(Action::Restart { id: a }).view, View::Page);
}

#[test]
fn a_crash_loop_stops_and_can_be_started_again() {
    let mut r = rig();
    let a = r.add("A", "a.com");
    r.engine.take();
    for _ in 0..3 {
        r.d.signal(Signal::Crashed { app: a.clone() });
    }
    assert_eq!(r.engine.take(), vec![format!("reload {a}"); 3]);
    r.d.signal(Signal::Crashed { app: a.clone() });
    assert_eq!((r.snap().view, r.status(&a)), (View::Stopped, Status::Stopped));
    r.engine.take();
    assert_eq!(r.d.act(Action::Restart { id: a.clone() }).view, View::Page);
    assert_eq!(r.engine.take(), [format!("open {a} https://a.com/"), format!("show {a} {FULL}")]);
}

#[test]
fn losing_the_engine_brings_every_page_back() {
    let mut r = rig();
    let (a, b) = (r.add("A", "a.com"), r.add("B", "b.com"));
    r.engine.take();
    r.d.signal(Signal::EngineLost);
    assert_eq!(
        r.engine.take(),
        [format!("close {a}"), format!("close {b}"), format!("open {b} https://b.com/"), format!("show {b} {FULL}")]
    );
    r.tick(500);
    assert_eq!(r.engine.take(), [format!("open {a} https://a.com/")]);
}

#[test]
fn sign_out_clears_every_app_that_shares_it() {
    let mut r = rig();
    let a = r.add("A", "a.com");
    let w = r.snap().workspaces[0].id.clone();
    let b =
        r.d.act(Action::AddApp {
            name: "B".into(),
            url: "b.com".into(),
            service: None,
            workspace: w,
            share_with: Some(a.clone()),
        })
        .active
        .unwrap();
    r.engine.take();
    r.d.act(Action::SignOut { id: b.clone() });
    assert_eq!(
        r.engine.take(),
        [
            format!("close {a}"),
            format!("close {b}"),
            format!("clear {a}"),
            format!("open {b} https://b.com/"),
            format!("show {b} {FULL}"),
        ]
    );
    let profile = r.engine.specs.borrow().last().unwrap().profile.clone();
    assert!(profile != a && profile != b);
    assert_eq!(r.view_of(&a).shares_with, vec![b]);
}

#[test]
fn typed_addresses_open_in_the_active_app() {
    let mut r = rig();
    let a = r.add("A", "a.com");
    r.engine.take();
    r.d.act(Action::Go { url: "a.com/settings".into() });
    r.d.act(Action::Back);
    assert_eq!(r.engine.take(), [format!("go {a} https://a.com/settings"), format!("back {a}")]);
    assert!(r.d.act(Action::Go { url: "??".into() }).error.is_some());
}

#[test]
fn same_document_routes_update_the_library_and_detect_sign_out() {
    let mut r = rig();
    let a = r.add("A", "a.com");
    r.engine.urls.borrow_mut().insert(a.clone(), "https://a.com/inbox/9".into());
    r.tick(500);
    assert_eq!(r.store.library.borrow().apps[0].last_url.as_deref(), Some("https://a.com/inbox/9"));
    r.engine.urls.borrow_mut().insert(a.clone(), "https://a.com/login".into());
    r.tick(500);
    assert_eq!(r.status(&a), Status::SignIn);
    assert_eq!(r.snap().strip, Some(Strip::SignedOut(2000)));
    assert_eq!(r.store.library.borrow().apps[0].last_url.as_deref(), Some("https://a.com/inbox/9"));
}

#[test]
fn a_refused_popup_affects_only_its_owner() {
    let mut r = rig();
    let a = r.add("A", "a.com");
    let b = r.add("B", "b.com");
    r.d.signal(Signal::PopupRefused { app: a.clone() });
    assert_eq!(r.snap().view, View::Page);
    assert_eq!(r.status(&b), Status::Live);
    assert_eq!(r.d.act(Action::SelectApp { id: a }).view, View::GoogleRefused);
}

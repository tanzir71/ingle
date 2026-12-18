mod common;
use common::{rig, Rig};
use ingle_core::contracts::engine::Signal;
use ingle_core::contracts::ipc::{Action, View};
use ingle_core::contracts::model::{KeptCookie, Settings};

fn two(r: &mut Rig) -> (String, String) {
    let ids = (r.add("A", "a.com"), r.add("B", "b.com"));
    r.engine.take();
    ids
}

fn cookie() -> KeptCookie {
    KeptCookie {
        name: "sid".into(),
        value: "v".into(),
        domain: "a.com".into(),
        path: "/".into(),
        secure: true,
        http_only: true,
        same_site: String::new(),
    }
}

#[test]
fn every_page_gets_time_to_save() {
    let mut r = rig();
    let (a, b) = two(&mut r);
    let s = r.d.act(Action::Quit);
    assert_eq!((s.view, s.closing), (View::Closing, Some((0, 2))));
    assert_eq!(
        r.engine.take(),
        [format!("go {a} about:blank"), format!("go {b} about:blank"), format!("hide {b}"), "focus shell".into()]
    );
    r.loaded(&a, "about:blank");
    assert_eq!(r.snap().closing, Some((1, 2)));
    r.d.signal(Signal::Crashed { app: b.clone() });
    assert!(r.engine.take().is_empty());
    r.tick(500);
    assert_eq!(r.engine.take(), [format!("close {a}"), format!("close {b}"), "exit".into()]);
    r.tick(500);
    assert!(r.engine.take().is_empty());
}

#[test]
fn a_stuck_page_cannot_block_the_exit() {
    let mut r = rig();
    two(&mut r);
    r.d.act(Action::Quit);
    r.tick(2999);
    assert!(!r.engine.take().contains(&"exit".to_string()));
    r.tick(1);
    assert!(r.engine.take().contains(&"exit".to_string()));
}

#[test]
fn quit_now_skips_the_wait() {
    let mut r = rig();
    two(&mut r);
    r.d.act(Action::Quit);
    r.d.act(Action::QuitNow);
    assert_eq!(r.engine.take().last().unwrap(), "exit");
}

#[test]
fn short_cookies_are_kept_and_given_back() {
    let mut r = rig();
    let a = r.add("A", "a.com");
    r.engine.cookies.borrow_mut().insert(a.clone(), vec![cookie()]);
    r.d.act(Action::Quit);
    assert_eq!(r.store.cookies.borrow().get(&a), Some(&vec![cookie()]));
    let mut r = rig();
    let a = r.add("A", "a.com");
    r.engine.cookies.borrow_mut().insert(a.clone(), vec![cookie()]);
    r.d.act(Action::Sleep { id: a.clone() });
    r.d.act(Action::Wake { id: a });
    assert_eq!(r.engine.specs.borrow().last().unwrap().cookies, vec![cookie()]);
}

#[test]
fn both_safety_features_can_be_switched_off() {
    let mut r = rig();
    let a = r.add("A", "a.com");
    r.engine.cookies.borrow_mut().insert(a.clone(), vec![cookie()]);
    let settings = Settings { safe_close: false, keep_short_cookies: false, ..Settings::default() };
    r.d.act(Action::SetSettings { settings });
    r.engine.take();
    r.d.act(Action::Quit);
    assert_eq!(r.engine.take(), [format!("close {a}"), "exit".into()]);
    assert!(r.store.cookies.borrow().is_empty());
}

#[test]
fn the_window_button_hides_or_quits() {
    let mut r = rig();
    r.d.signal(Signal::WindowClose);
    assert_eq!(r.engine.take(), ["hide window"]);
    r.d.act(Action::SetSettings { settings: Settings { close_to_tray: false, ..Settings::default() } });
    r.d.signal(Signal::WindowClose);
    assert_eq!(r.engine.take(), ["exit"]);
}

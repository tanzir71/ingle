use ingle_core::contracts::engine::Signal;
use ingle_core::contracts::fakes::{FakeEngine, FakeEnv, FakeStore};
use ingle_core::contracts::ipc::{Action, Status};
use ingle_core::director::Director;
use ingle_core::mailbox::{serve, Mailbox};
use std::thread;

fn running() -> Mailbox {
    let (mailbox, letters) = Mailbox::new();
    thread::spawn(move || {
        let director = Director::new(FakeEngine::default(), FakeStore::default(), FakeEnv::default(), (1280.0, 768.0));
        serve(director.unwrap(), letters, |_| {});
    });
    mailbox
}

fn add(name: &str) -> Action {
    Action::AddApp {
        name: name.into(),
        url: "a.com".into(),
        service: None,
        workspace: "new:Work".into(),
        share_with: None,
    }
}

#[test]
fn ask_returns_the_new_snapshot() {
    let mailbox = running();
    let s = mailbox.ask(add("A")).unwrap();
    assert_eq!(s.workspaces[0].apps[0].name, "A");
}

#[test]
fn signals_and_tells_arrive_in_order() {
    let mailbox = running();
    let id = mailbox.ask(add("A")).unwrap().active.unwrap();
    mailbox.signal(Signal::Title { app: id.clone(), title: "(2) A".into() });
    mailbox.tell(Action::Sleep { id });
    let s = mailbox.ask(Action::Hello).unwrap();
    assert_eq!(s.title, "");
    assert_eq!(s.workspaces[0].apps[0].status, Status::Asleep);
}

#[test]
fn many_threads_can_ask_at_once() {
    let mailbox = running();
    let threads: Vec<_> = (0..8)
        .map(|i| {
            let m = mailbox.clone();
            thread::spawn(move || m.ask(add(&format!("app {i}"))).unwrap())
        })
        .collect();
    for t in threads {
        t.join().unwrap();
    }
    assert_eq!(mailbox.ask(Action::Hello).unwrap().workspaces.len(), 8);
}

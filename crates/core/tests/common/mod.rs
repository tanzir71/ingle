//! A director with fake ports, shared by the director tests.
#![allow(dead_code)]
use ingle_core::contracts::engine::Signal;
use ingle_core::contracts::fakes::{FakeEngine, FakeEnv, FakeStore};
use ingle_core::contracts::ipc::{Action, AppView, Snapshot, Status};
use ingle_core::director::Director;

pub struct Rig {
    pub d: Director<FakeEngine, FakeStore, FakeEnv>,
    pub engine: FakeEngine,
    pub store: FakeStore,
    pub env: FakeEnv,
}

/// A window of 1280 x 768 and an empty library. The clock stands at 1000.
pub fn rig() -> Rig {
    let (engine, store, env) = (FakeEngine::default(), FakeStore::default(), FakeEnv::default());
    env.time.set(1000);
    let d = Director::new(engine.clone(), store.clone(), env.clone(), (1280.0, 768.0)).unwrap();
    Rig { d, engine, store, env }
}

impl Rig {
    /// Adds an app in workspace "Work" (created on first use) and returns its id.
    pub fn add(&mut self, name: &str, url: &str) -> String {
        let work = self.snap().workspaces.first().map(|w| w.id.clone());
        self.add_in(&work.unwrap_or("new:Work".into()), name, url, None)
    }
    pub fn add_in(&mut self, workspace: &str, name: &str, url: &str, service: Option<&str>) -> String {
        let s = self.d.act(Action::AddApp {
            name: name.into(),
            url: url.into(),
            service: service.map(|s| s.into()),
            workspace: workspace.into(),
            share_with: None,
        });
        assert_eq!(s.error, None);
        s.active.unwrap()
    }
    pub fn snap(&mut self) -> Snapshot {
        self.d.act(Action::Hello)
    }
    pub fn view_of(&mut self, id: &str) -> AppView {
        let s = self.snap();
        s.workspaces.iter().flat_map(|w| &w.apps).find(|a| a.id == id).unwrap().clone()
    }
    pub fn status(&mut self, id: &str) -> Status {
        self.view_of(id).status
    }
    pub fn loaded(&mut self, id: &str, url: &str) {
        self.d.signal(Signal::Loaded { app: id.into(), url: url.into() });
    }
    pub fn title(&mut self, id: &str, title: &str) {
        self.d.signal(Signal::Title { app: id.into(), title: title.into() });
    }
    pub fn tick(&mut self, ms: i64) {
        self.env.time.set(self.env.time.get() + ms);
        self.d.signal(Signal::Tick);
    }
}

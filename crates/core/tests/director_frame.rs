mod common;
use common::rig;
use ingle_core::contracts::ipc::{Action, Panel, View};

#[test]
fn an_empty_library_starts_with_the_first_run() {
    let mut r = rig();
    let s = r.d.start();
    assert_eq!((s.view, s.active, s.workspaces.len()), (View::FirstRun, None, 0));
}

#[test]
fn shell_pages_and_panels_are_remembered() {
    let mut r = rig();
    assert_eq!(r.d.act(Action::Show { view: View::Settings }).view, View::Settings);
    assert_eq!(r.d.act(Action::Panel { panel: Some(Panel::Quiet) }).panel, Some(Panel::Quiet));
    assert_eq!(r.d.act(Action::Show { view: View::Page }).view, View::FirstRun);
}

#[test]
fn changes_are_saved_once() {
    let mut r = rig();
    r.snap();
    assert_eq!(r.store.saves.get(), 0);
    let mut settings = r.snap().settings;
    settings.rail = true;
    r.d.act(Action::SetSettings { settings });
    r.snap();
    assert_eq!(r.store.saves.get(), 1);
}

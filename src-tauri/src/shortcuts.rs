//! Shortcuts that work while a web page has the keyboard.
//! They are registered with the system only while an Ingle window is in front.
use ingle_core::contracts::ipc::{Action, EVENT_SHORTCUT};
use ingle_core::mailbox::Mailbox;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

const MAIN: Modifiers = if cfg!(target_os = "macos") { Modifiers::SUPER } else { Modifiers::CONTROL };

enum Press {
    /// Told to the shell as `EVENT_SHORTCUT`.
    Shell(&'static str),
    Act(Action),
}

fn table() -> Vec<(Shortcut, Press)> {
    let digits = [
        Code::Digit1,
        Code::Digit2,
        Code::Digit3,
        Code::Digit4,
        Code::Digit5,
        Code::Digit6,
        Code::Digit7,
        Code::Digit8,
        Code::Digit9,
    ];
    let mut list = vec![
        (Shortcut::new(Some(MAIN), Code::KeyT), Press::Shell("command")),
        (Shortcut::new(Some(MAIN | Modifiers::SHIFT), Code::KeyS), Press::Shell("later")),
        (Shortcut::new(Some(Modifiers::CONTROL), Code::Tab), Press::Act(Action::NextApp { back: false })),
        (
            Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::Tab),
            Press::Act(Action::NextApp { back: true }),
        ),
    ];
    for (i, code) in digits.into_iter().enumerate() {
        let key = Shortcut::new(Some(MAIN | Modifiers::ALT), code);
        list.push((key, Press::Act(Action::OpenWorkspaceNumber { number: i + 1 })));
    }
    list
}

pub fn set_active(app: &AppHandle, on: bool) {
    let keys = app.global_shortcut();
    for (key, _) in table() {
        // Another program may own a shortcut. The rest must still work.
        let _ = if on { keys.register(key) } else { keys.unregister(key) };
    }
}

pub fn pressed(app: &AppHandle, key: &Shortcut, state: ShortcutState) {
    if state != ShortcutState::Pressed {
        return;
    }
    let Some((_, press)) = table().into_iter().find(|(k, _)| k == key) else {
        return;
    };
    match press {
        Press::Shell(name) => {
            if let Some(shell) = app.get_webview("shell") {
                let _ = shell.set_focus();
            }
            let _ = app.emit_to("shell", EVENT_SHORTCUT, name);
        }
        Press::Act(action) => app.state::<Mailbox>().tell(action),
    }
}

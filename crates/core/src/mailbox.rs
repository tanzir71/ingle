//! The host thread owns the director. Everyone else sends it letters.
//! This is what keeps the UI thread and the engine from waiting for each other.
use crate::contracts::engine::{Engine, Env, Signal, Store};
use crate::contracts::ipc::{Action, Snapshot};
use crate::director::Director;
use std::sync::mpsc::{channel, sync_channel, Receiver, Sender, SyncSender};
use std::thread;
use std::time::Duration;

pub enum Letter {
    Act(Action, SyncSender<Snapshot>),
    Signal(Signal),
}

#[derive(Clone)]
pub struct Mailbox(Sender<Letter>);

impl Mailbox {
    pub fn new() -> (Mailbox, Receiver<Letter>) {
        let (tx, rx) = channel();
        (Mailbox(tx), rx)
    }

    /// Never waits. Safe on the UI thread.
    pub fn signal(&self, signal: Signal) {
        let _ = self.0.send(Letter::Signal(signal));
    }

    /// Never waits and drops the answer. Safe on the UI thread.
    pub fn tell(&self, action: Action) {
        let (tx, _rx) = sync_channel(1);
        let _ = self.0.send(Letter::Act(action, tx));
    }

    /// Waits for the answer. Never call this on the UI thread.
    pub fn ask(&self, action: Action) -> Result<Snapshot, String> {
        let (tx, rx) = sync_channel(1);
        self.0.send(Letter::Act(action, tx)).map_err(|_| "Ingle is closing".to_string())?;
        rx.recv().map_err(|_| "Ingle is closing".to_string())
    }
}

/// Sends `Signal::Tick` every 500 ms until the host thread is gone.
pub fn start_ticking(mailbox: Mailbox) {
    thread::spawn(move || loop {
        thread::sleep(Duration::from_millis(500));
        if mailbox.0.send(Letter::Signal(Signal::Tick)).is_err() {
            return;
        }
    });
}

/// Runs the director until every mailbox is dropped. `publish` gets each new snapshot.
pub fn serve<E: Engine, S: Store, V: Env>(
    mut director: Director<E, S, V>,
    letters: Receiver<Letter>,
    mut publish: impl FnMut(&Snapshot),
) {
    publish(&director.start());
    for letter in letters {
        match letter {
            Letter::Act(action, answer) => {
                let snapshot = director.act(action);
                publish(&snapshot);
                let _ = answer.send(snapshot);
            }
            Letter::Signal(signal) => {
                if let Some(snapshot) = director.signal(signal) {
                    publish(&snapshot);
                }
            }
        }
    }
}

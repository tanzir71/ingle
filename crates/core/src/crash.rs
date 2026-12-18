//! Decides whether a crashed page is loaded again.
use crate::contracts::model::Ms;

pub const WINDOW_MS: Ms = 5 * 60 * 1000;
pub const MAX_RELOADS: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Reload,
    Stop,
}

#[derive(Debug, Clone, Default)]
pub struct CrashLog {
    times: Vec<Ms>,
}

impl CrashLog {
    pub fn record(&mut self, now: Ms) -> Verdict {
        self.times.retain(|&t| now - t < WINDOW_MS);
        self.times.push(now);
        if self.times.len() > MAX_RELOADS {
            Verdict::Stop
        } else {
            Verdict::Reload
        }
    }

    pub fn clear(&mut self) {
        self.times.clear();
    }
}

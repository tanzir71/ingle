//! The real clock and real random ids.
use crate::contracts::engine::Env;
use crate::contracts::model::{Id, Ms};
use std::time::{SystemTime, UNIX_EPOCH};

pub struct RealEnv;

impl Env for RealEnv {
    fn now(&self) -> Ms {
        SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as Ms).unwrap_or(0)
    }
    fn new_id(&self) -> Id {
        let mut bytes = [0u8; 16];
        getrandom::fill(&mut bytes).expect("the system has randomness");
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }
}

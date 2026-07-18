//! The simplest possible `Clock`: the standard library. A tokio-backed clock
//! implements the very same port and swaps in without the engine noticing.

use std::time::Duration;

use domain::Clock;

pub struct StdClock;

impl StdClock {
    pub fn new() -> Self {
        Self
    }
}

impl Clock for StdClock {
    fn sleep_for(&self, duration: Duration) {
        std::thread::sleep(duration);
    }
}

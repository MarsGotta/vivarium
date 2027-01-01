//! What an assistant said last of whether it can answer, so that it is not asked at every turn.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use crate::base::locks::lock;

/// How long «not connected» holds: the author may sign in, install or update in a terminal, which nothing tells.
const AWAY_HOLDS: Duration = Duration::from_secs(30);

#[derive(Default)]
pub(super) struct Known(Mutex<Option<(bool, Instant)>>);

impl Known {
    /// Nothing when it has to be asked.
    pub(super) fn get(&self) -> Option<bool> {
        lock(&self.0).and_then(|(said, at)| still(said, at.elapsed()))
    }

    pub(super) fn hold(&self, said: Option<bool>) {
        *lock(&self.0) = said.map(|said| (said, Instant::now()));
    }

    /// It may have changed: it is asked again when next needed.
    pub(super) fn forget(&self) {
        self.hold(None);
    }
}

/// What an answer of that age still says.
fn still(said: bool, age: Duration) -> Option<bool> {
    (said || age < AWAY_HOLDS).then_some(said)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: Duration = Duration::from_secs(24 * 60 * 60);

    #[test]
    fn that_one_is_not_connected_holds_for_half_a_minute() {
        assert_eq!(still(false, Duration::from_secs(29)), Some(false));
        assert_eq!(still(false, Duration::from_secs(30)), None);
        assert_eq!(still(false, DAY), None);
    }

    #[test]
    fn one_told_not_connected_half_a_minute_ago_is_asked_again() {
        let past = Instant::now().checked_sub(AWAY_HOLDS);
        assert!(past.is_some(), "the clock has run for half a minute");
        let known = Known(Mutex::new(past.map(|at| (false, at))));
        assert_eq!(known.get(), None);
    }

    #[test]
    fn that_one_is_connected_holds_at_any_age() {
        assert_eq!(still(true, Duration::ZERO), Some(true));
        assert_eq!(still(true, DAY), Some(true));
    }
}

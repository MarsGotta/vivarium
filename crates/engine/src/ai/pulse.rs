//! The signs of life of an agent at work, so that a wait says that nobody answers only when nobody does.

use std::future::Future;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::engine::lock;

/// How often a sign is told at most, and how often one is told while the agent is halfway through an answer.
const EVERY: Duration = Duration::from_secs(5);

type Told = Box<dyn Fn() + Send + Sync>;

/// Shared by everything that reads what an agent prints. With nobody to tell, it does nothing.
#[derive(Clone, Default)]
pub(crate) struct Pulse(Arc<Signs>);

#[derive(Default)]
struct Signs {
    told: OnceLock<Told>,
    last: Mutex<Option<Instant>>,
}

impl Pulse {
    /// Says who is told. Only the first one given counts.
    pub(crate) fn tell(&self, told: impl Fn() + Send + Sync + 'static) {
        let _ = self.0.told.set(Box::new(told));
    }

    /// Something came from the agent.
    pub(super) fn beat(&self) {
        let Some(told) = self.0.told.get() else {
            return;
        };
        let mut last = lock(&self.0.last);
        if last.is_none_or(|at| at.elapsed() >= EVERY / 2) {
            *last = Some(Instant::now());
            told();
        }
    }

    /// Waits for what the agent prints next. While it is `halfway` through an answer its silence is thinking, not absence: the
    /// agent itself gives up on a service that has gone, and says so.
    pub(super) async fn over<T>(&self, halfway: bool, next: impl Future<Output = T>) -> T {
        tokio::pin!(next);
        loop {
            tokio::select! {
                biased;
                value = &mut next => {
                    self.beat();
                    return value;
                }
                () = tokio::time::sleep(EVERY), if halfway => self.beat(),
            }
        }
    }
}

/// Whether Claude Code is halfway through an answer once it has printed `event`.
pub(super) fn halfway(event: &Value, before: bool) -> bool {
    let kind = |value: &Value| value["type"].as_str().map(str::to_owned);
    match (kind(event).as_deref(), kind(&event["event"]).as_deref()) {
        (Some("stream_event"), Some("message_start")) => true,
        (Some("stream_event"), Some("message_stop")) | (Some("result"), _) => false,
        (Some("system"), _) if event["subtype"] == "api_retry" => false,
        _ => before,
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use serde_json::json;

    use super::*;

    fn counted() -> (Pulse, Arc<AtomicUsize>) {
        let (pulse, count) = (Pulse::default(), Arc::new(AtomicUsize::new(0)));
        let counter = count.clone();
        pulse.tell(move || {
            counter.fetch_add(1, Ordering::AcqRel);
        });
        (pulse, count)
    }

    #[test]
    fn what_comes_in_a_burst_is_one_sign() {
        let (pulse, count) = counted();
        (0..100).for_each(|_| pulse.beat());
        assert_eq!(count.load(Ordering::Acquire), 1);
    }

    #[tokio::test]
    async fn a_silence_is_a_sign_of_life_only_halfway_through_an_answer() {
        for (halfway, signs) in [(true, 1), (false, 0)] {
            let (pulse, count) = counted();
            let silence = pulse.over(halfway, std::future::pending::<()>());
            let waited = tokio::time::timeout(EVERY + Duration::from_secs(1), silence).await;
            assert!(waited.is_err());
            assert_eq!(count.load(Ordering::Acquire), signs, "halfway: {halfway}");
        }
    }

    #[test]
    fn an_answer_is_open_from_its_start_to_its_end() {
        let part = |kind: &str| json!({ "type": "stream_event", "event": { "type": kind } });
        let told = [
            (json!({ "type": "system", "subtype": "init" }), false),
            (part("message_start"), true),
            (part("content_block_delta"), true),
            (json!({ "type": "assistant", "message": {} }), true),
            (part("message_stop"), false),
            (json!({ "type": "user", "message": {} }), false),
            (part("message_start"), true),
            (json!({ "type": "system", "subtype": "api_retry" }), false),
            (part("message_start"), true),
            (json!({ "type": "result", "subtype": "success" }), false),
        ];
        let mut open = false;
        for (event, expected) in told {
            open = halfway(&event, open);
            assert_eq!(open, expected, "{event}");
        }
    }
}

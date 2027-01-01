//! The signs of life of an assistant at work, so that a wait says that nobody answers only when nobody does.

use std::future::Future;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::base::locks::lock;
use crate::team::assistants::record;

/// How often a sign is told at most, and how often one is told while the assistant is halfway through an answer.
const EVERY: Duration = Duration::from_secs(5);

/// How long an assistant may print nothing, while it is not thinking, before its run is taken for lost.
pub(super) const SILENCE: Duration = Duration::from_secs(15 * 60);

type Told = Box<dyn Fn() + Send + Sync>;

/// Shared by everything that reads what an assistant prints. With nobody to tell, it does nothing.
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

    /// Something came from the assistant.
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

    /// Waits for what the assistant prints next. While it is `halfway` through an answer its silence is thinking, not absence: the
    /// assistant itself gives up on a service that has gone, and says so. Otherwise `None` after [`SILENCE`].
    pub(super) async fn over<T>(&self, halfway: bool, next: impl Future<Output = T>) -> Option<T> {
        tokio::pin!(next);
        let silent = tokio::time::sleep(SILENCE);
        tokio::pin!(silent);
        loop {
            tokio::select! {
                biased;
                value = &mut next => {
                    self.beat();
                    return Some(value);
                }
                () = &mut silent, if !halfway => {
                    record::cut_off("silent", SILENCE);
                    return None;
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

/// The same for Codex, which prints nothing while it thinks: from the start of its turn, and from each
/// thing it does, it is at work until the turn ends. An error it prints is a service it is trying again.
pub(super) fn working(event: &Value, before: bool) -> bool {
    match event["type"].as_str() {
        Some("turn.started" | "item.started" | "item.updated" | "item.completed") => true,
        Some("turn.completed" | "turn.failed" | "error") => false,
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

    #[tokio::test(start_paused = true)]
    async fn a_silence_ends_a_run_unless_the_agent_is_thinking() {
        let pulse = Pulse::default();
        let silence = || std::future::pending::<()>();
        let start = tokio::time::Instant::now();
        assert_eq!(pulse.over(false, silence()).await, None);
        assert_eq!(start.elapsed().as_secs(), SILENCE.as_secs());
        let thinking = tokio::time::timeout(SILENCE * 3, pulse.over(true, silence()));
        assert!(thinking.await.is_err(), "it is still waited for");
    }

    #[test]
    fn codex_is_at_work_from_the_start_of_its_turn_to_its_end() {
        let told = [
            ("thread.started", false),
            ("turn.started", true),
            ("item.completed", true),
            ("error", false),
            ("item.started", true),
            ("turn.completed", false),
        ];
        let mut open = false;
        for (kind, expected) in told {
            open = working(&json!({ "type": kind }), open);
            assert_eq!(open, expected, "{kind}");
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

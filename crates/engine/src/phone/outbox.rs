//! What the phone keeps while what she asked waits for her Mac and while it brings what the Mac wrote.

use std::sync::Mutex;
use std::sync::atomic::AtomicU64;

use crate::phone::arrived::Arrivals;

#[derive(Default)]
pub(crate) struct Outbox {
    /// Held while the queue of her requests is read and written.
    pub(crate) queue: Mutex<()>,
    /// Held across a flush of the queue, so that two never send the same request.
    pub(crate) flushing: tokio::sync::Mutex<()>,
    /// Held across a sync, so that the ones the app starts and the ones a request starts go one after the other.
    pub(crate) syncing: tokio::sync::Mutex<()>,
    /// How many things the syncs of this phone brought from its Mac (`Engine::arrivals`).
    pub(crate) arrivals: AtomicU64,
    /// What the syncs brought from outside and she was not told yet.
    pub(crate) arrived: Mutex<Arrivals>,
}

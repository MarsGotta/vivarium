//! The connections that have not said a word yet. Anyone on the network can open one, so they have a small room of their own: when it
//! is full the one that has waited longest makes way for the new one, and no number of silent connections keeps a paired phone out.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use tokio_util::sync::CancellationToken;

/// How many connections may wait at the door without having said a word.
const ROOM: usize = 16;

#[derive(Default)]
struct Room {
    waiting: VecDeque<(u64, CancellationToken)>,
    next: u64,
}

/// The connections at the door.
#[derive(Default)]
pub(super) struct Strangers(Mutex<Room>);

/// One connection's place at the door, given back when it is dropped.
pub(super) struct Stranger {
    id: u64,
    out: CancellationToken,
    door: Arc<Strangers>,
}

impl Strangers {
    fn room(&self) -> MutexGuard<'_, Room> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A new connection comes to the door; the one that has waited longest leaves when there is no room.
    pub(super) fn enter(self: &Arc<Self>) -> Stranger {
        let mut room = self.room();
        room.next += 1;
        let (id, out) = (room.next, CancellationToken::new());
        room.waiting.push_back((id, out.clone()));
        if room.waiting.len() > ROOM
            && let Some((_, oldest)) = room.waiting.pop_front()
        {
            oldest.cancel();
        }
        Stranger {
            id,
            out,
            door: Arc::clone(self),
        }
    }
}

impl Stranger {
    /// Returns when the connection has to make way.
    pub(super) async fn put_out(&self) {
        self.out.cancelled().await;
    }
}

impl Drop for Stranger {
    fn drop(&mut self) {
        self.door.room().waiting.retain(|(id, _)| *id != self.id);
    }
}

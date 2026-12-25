//! The conversation a tool call belongs to. A live process outlives each reply, so the scope its tools
//! answer for is swapped in when a reply starts instead of being fixed when the server starts.

use std::sync::{Arc, RwLock};

use super::Scope;
use crate::ai::desk::Desk;

#[derive(Clone)]
pub(in crate::ai) struct Slot {
    scope: Arc<RwLock<Arc<Scope>>>,
    /// What the process that answers has been handed: it lasts as long as the process does.
    desk: Arc<Desk>,
}

impl Slot {
    pub(in crate::ai) fn new(scope: Arc<Scope>) -> Self {
        Self {
            scope: Arc::new(RwLock::new(scope)),
            desk: Arc::default(),
        }
    }

    pub(in crate::ai) fn desk(&self) -> Arc<Desk> {
        self.desk.clone()
    }

    /// A process starts: it has been handed nothing yet.
    pub(in crate::ai) fn forget(&self) {
        self.desk.clear();
    }

    pub(in crate::ai) fn get(&self) -> Arc<Scope> {
        self.scope
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    /// From now on the tools answer for `scope`: the reply that starts.
    pub(in crate::ai) fn set(&self, scope: Arc<Scope>) {
        self.desk.turn();
        *self
            .scope
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = scope;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scope_in_the_slot_is_the_one_set_last_for_every_clone() {
        let slot = Slot::new(Arc::new(Scope::for_test("branches/a.md", "a")));
        let other = slot.clone();
        other.set(Arc::new(Scope::for_test("branches/b.md", "b")));
        assert_eq!(slot.get().part(), Some("branches/b.md"));
    }
}

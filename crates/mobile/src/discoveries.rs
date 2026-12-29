//! «Descubrimientos» on the phone: the same engine functions as the desktop's commands, with its
//! payloads as JSON (`Discoveries`, `DiscoveryChange` and `DiscoveryReceipt` in
//! `ui/src/engine/bindings.ts`). A change is taken back with `undo_addition`.

use vivarium_engine::DiscoveryChange;

use crate::docs::parsed;

use super::{MobileError, Space, json};

#[uniffi::export]
impl Space {
    /// The moments of the work, worked out from its roots (`Discoveries`).
    pub fn discoveries(&self, work_id: String) -> Result<String, MobileError> {
        json(&self.engine.discoveries(&work_id)?)
    }

    /// One change to a root's «Quién lo sabe» (`DiscoveryReceipt`). `change_json` is a `DiscoveryChange`.
    pub fn change_discovery(
        &self,
        work_id: String,
        root_id: String,
        change_json: String,
    ) -> Result<String, MobileError> {
        let change: DiscoveryChange = parsed(&change_json)?;
        json(&self.engine.change_discovery(&work_id, &root_id, &change)?)
    }

    /// Keeps whether «Descubrimientos» was last looked at as «Recorrido» in a work, on this device.
    pub fn remember_route(&self, work_id: String, route: bool) -> Result<(), MobileError> {
        Ok(self.engine.remember_route(&work_id, route)?)
    }
}

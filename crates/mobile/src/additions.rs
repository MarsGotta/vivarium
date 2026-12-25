//! «Añadir a una raíz» and «Quién sabe qué» on the phone: each call is the engine function the desktop's Tauri command
//! calls, with its payload as JSON (the types in `ui/src/engine/bindings.ts`). Every write goes through the engine's store.

use vivarium_engine::{AdditionRequest, AdditionSource, KnowsState, NewRootRequest};

use crate::docs::parsed;

use super::{MobileError, Space, json};

#[uniffi::export]
impl Space {
    /// The roots something can be added to from a passage (`AdditionOptions`). `source_json` is an `AdditionSource`.
    pub fn addition_options(
        &self,
        work_id: String,
        source_json: String,
    ) -> Result<String, MobileError> {
        let source: AdditionSource = parsed(&source_json)?;
        json(&self.engine.addition_options(&work_id, &source)?)
    }

    /// The sections of a root and what each takes (`AdditionTarget`).
    pub fn addition_target(&self, work_id: String, root_id: String) -> Result<String, MobileError> {
        json(&self.engine.addition_target(&work_id, &root_id)?)
    }

    /// Keeps a passage in a root, with the text it came from as its source (`AdditionOutcome`). `request_json` is an
    /// `AdditionRequest`.
    pub fn add_to_root(
        &self,
        work_id: String,
        request_json: String,
    ) -> Result<String, MobileError> {
        let request: AdditionRequest = parsed(&request_json)?;
        json(&self.engine.add_to_root(&work_id, &request)?)
    }

    /// Makes a root out of a passage (`AdditionOutcome`). `request_json` is a `NewRootRequest`.
    pub fn create_addition_root(
        &self,
        work_id: String,
        request_json: String,
    ) -> Result<String, MobileError> {
        let request: NewRootRequest = parsed(&request_json)?;
        json(&self.engine.create_addition_root(&work_id, &request)?)
    }

    /// Takes back what was just added, while the file still holds it as it was left.
    pub fn undo_addition(&self, work_id: String, id: String) -> Result<(), MobileError> {
        Ok(self.engine.undo_addition(&work_id, &id)?)
    }

    /// «Quién sabe qué» (`WhoKnows`), up to the part `through`, with drafts or without.
    pub fn who_knows(
        &self,
        work_id: String,
        through: Option<String>,
        drafts: bool,
    ) -> Result<String, MobileError> {
        json(
            &self
                .engine
                .who_knows(&work_id, through.as_deref(), drafts)?,
        )
    }

    /// Says by hand what someone knows of a secret from a moment on (`AdditionOutcome` or null). `state_json` is a `KnowsState`.
    pub fn set_knows(
        &self,
        work_id: String,
        secret: String,
        who: String,
        moment: String,
        state_json: String,
    ) -> Result<String, MobileError> {
        let state: KnowsState = parsed(&state_json)?;
        json(
            &self
                .engine
                .set_knows(&work_id, (&secret, &who), &moment, state)?,
        )
    }
}

//! The memory panel's commands: what the fixed layer holds, the documents the author edits as plain
//! text and the memories she opens or deletes. Her own writes go through the store.

use super::{Engine, lock};
use crate::agent::{
    self, AgentContext, AgentDocument, AgentDocumentView, AgentLayer, Duty, DutyRoute, Effort,
    Layers, MemoryView,
};
use crate::ai::{chat, claude::Agent};
use crate::error::EngineError;
use crate::settings::Model;
use crate::store::{self, Directory};

impl Engine {
    /// Every piece the next turn would send, the memories the author keeps and what the last turn
    /// sent, for the memory panel.
    ///
    /// # Errors
    /// If this work is no longer open or its folders cannot be read.
    pub fn agent_context(&self, work_id: Option<&str>) -> Result<AgentContext, EngineError> {
        let layers = self.layers(work_id)?;
        let assembly = agent::assemble(&layers);
        let last = match layers.directory(AgentLayer::Work) {
            Some(work) => {
                let active = lock(&self.server).active_conversation().map(str::to_owned);
                chat::list(work, active.as_deref())?
                    .first()
                    .and_then(|conversation| conversation.turns.last())
                    .and_then(|turn| turn.sent.clone())
            }
            None => None,
        };
        Ok(AgentContext {
            pieces: assembly.pieces,
            notices: assembly.notices,
            memories: agent::entries(&layers),
            last,
        })
    }

    /// One of the documents the author edits, with the text that counts now.
    ///
    /// # Errors
    /// If this work is no longer open or the file cannot be read as plain text.
    pub fn agent_document(
        &self,
        work_id: Option<&str>,
        document: AgentDocument,
    ) -> Result<AgentDocumentView, EngineError> {
        let layers = self.layers(work_id)?;
        agent::read_document(&layers, document)
    }

    /// Keeps the author's text of a document. `base` is the hash her file had when she opened it.
    ///
    /// # Errors
    /// If her file changed since, or the text is not plain text, or it cannot be written.
    pub fn save_agent_document(
        &self,
        work_id: Option<&str>,
        document: AgentDocument,
        text: &str,
        base: Option<&str>,
    ) -> Result<AgentDocumentView, EngineError> {
        let layers = self.layers(work_id)?;
        {
            let mut state = lock(&self.state);
            let _files = store::review::lock_at(layers.lock_directory())?;
            agent::save_document(&mut state.store, &layers, document, text, base)?;
        }
        agent::read_document(&layers, document)
    }

    /// One memory in full.
    ///
    /// # Errors
    /// If this work is no longer open or there is no such memory.
    pub fn agent_memory(
        &self,
        work_id: Option<&str>,
        layer: AgentLayer,
        slug: &str,
    ) -> Result<MemoryView, EngineError> {
        let layers = self.layers(work_id)?;
        Ok(agent::read_memory(&layers, layer, slug)?)
    }

    /// Deletes a memory, which only the author does.
    ///
    /// # Errors
    /// If there is no such memory or it changed while it was being deleted.
    pub fn delete_agent_memory(
        &self,
        work_id: Option<&str>,
        layer: AgentLayer,
        slug: &str,
    ) -> Result<(), EngineError> {
        let layers = self.layers(work_id)?;
        let mut state = lock(&self.state);
        let _files = store::review::lock_at(layers.lock_directory())?;
        agent::delete_memory(&mut state.store, &layers, layer, slug)
    }

    /// The models each task asks for in the author space, with what holds where it sets nothing.
    ///
    /// # Errors
    /// If no author space is open.
    pub fn agent_models(&self) -> Result<Vec<DutyRoute>, EngineError> {
        let layers = Layers::space_only(lock(&self.state).root()?)?;
        Ok(agent::space_routes(&layers))
    }

    /// Keeps the model and the effort the author chose for a kind of task in the space's own settings,
    /// through the store. Choosing nothing for one takes it back to the default.
    ///
    /// # Errors
    /// If the settings file is not valid or is newer than this Vivarium, or a name is not a model's.
    pub fn choose_agent_model(
        &self,
        duty: Duty,
        model: Option<String>,
        effort: Option<Effort>,
    ) -> Result<Vec<DutyRoute>, EngineError> {
        let layers = Layers::space_only(lock(&self.state).root()?)?;
        {
            let mut state = lock(&self.state);
            let _files = store::review::lock_at(layers.lock_directory())?;
            agent::choose_model(&mut state.store, &layers, duty, (model.as_deref(), effort))?;
        }
        Ok(agent::space_routes(&layers))
    }

    /// The Claude Code or Codex that does a run in `work`, with the models its layers ask for.
    pub(crate) fn agent_for(&self, model: Model, work: &Directory) -> Agent {
        let routing = Layers::open(work).map(|layers| agent::routing(&layers));
        Agent::new(self.claude.clone(), model).routed(routing.unwrap_or_default())
    }

    /// The flags of a duty for a run with no work and no model of its own: Claude Code's, from the space.
    pub(crate) fn space_tuning(&self, duty: Duty) -> Vec<String> {
        let root = lock(&self.state).root().map(std::path::Path::to_path_buf);
        root.map_or_else(
            |_| Vec::new(),
            |root| self.agent_in_space(Model::Claude, &root).tuning(duty),
        )
    }

    /// The same, for a run that has no work, only the space.
    pub(crate) fn agent_in_space(&self, model: Model, space: &std::path::Path) -> Agent {
        let routing = Layers::space_only(space).map(|layers| agent::routing(&layers));
        Agent::new(self.claude.clone(), model).routed(routing.unwrap_or_default())
    }

    /// The layers of the work that is open, or of the author space alone when none is asked for.
    pub(super) fn layers(&self, work_id: Option<&str>) -> Result<Layers, EngineError> {
        match work_id {
            Some(id) => {
                let work: Directory = lock(&self.server).tools(id)?.directory().clone();
                Ok(Layers::open(&work)?)
            }
            None => Ok(Layers::space_only(lock(&self.state).root()?)?),
        }
    }
}

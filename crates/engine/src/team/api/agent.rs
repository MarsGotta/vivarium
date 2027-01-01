//! The memory panel's commands: what the fixed layer holds, the documents the author edits as plain
//! text and the memories she opens or deletes. Her own writes go through the store.

use crate::base::assistants::Model;
use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::engine::Engine;
use crate::library::api::settings;
use crate::store::{self, Directory};
use crate::team::assistants::{self, Assistant, Effort, Task, TaskRoute};
use crate::team::chat;
use crate::team::memory::{
    self, AgentContext, AgentDocument, AgentDocumentView, AgentLayer, Layers, MemoryView,
};

impl Engine {
    /// Every piece the next turn would send, the memories the author keeps and what the last turn
    /// sent, for the memory panel.
    ///
    /// # Errors
    /// If this work is no longer open or its folders cannot be read.
    pub fn agent_context(&self, work_id: Option<&str>) -> Result<AgentContext, EngineError> {
        let layers = self.layers(work_id)?;
        let assembly = memory::assemble(&layers);
        let last = match layers.directory(AgentLayer::Work) {
            Some(work) => {
                let active = lock(&self.server)
                    .runs
                    .active_conversation()
                    .map(str::to_owned);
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
            memories: memory::entries(&layers),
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
        memory::read_document(&layers, document)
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
            let mut state = self.state();
            let _files = store::review::lock_at(layers.lock_directory())?;
            memory::save_document(&mut state.store, &layers, document, text, base)?;
        }
        memory::read_document(&layers, document)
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
        Ok(memory::read_memory(&layers, layer, slug)?)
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
        let mut state = self.state();
        let _files = store::review::lock_at(layers.lock_directory())?;
        memory::delete_memory(&mut state.store, &layers, layer, slug)
    }

    /// The models each task asks for in the author space, with what holds where it sets nothing and who
    /// may run each while Codex is or is not connected. The choices the space kept before move first, once.
    ///
    /// # Errors
    /// If no author space is open.
    pub fn agent_models(&self, codex_connected: bool) -> Result<Vec<TaskRoute>, EngineError> {
        let root = self.adopted_root()?;
        let layers = Layers::space_only(&root)?;
        Ok(assistants::space_routes(&layers, codex_connected))
    }

    /// Keeps the model and the effort the author chose for a kind of task in the space's own settings,
    /// through the store. Choosing nothing for one takes it back to the default. Codex can be chosen
    /// only while it is connected.
    ///
    /// # Errors
    /// If the settings file is not valid or is newer than this Vivarium, a name is not a model's, or
    /// Codex is not connected.
    pub fn choose_agent_model(
        &self,
        task: Task,
        model: Option<String>,
        effort: Option<Effort>,
        codex_connected: bool,
    ) -> Result<Vec<TaskRoute>, EngineError> {
        let root = self.adopted_root()?;
        let layers = Layers::space_only(&root)?;
        // A Codex already kept stays while it is away: the author may still change the effort.
        let kept = assistants::space_models(&layers).named(task) == model;
        let codex = model.as_deref().map(assistants::model_provider) == Some(Model::Codex);
        if codex && !kept && !codex_connected {
            return Err(EngineError::Invalid("Codex is not connected".to_owned()));
        }
        let effort = effort.and_then(|effort| {
            let routes = assistants::space_routes(&layers, codex_connected);
            self.effort_admitted(
                effort,
                model.as_deref(),
                routes.iter().find(|row| row.task == task)?,
            )
        });
        {
            let mut state = self.state();
            let _files = store::review::lock_at(layers.lock_directory())?;
            assistants::choose_model(&mut state.store, &layers, task, (model.as_deref(), effort))?;
        }
        Ok(assistants::space_routes(&layers, codex_connected))
    }

    /// The level to keep for a task that is to run on `model`: the one asked if that model admits it, else the
    /// closest lower one. She sees it change beside the model she chose.
    fn effort_admitted(
        &self,
        effort: Effort,
        model: Option<&str>,
        route: &TaskRoute,
    ) -> Option<Effort> {
        let name = model.or(route.default.model.as_deref());
        let tool = name.map_or(route.by_default, assistants::model_provider);
        let own = assistants::word(tool);
        let known = self.programs.known_models();
        effort.fitted(tool, known.admitted(tool, name.filter(|name| *name != own)))
    }

    /// The open space's folder, once the model choices it kept before have moved to its agent settings.
    fn adopted_root(&self) -> Result<std::path::PathBuf, EngineError> {
        let mut state = self.state();
        let root = state.root()?.to_path_buf();
        settings::adopt_old_models(&root, &mut state.store);
        Ok(root)
    }

    /// Tells the engine where the app keeps its cache. The fixed layer of a run waits there, in a file only
    /// the author can read, and goes when the run ends; what a run cut short left behind goes now. Without
    /// a cache folder the layer waits in the run's own private folder, as it did.
    pub fn set_cache_dir(&self, folder: &std::path::Path) {
        assistants::clear_stale(folder, std::time::Duration::from_secs(60 * 60));
        assistants::clear_run_folders();
        self.programs.use_cache(folder.to_owned());
    }

    /// The Claude Code or Codex that does a run in `work`, with the models its layers ask for.
    pub(crate) fn assistant_for(&self, model: Model, work: &Directory) -> Assistant {
        let routing = Layers::open(work).map(|layers| assistants::routing(&layers));
        Assistant::new(self.programs.clone(), model).routed(routing.unwrap_or_default())
    }

    /// The same, for a run that has no work, only the space.
    pub(crate) fn assistant_in_space(&self, model: Model, space: &std::path::Path) -> Assistant {
        let routing = Layers::space_only(space).map(|layers| assistants::routing(&layers));
        Assistant::new(self.programs.clone(), model).routed(routing.unwrap_or_default())
    }

    /// The layers of the work that is open, or of the author space alone when none is asked for.
    pub(crate) fn layers(&self, work_id: Option<&str>) -> Result<Layers, EngineError> {
        match work_id {
            Some(id) => {
                let work: Directory = lock(&self.server).tools(id)?.directory().clone();
                Ok(Layers::open(&work)?)
            }
            None => Ok(Layers::space_only(self.state().root()?)?),
        }
    }
}

//! Settings: the model of each task, how the text looks and which folder is the author space.

use std::path::Path;

use crate::base::assistants::Model;
use crate::base::error::EngineError;
use crate::base::trouble_log::Heeded;
use crate::engine::{Engine, State};
use crate::library::event::LibraryEvent;
use crate::library::payload::SpaceStatus;
use crate::library::settings::{self, LayoutSettings, LibraryOrder, TextSettings};
use crate::library::space::{self, Appearance, Launch, Selection};
use crate::store::{self, Directory, Store, layout};
use crate::team::api::service::WorkServer;
use crate::team::assistants::{self, ModelSettings, Task};

/// Moves the model choices the space kept before the agent's settings did, once. When the agent's
/// settings do not validate they stay where they are, and the runs go on reading them there: Settings
/// says the file needs mending, and nothing is lost.
pub(crate) fn adopt_old_models(root: &Path, store: &mut Store) {
    assistants::adopt_old_models(root, store).noted("settings", "old-models-not-adopted");
}

impl Engine {
    /// The model of each task, in the work `work_id` when one is open, and the models that are
    /// connected now. The choices the space kept before the agent's settings did move there first,
    /// once.
    ///
    /// # Errors
    /// When the app was not launched on a space, or its settings cannot be read.
    pub fn models(
        &self,
        work_id: Option<&str>,
        claude_connected: bool,
        codex_connected: bool,
    ) -> Result<ModelSettings, EngineError> {
        let connected: Vec<Model> = [
            (claude_connected, Model::Claude),
            (codex_connected, Model::Codex),
        ]
        .into_iter()
        .filter_map(|(on, model)| on.then_some(model))
        .collect();
        let mut state = self.state();
        let root = state.root()?.to_path_buf();
        adopt_old_models(&root, &mut state.store);
        let work = match work_id {
            Some(id) => Some(Directory::open(&state.work(id)?)?),
            None => None,
        };
        let tasks = assistants::models_in(&root, work.as_ref(), &connected)?;
        Ok(ModelSettings { tasks, connected })
    }

    /// The model that does `task` in the open space.
    ///
    /// # Errors
    /// When the app was not launched on a space.
    pub(crate) fn model_for(&self, task: Task) -> Result<Model, EngineError> {
        let state = self.state();
        assistants::model_in(state.root()?, None, task, None)
    }

    /// The model that does `task` in `work`, whose own settings may move it between Claude and Codex.
    ///
    /// # Errors
    /// When the app was not launched on a space.
    pub(crate) fn model_for_work(
        &self,
        task: Task,
        work: &Directory,
    ) -> Result<Model, EngineError> {
        let state = self.state();
        assistants::model_in(state.root()?, Some(work), task, None)
    }

    /// Reads how the text looks, or changes it through the store. A change is announced to every
    /// window, which applies it at once.
    ///
    /// # Errors
    /// When the app was not launched on a space, or its settings cannot be read or written.
    pub fn text_settings(&self, next: Option<TextSettings>) -> Result<TextSettings, EngineError> {
        let mut state = self.state();
        let root = state.root()?.to_path_buf();
        let text = settings::text(&root, &mut state.store, next)?;
        if next.is_some() {
            self.tell(LibraryEvent::Text(text));
        }
        Ok(text)
    }

    /// The blocks the author inserted last, the newest first; `used` is the one they have just inserted.
    ///
    /// # Errors
    /// When the app was not launched on a space, `used` is no kind of block, or the space's settings cannot
    /// be read or written.
    pub fn recent_blocks(&self, used: Option<String>) -> Result<Vec<String>, EngineError> {
        let mut state = self.state();
        let root = state.root()?.to_path_buf();
        settings::recent_blocks(&root, &mut state.store, used)
    }

    /// Reads the widths of the workspace's side columns, or changes them through the store.
    ///
    /// # Errors
    /// When the app was not launched on a space, a width is outside what its column may take, or the
    /// space's settings cannot be read or written.
    pub fn layout_settings(
        &self,
        next: Option<LayoutSettings>,
    ) -> Result<LayoutSettings, EngineError> {
        let mut state = self.state();
        let root = state.root()?.to_path_buf();
        settings::layout(&root, &mut state.store, next)
    }

    /// Reads how the library is ordered, or changes it through the store.
    ///
    /// # Errors
    /// When the app was not launched on a space, or the space's settings cannot be read or written.
    pub fn library_order(&self, next: Option<LibraryOrder>) -> Result<LibraryOrder, EngineError> {
        let mut state = self.state();
        let root = state.root()?.to_path_buf();
        settings::library_order(&root, &mut state.store, next)
    }

    /// The views whose explanation the author has seen, after adding `seen` or taking back `again`.
    ///
    /// # Errors
    /// When the app was not launched on a space, or the space's settings cannot be read or written.
    pub fn how_tos(
        &self,
        seen: Option<&str>,
        again: Option<&str>,
    ) -> Result<Vec<String>, EngineError> {
        let mut state = self.state();
        let root = state.root()?.to_path_buf();
        settings::how_tos(&root, &mut state.store, seen, again)
    }

    /// The folder of the author space, with the home folder written as `~`.
    ///
    /// # Errors
    /// When the app was not launched on a space.
    pub fn space_folder(&self) -> Result<String, EngineError> {
        let state = self.state();
        let root = state.root()?;
        let home = std::env::var_os("HOME").map(std::path::PathBuf::from);
        Ok(
            match home.as_ref().and_then(|home| root.strip_prefix(home).ok()) {
                Some(rest) => Path::new("~").join(rest).display().to_string(),
                None => root.display().to_string(),
            },
        )
    }

    /// Whether the author space keeps versions: there is a repository inside it.
    ///
    /// # Errors
    /// When the app was not launched on a space.
    pub fn keeps_versions(&self) -> Result<bool, EngineError> {
        let state = self.state();
        Ok(store::keeps(state.root()?))
    }

    /// Opens another folder as the author space, remembering it in the app's settings the way the
    /// first launch does: nothing is moved, copied or created. A folder that holds no author space
    /// is not opened and the space the author is in stays as it is. Every window is told when the
    /// space changes.
    ///
    /// # Errors
    /// When the folder cannot be read or the choice cannot be remembered.
    pub fn change_space(&self, folder: &str) -> Result<SpaceStatus, EngineError> {
        let root = space::existing_directory(folder)?;
        let holds_space = matches!(space::launch(&root), Launch::Space(_))
            || !space::works(&root, &self.kit).is_empty();
        if !holds_space {
            return Ok(SpaceStatus::NotASpace {
                folder: layout::folder_name(&root),
            });
        }
        let app_settings = self.state().library.settings.clone();
        let selection = Selection {
            folder: root.clone(),
            name: layout::folder_name(&root),
            works: std::collections::BTreeMap::new(),
            ..Selection::default()
        };
        // Remembered before anything changes: if it cannot be, the space the author is in stays open
        // and what the app remembers still names it.
        space::remember(app_settings.as_deref(), &selection)?;
        self.launch(Launch::Space(root));
        {
            let mut state = self.state();
            state.library.settings = app_settings;
            state.library.selected = Some(selection);
        }
        // The new space has its own settings, and every window shows them.
        if let Ok(appearance) = self.appearance(None) {
            self.tell(LibraryEvent::Appearance(appearance));
        }
        if let Ok(text) = self.text_settings(None) {
            self.tell(LibraryEvent::Text(text));
        }
        self.tell(LibraryEvent::Space);
        Ok(self.space_status())
    }

    /// Reads the appearance the space is shown in, or changes it through the store. A change is
    /// announced to every window, which takes it at once.
    ///
    /// # Errors
    /// When the app was not launched on a space, or the space's settings cannot be read or written.
    pub fn appearance(&self, next: Option<Appearance>) -> Result<Appearance, EngineError> {
        let mut state = self.state();
        let root = state.root()?.to_path_buf();
        let appearance = space::appearance(&root, &mut state.store, next)?;
        if next.is_some() {
            self.tell(LibraryEvent::Appearance(appearance));
        }
        Ok(appearance)
    }
}

/// The model of an editorial run (`revised`, `copyedit`) in the work the server has open, or in the
/// space when none is.
pub(crate) fn run_model(
    state: &State,
    server: &WorkServer,
    task: Task,
    requested: Option<Model>,
) -> Result<Model, EngineError> {
    let own = server.vivarium.as_ref().map(|open| open.directory());
    assistants::model_in(state.root()?, own, task, requested)
}

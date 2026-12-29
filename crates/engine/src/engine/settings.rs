//! Settings: the model of each task, how the text looks and which folder is the author space.

use crate::trouble_log::Heeded;
use std::path::Path;

use super::{Engine, EngineEvent, library, lock};
use crate::dictation::{self, DictationEvent};
use crate::error::EngineError;
use crate::payload::SpaceStatus;
use crate::settings::{
    self, DictationSettings, LayoutSettings, LibraryOrder, Model, ModelSettings, Task, TextSettings,
};
use crate::space::{self, Launch};
use crate::store::{Directory, Store};

/// Moves the model choices the space kept before the agent's settings did, once. When the agent's
/// settings do not validate they stay where they are, and the runs go on reading them there: Settings
/// says the file needs mending, and nothing is lost.
pub(super) fn adopt_old_models(root: &Path, store: &mut Store) {
    settings::adopt_old_models(root, store).noted("settings", "old-models-not-adopted");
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
        let mut state = lock(&self.state);
        let root = state.root()?.to_path_buf();
        adopt_old_models(&root, &mut state.store);
        let work = match work_id {
            Some(id) => Some(Directory::open(&state.work(id)?)?),
            None => None,
        };
        let tasks = settings::models_in(&root, work.as_ref(), &connected)?;
        Ok(ModelSettings { tasks, connected })
    }

    /// The model that does `task` in the space at `root`: the `requested` one when the author asks
    /// for it, otherwise the one chosen in Settings, otherwise the default. Whether Codex is there is
    /// checked by the run itself, which goes on with Claude when it is not.
    pub(crate) fn model_in(
        &self,
        root: &Path,
        task: Task,
        requested: Option<Model>,
    ) -> Result<Model, EngineError> {
        self.model_in_work(root, None, task, requested)
    }

    /// The same for a run in `work`: what the work's own settings name for the task goes over what
    /// the space's do.
    pub(crate) fn model_in_work(
        &self,
        root: &Path,
        work: Option<&Directory>,
        task: Task,
        requested: Option<Model>,
    ) -> Result<Model, EngineError> {
        if let Some(model) = requested {
            return Ok(model);
        }
        let chosen = settings::models_in(root, work, &[Model::Claude, Model::Codex])?;
        Ok(chosen
            .iter()
            .find(|choice| choice.task == task)
            .map_or(Model::Claude, |choice| choice.model))
    }

    /// The model that does `task` in the open space.
    ///
    /// # Errors
    /// When the app was not launched on a space.
    pub(crate) fn model_for(&self, task: Task) -> Result<Model, EngineError> {
        let state = lock(&self.state);
        self.model_in(state.root()?, task, None)
    }

    /// The model of an editorial run (`revised`, `copyedit`) in the work the server has open, or in the
    /// space when none is.
    pub(super) fn run_model(
        &self,
        state: &super::State,
        server: &super::WorkServer,
        task: Task,
        requested: Option<Model>,
    ) -> Result<Model, EngineError> {
        let own = server.vivarium.as_ref().map(|open| open.directory());
        self.model_in_work(state.root()?, own, task, requested)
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
        let state = lock(&self.state);
        self.model_in_work(state.root()?, Some(work), task, None)
    }

    /// Reads how the text looks, or changes it through the store. A change is announced to every
    /// window, which applies it at once.
    ///
    /// # Errors
    /// When the app was not launched on a space, or its settings cannot be read or written.
    pub fn text_settings(&self, next: Option<TextSettings>) -> Result<TextSettings, EngineError> {
        let mut state = lock(&self.state);
        let root = state.root()?.to_path_buf();
        let text = settings::text(&root, &mut state.store, next)?;
        if next.is_some() {
            let _ = self.events.send(EngineEvent::TextChanged(text));
        }
        Ok(text)
    }

    /// The blocks the author inserted last, the newest first; `used` is the one they have just inserted.
    ///
    /// # Errors
    /// When the app was not launched on a space, `used` is no kind of block, or the space's settings cannot
    /// be read or written.
    pub fn recent_blocks(&self, used: Option<String>) -> Result<Vec<String>, EngineError> {
        let mut state = lock(&self.state);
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
        let mut state = lock(&self.state);
        let root = state.root()?.to_path_buf();
        settings::layout(&root, &mut state.store, next)
    }

    /// Reads how the library is ordered, or changes it through the store.
    ///
    /// # Errors
    /// When the app was not launched on a space, or the space's settings cannot be read or written.
    pub fn library_order(&self, next: Option<LibraryOrder>) -> Result<LibraryOrder, EngineError> {
        let mut state = lock(&self.state);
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
        let mut state = lock(&self.state);
        let root = state.root()?.to_path_buf();
        settings::how_tos(&root, &mut state.store, seen, again)
    }

    /// What the author chose for dictation, or what it is changed to.
    ///
    /// # Errors
    /// When the app was not launched on a space, the language is not one the model understands, the
    /// shortcut has no modifier, or the space's settings cannot be read or written.
    pub fn dictation_settings(
        &self,
        next: Option<DictationSettings>,
    ) -> Result<DictationSettings, EngineError> {
        let mut state = lock(&self.state);
        let root = state.root()?.to_path_buf();
        let chosen = settings::dictation(&root, &mut state.store, next.clone())?;
        if next.is_some() {
            let _ = self
                .events
                .send(EngineEvent::DictationSettingsChanged(chosen.clone()));
        }
        Ok(chosen)
    }

    /// What a dictation reports, as the author's language writes it: the recognized text is
    /// normalised, and a text that is clearly in another language is preceded by a note saying so.
    pub(crate) fn dictation_events(&self, event: DictationEvent) -> Vec<DictationEvent> {
        let DictationEvent::Text { text } = event else {
            return vec![event];
        };
        let language = self
            .dictation_settings(None)
            .map(|chosen| chosen.language)
            .unwrap_or_else(|_| dictation::DEFAULT_LANGUAGE.to_owned());
        let text = dictation::normalise(&text, &language);
        let mut events = Vec::new();
        if let Some(other) = dictation::other_language(&text, &language) {
            events.push(DictationEvent::OtherLanguage {
                language: other.to_owned(),
            });
        }
        events.push(DictationEvent::Text { text });
        events
    }

    /// The folder of the author space, with the home folder written as `~`.
    ///
    /// # Errors
    /// When the app was not launched on a space.
    pub fn space_folder(&self) -> Result<String, EngineError> {
        let state = lock(&self.state);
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
        let state = lock(&self.state);
        Ok(crate::store::keeps(state.root()?))
    }

    /// Opens another folder as the author space, remembering it in the app's settings the way the
    /// first launch does: nothing is moved, copied or created. A folder that holds no author space
    /// is not opened and the space the author is in stays as it is. Every window is told when the
    /// space changes.
    ///
    /// # Errors
    /// When the folder cannot be read or the choice cannot be remembered.
    pub fn change_space(&self, folder: &str) -> Result<SpaceStatus, EngineError> {
        let root = library::existing_directory(folder)?;
        let holds_space = matches!(space::launch(&root), Launch::Space(_))
            || !space::works(&root, &self.kit).is_empty();
        if !holds_space {
            return Ok(SpaceStatus::NotASpace {
                folder: space::folder_name(&root),
            });
        }
        let app_settings = lock(&self.state).library.settings.clone();
        let selection = library::Selection {
            folder: root.clone(),
            name: space::folder_name(&root),
            works: std::collections::BTreeMap::new(),
            ..library::Selection::default()
        };
        // Remembered before anything changes: if it cannot be, the space the author is in stays open
        // and what the app remembers still names it.
        library::remember(app_settings.as_deref(), &selection)?;
        self.open_space(&root);
        {
            let mut state = lock(&self.state);
            state.launch = Launch::Space(root.clone());
            state.library.settings = app_settings;
            state.library.selected = Some(selection);
        }
        // The new space has its own settings, and every window shows them.
        if let Ok(appearance) = self.appearance(None) {
            let _ = self.events.send(EngineEvent::AppearanceChanged(appearance));
        }
        if let Ok(text) = self.text_settings(None) {
            let _ = self.events.send(EngineEvent::TextChanged(text));
        }
        let _ = self.events.send(EngineEvent::SpaceChanged);
        Ok(self.space_status())
    }
}

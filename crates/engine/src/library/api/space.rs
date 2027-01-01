use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::base::error::EngineError;
use crate::base::trouble_log::{Heeded, Level, Line, note};
use crate::bring_in::migration;
use crate::engine::{Engine, State};
use crate::library::api::open_space::note_launch;
use crate::library::api::trees::TrashedTree;
use crate::library::payload::{SpaceStatus, WorkSummary};
use crate::library::space::{
    self, FolderPreview, Launch, Selection, SpaceChoice, existing_directory, folder_entry,
    remember, validate_folder_name,
};
use crate::store::{creation, layout};
use crate::tree::draft::TreeDraft;

#[derive(Default)]
pub(crate) struct Library {
    pub(crate) settings: Option<PathBuf>,
    pub(crate) unsaved_drafts: Vec<TreeDraft>,
    pub(crate) selected: Option<Selection>,
    /// The tree she sent to the Trash last.
    pub(crate) trashed: Option<TrashedTree>,
    /// The trees that are in the library, with their titles. A tree that appears in the space later is offered, not added.
    known: BTreeMap<String, String>,
    /// Whether the space was listed once: the trees it had then are in the library.
    listed: bool,
}

/// What the app keeps of a space outside its folder, by the folder's place: its library and the trees left for later.
#[derive(Default)]
pub(crate) struct KeptOutside {
    library: Selection,
    drafts: Vec<TreeDraft>,
}

impl Engine {
    /// Loads the last selected space from app settings, unless the launch explicitly names one.
    pub fn restore_space(&self, settings: PathBuf, override_folder: Option<&Path>) {
        if let Some(folder) = override_folder {
            self.open_space(folder);
        }
        let mut state = self.state();
        state.library.settings = Some(settings.clone());
        if override_folder.is_none()
            && let Ok(bytes) = fs::read(&settings)
            && let Ok(selection) = serde_json::from_slice::<Selection>(&bytes)
        {
            if selection.folder.is_dir() {
                state.enter(Launch::Space(selection.folder.clone()));
                note_launch(&state.launch);
                state.library.known.clone_from(&selection.works);
                state.library.listed = selection.listed || !selection.works.is_empty();
                state.library.selected = Some(selection);
            } else {
                // It was moved or deleted, or it is on a disk that is not plugged in. The author can choose another, and until then this
                // one is still looked for at every start.
                note(Level::Warn, Line::new("space", "refused").code("missing"));
            }
        }
    }

    /// Lists an existing directory without writing to it.
    ///
    /// # Errors
    /// If the chosen directory cannot be read.
    pub fn preview_space(&self, folder: &str) -> Result<FolderPreview, EngineError> {
        let root = existing_directory(folder)?;
        let mut entries = fs::read_dir(&root)?
            .filter_map(Result::ok)
            .filter_map(|entry| folder_entry(&entry))
            .collect::<Vec<_>>();
        entries.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(FolderPreview {
            path: root.to_string_lossy().into_owned(),
            folder: layout::folder_name(&root),
            keeps_versions: creation::keeps_versions(&root),
            entries,
        })
    }

    /// Opens an existing folder or creates a new one, with the author's explicit version choice.
    ///
    /// # Errors
    /// If the folder cannot be opened, created or remembered, or versions cannot start.
    pub fn choose_space(&self, choice: SpaceChoice) -> Result<SpaceStatus, EngineError> {
        let mut state = self.state();
        if matches!(state.launch, Launch::Space(_)) {
            return Err(EngineError::Invalid("a space is already open".into()));
        }
        let parent = existing_directory(&choice.folder)?;
        let (root, name) = if let Some(name) = choice.name {
            let name = name.trim();
            validate_folder_name(name)?;
            (
                creation::new_space(&parent, name, choice.versions)?,
                name.to_owned(),
            )
        } else {
            if choice.versions {
                creation::initialize_versions(&parent)?;
            }
            let name = layout::folder_name(&parent);
            (parent, name)
        };
        let selection = Selection {
            folder: root.clone(),
            name,
            works: BTreeMap::new(),
            listed: false,
            versions_declined: !choice.versions,
        };
        state.library.save(&selection)?;
        state.library.selected = Some(selection);
        state.enter(Launch::Space(root.clone()));
        Ok(self.library_status(&mut state, &root))
    }

    pub(crate) fn library_status(&self, state: &mut State, root: &Path) -> SpaceStatus {
        self.status_of(state, root, space::works(root, &self.kit))
    }

    /// The same of `works`, which were already listed.
    pub(crate) fn status_of(
        &self,
        state: &mut State,
        root: &Path,
        mut works: Vec<WorkSummary>,
    ) -> SpaceStatus {
        // On the phone every tree came from the Mac, or was made there.
        let all = self.phone || !state.library.listed;
        works.retain(|work| {
            state.library.known.contains_key(&work.id)
                || state.store.made_work(root, &work.id)
                || all && !migration::is_still_to_bring_in(&root.join(&work.id))
        });
        state.library.listed = true;
        for work in &works {
            state
                .library
                .known
                .insert(work.id.clone(), work.title.clone());
        }
        state.library.remember_works();
        for (id, title) in &state.library.known {
            if !works.iter().any(|work| work.id == *id) {
                works.push(WorkSummary::missing(id, title));
            }
        }
        SpaceStatus::Space {
            folder: space::display_name(root).unwrap_or_else(|| {
                state.library.selected.as_ref().map_or_else(
                    || layout::folder_name(root),
                    |selection| selection.name.clone(),
                )
            }),
            path: root.to_string_lossy().into_owned(),
            works,
            versions: space::versions_state(
                root,
                state
                    .library
                    .selected
                    .as_ref()
                    .is_some_and(|selection| selection.versions_declined),
            ),
        }
    }

    /// Makes the plain folder the app was launched on an author space, once the author allowed it:
    /// `vivarium.yml` at its root and a repository whose first version holds that file.
    ///
    /// # Errors
    /// If the app was not launched on a plain folder, the folder is inside another repository or holds
    /// one of its own, or nothing can be written there. Nothing is left half made but the repository.
    pub fn create_space_here(&self) -> Result<SpaceStatus, EngineError> {
        let mut state = self.state();
        let Launch::NotASpace { path, .. } = state.launch.clone() else {
            return Err(EngineError::Invalid(
                "there is no plain folder to start".into(),
            ));
        };
        let root = existing_directory(&path.to_string_lossy())?;
        creation::begin_space(&root)?;
        let selection = Selection {
            folder: root.clone(),
            name: layout::folder_name(&root),
            works: BTreeMap::new(),
            listed: false,
            versions_declined: false,
        };
        state.library.save(&selection)?;
        state.library.selected = Some(selection);
        state.enter(Launch::Space(root.clone()));
        Ok(self.library_status(&mut state, &root))
    }

    /// What the app keeps of the space at `root`, to take along when its folder goes elsewhere.
    pub(crate) fn kept_outside(&self, root: &Path) -> Result<KeptOutside, EngineError> {
        let state = self.state();
        let selected = state.library.selected.as_ref();
        Ok(KeptOutside {
            library: Selection {
                works: state.library.known.clone(),
                listed: state.library.listed,
                versions_declined: selected.is_some_and(|one| one.versions_declined),
                ..Selection::default()
            },
            drafts: state.library.drafts(root)?,
        })
    }

    /// Opens a space brought or moved to `root`, as the one the app opens on from now, with what was kept of it outside.
    pub(crate) fn adopt_space(&self, root: &Path, kept: KeptOutside) -> Result<(), EngineError> {
        let settings = self.state().library.settings.clone();
        let root = existing_directory(&root.to_string_lossy())?;
        self.open_space(&root);
        let mut state = self.state();
        state.library.settings = settings;
        state.library.known.clone_from(&kept.library.works);
        state.library.listed = kept.library.listed;
        let selection = Selection {
            folder: root.clone(),
            name: layout::folder_name(&root),
            ..kept.library
        };
        // The space is there and open: that the app cannot write it down is no failure of what took it there.
        state
            .library
            .save(&selection)
            .noted("space", "not-remembered");
        state.library.selected = Some(selection);
        if !kept.drafts.is_empty() {
            state
                .library
                .save_drafts(&root, &kept.drafts)
                .noted("space", "drafts-not-kept");
        }
        Ok(())
    }

    /// Puts a tree that came back in the library.
    pub(crate) fn adopt_tree(&self, folder: &str) {
        self.state().library.adopt(folder);
    }

    /// The same for one that has come whole to the space at `root`, while that is the one she is in.
    pub(crate) fn adopt_tree_of(&self, root: &Path, folder: &str) {
        let _stays_open = self.keep_space_open();
        if self.is_in(root) {
            self.adopt_tree(folder);
        }
    }

    /// Whether the space that is open is the one at `folder`, however its path is written.
    pub(crate) fn is_in(&self, folder: &Path) -> bool {
        let open = self
            .root()
            .ok()
            .and_then(|root| fs::canonicalize(root).ok());
        open.is_some() && open == fs::canonicalize(folder).ok()
    }

    /// Starts keeping versions of the space, once the author allowed it.
    ///
    /// # Errors
    /// If the space is inside another repository or holds one of its own that cannot be set aside,
    /// or the repository cannot be made.
    pub fn start_versions(&self) -> Result<SpaceStatus, EngineError> {
        let mut state = self.state();
        let root = state.root()?.to_path_buf();
        creation::initialize_versions(&root)?;
        Ok(self.library_status(&mut state, &root))
    }

    /// Records the author's «Ahora no»: the space keeps no versions, and nothing asks again.
    ///
    /// # Errors
    /// If the space's settings cannot be saved.
    pub fn decline_versions(&self) -> Result<SpaceStatus, EngineError> {
        let mut state = self.state();
        let root = state.root()?.to_path_buf();
        space::decline_versions(&root, &mut state.store)?;
        Ok(self.library_status(&mut state, &root))
    }

    /// Reassociates a missing library entry with the author's selected work inside this space.
    ///
    /// # Errors
    /// If either the old entry is still present or the selected folder is not a work here.
    pub fn locate_missing_work(&self, id: &str, folder: &str) -> Result<(), EngineError> {
        let mut state = self.state();
        let root = state.root()?;
        let target = existing_directory(folder)?;
        let old_present = state.work(id).is_ok_and(|path| space::is_tree(&path));
        if old_present
            || !state.library.known.contains_key(id)
            || target.parent() != Some(root)
            || !space::is_tree(&target)
        {
            return Err(EngineError::Invalid(
                "the folder does not replace a missing work inside this space".into(),
            ));
        }
        state.library.known.remove(id);
        let found = layout::folder_name(&target);
        state.library.adopt(&found);
        state.library.remember_works();
        Ok(())
    }

    /// Removes a missing tree from the library's remembered entries.
    pub fn forget_missing_work(&self, id: &str) {
        let mut state = self.state();
        if !state.work(id).is_ok_and(|path| space::is_tree(&path)) {
            state.library.known.remove(id);
            state.library.remember_works();
        }
    }
}

impl Library {
    /// The folders of the trees that are in the library.
    pub(crate) fn known_ids(&self) -> std::collections::BTreeSet<String> {
        self.known.keys().cloned().collect()
    }

    /// Puts a tree of the space in the library; its title is read when it is listed.
    pub(crate) fn adopt(&mut self, id: &str) {
        self.known
            .entry(id.to_owned())
            .or_insert_with(|| id.to_owned());
    }

    /// Takes a tree out of the library.
    pub(crate) fn forget(&mut self, id: &str) {
        self.known.remove(id);
    }

    /// Follows a tree whose folder got another name in a sync.
    pub(crate) fn follow(&mut self, was: &str, now: &str) {
        if let Some(title) = self.known.remove(was) {
            self.known.insert(now.to_owned(), title);
        }
    }

    pub(crate) fn save(&self, selection: &Selection) -> io::Result<()> {
        remember(self.settings.as_deref(), selection)
    }

    fn remember_works(&mut self) {
        if let Some(mut selection) = self.selected.clone()
            && (selection.works != self.known || !selection.listed)
        {
            selection.works.clone_from(&self.known);
            selection.listed = true;
            if self.save(&selection).is_ok() {
                self.selected = Some(selection);
            }
        }
    }
}

use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{Engine, State, lock, note_launch};
use crate::trouble_log::{Heeded, Level, Line, note};
use crate::{
    EngineError, SpaceStatus, WorkSummary, migration,
    space::{self, Launch},
    store::{self, creation},
};

#[derive(Default)]
pub(super) struct Library {
    pub(super) settings: Option<PathBuf>,
    pub(super) unsaved_drafts: Vec<super::new_tree::TreeDraft>,
    pub(super) selected: Option<Selection>,
    /// The tree she sent to the Trash last.
    pub(super) trashed: Option<super::trees::TrashedTree>,
    /// The trees that are in the library, with their titles. A tree that appears in the space later is offered, not added.
    known: BTreeMap<String, String>,
    /// Whether the space was listed once: the trees it had then are in the library.
    listed: bool,
}

#[derive(Clone, Default, Deserialize, Serialize)]
pub(super) struct Selection {
    pub(super) folder: PathBuf,
    pub(super) name: String,
    #[serde(default)]
    pub(super) works: BTreeMap<String, String>,
    /// Whether the trees above are the library as the author keeps it, even when there is none.
    #[serde(default)]
    pub(super) listed: bool,
    /// The author chose not to keep versions when the folder was chosen: nothing asks again.
    #[serde(default)]
    pub(super) versions_declined: bool,
}

#[derive(Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SpaceChoice {
    pub folder: String,
    pub name: Option<String>,
    pub versions: bool,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct FolderPreview {
    pub path: String,
    pub folder: String,
    pub keeps_versions: bool,
    pub entries: Vec<FolderEntry>,
}

#[derive(Serialize, TS)]
pub struct FolderEntry {
    pub name: String,
    pub kind: FolderEntryKind,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum FolderEntryKind {
    Work,
    Manuscript,
    Folder,
    Guide,
    File,
}

impl Engine {
    /// Loads the last selected space from app settings, unless the launch explicitly names one.
    pub fn restore_space(&self, settings: PathBuf, override_folder: Option<&Path>) {
        if let Some(folder) = override_folder {
            self.open_space(folder);
        }
        let mut state = lock(&self.state);
        state.library.settings = Some(settings.clone());
        if override_folder.is_none()
            && let Ok(bytes) = fs::read(&settings)
            && let Ok(selection) = serde_json::from_slice::<Selection>(&bytes)
        {
            if selection.folder.is_dir() {
                state.launch = Launch::Space(selection.folder.clone());
                note_launch(&state.launch);
                state.library.known.clone_from(&selection.works);
                state.library.listed = selection.listed || !selection.works.is_empty();
                state.library.selected = Some(selection);
            } else {
                // The saved folder was deleted or moved: forget it so the author chooses again.
                note(Level::Warn, Line::new("space", "refused").code("missing"));
                fs::remove_file(&settings).noted("space", "forget-folder");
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
            .filter_map(|entry| folder_entry(&entry, &self.kit))
            .collect::<Vec<_>>();
        entries.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(FolderPreview {
            path: root.to_string_lossy().into_owned(),
            folder: space::folder_name(&root),
            keeps_versions: creation::keeps_versions(&root),
            entries,
        })
    }

    /// Opens an existing folder or creates a new one, with the author's explicit version choice.
    ///
    /// # Errors
    /// If the folder cannot be opened, created or remembered, or versions cannot start.
    pub fn choose_space(&self, choice: SpaceChoice) -> Result<SpaceStatus, EngineError> {
        let mut state = lock(&self.state);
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
            let name = space::folder_name(&parent);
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
        state.launch = Launch::Space(root.clone());
        Ok(self.library_status(&mut state, &root))
    }

    pub(super) fn library_status(&self, state: &mut State, root: &Path) -> SpaceStatus {
        let mut works = space::works(root, &self.kit);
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
                    || space::folder_name(root),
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
        let mut state = lock(&self.state);
        let Launch::NotASpace { path, .. } = state.launch.clone() else {
            return Err(EngineError::Invalid(
                "there is no plain folder to start".into(),
            ));
        };
        let root = existing_directory(&path.to_string_lossy())?;
        creation::begin_space(&root)?;
        let selection = Selection {
            folder: root.clone(),
            name: space::folder_name(&root),
            works: BTreeMap::new(),
            listed: false,
            versions_declined: false,
        };
        state.library.save(&selection)?;
        state.library.selected = Some(selection);
        state.launch = Launch::Space(root.clone());
        Ok(self.library_status(&mut state, &root))
    }

    /// Opens a space brought or moved to `root`, as the one the app opens on from now.
    pub(super) fn adopt_space(&self, root: &Path) -> Result<(), EngineError> {
        let settings = lock(&self.state).library.settings.clone();
        let root = existing_directory(&root.to_string_lossy())?;
        self.open_space(&root);
        let mut state = lock(&self.state);
        state.library.settings = settings;
        let selection = Selection {
            folder: root.clone(),
            name: space::folder_name(&root),
            works: BTreeMap::new(),
            listed: false,
            versions_declined: false,
        };
        state.library.save(&selection)?;
        state.library.selected = Some(selection);
        Ok(())
    }

    /// Puts a tree that came back in the library.
    pub(super) fn adopt_tree(&self, folder: &str) {
        lock(&self.state).library.adopt(folder);
    }

    /// Starts keeping versions of the space, once the author allowed it.
    ///
    /// # Errors
    /// If the space is inside another repository or holds one of its own that cannot be set aside,
    /// or the repository cannot be made.
    pub fn start_versions(&self) -> Result<SpaceStatus, EngineError> {
        let mut state = lock(&self.state);
        let root = state.root()?.to_path_buf();
        creation::initialize_versions(&root)?;
        Ok(self.library_status(&mut state, &root))
    }

    /// Records the author's «Ahora no»: the space keeps no versions, and nothing asks again.
    ///
    /// # Errors
    /// If the space's settings cannot be saved.
    pub fn decline_versions(&self) -> Result<SpaceStatus, EngineError> {
        let mut state = lock(&self.state);
        let root = state.root()?.to_path_buf();
        space::decline_versions(&root, &mut state.store)?;
        Ok(self.library_status(&mut state, &root))
    }

    /// Reassociates a missing library entry with the author's selected work inside this space.
    ///
    /// # Errors
    /// If either the old entry is still present or the selected folder is not a work here.
    pub fn locate_missing_work(&self, id: &str, folder: &str) -> Result<(), EngineError> {
        let mut state = lock(&self.state);
        let root = state.root()?;
        let target = existing_directory(folder)?;
        let old_present = state
            .work(id)
            .ok()
            .and_then(|path| space::summary(&path, &self.kit))
            .is_some();
        if old_present
            || !state.library.known.contains_key(id)
            || target.parent() != Some(root)
            || space::summary(&target, &self.kit).is_none()
        {
            return Err(EngineError::Invalid(
                "the folder does not replace a missing work inside this space".into(),
            ));
        }
        state.library.known.remove(id);
        let found = space::folder_name(&target);
        state.library.adopt(&found);
        state.library.remember_works();
        Ok(())
    }

    /// Removes a missing tree from the library's remembered entries.
    pub fn forget_missing_work(&self, id: &str) {
        let mut state = lock(&self.state);
        if state
            .work(id)
            .ok()
            .and_then(|path| space::summary(&path, &self.kit))
            .is_none()
        {
            state.library.known.remove(id);
            state.library.remember_works();
        }
    }
}

impl Library {
    /// The folders of the trees that are in the library.
    pub(super) fn known_ids(&self) -> std::collections::BTreeSet<String> {
        self.known.keys().cloned().collect()
    }

    /// Puts a tree of the space in the library; its title is read when it is listed.
    pub(super) fn adopt(&mut self, id: &str) {
        self.known
            .entry(id.to_owned())
            .or_insert_with(|| id.to_owned());
    }

    /// Takes a tree out of the library.
    pub(super) fn forget(&mut self, id: &str) {
        self.known.remove(id);
    }

    /// Follows a tree whose folder got another name in a sync.
    pub(super) fn follow(&mut self, was: &str, now: &str) {
        if let Some(title) = self.known.remove(was) {
            self.known.insert(now.to_owned(), title);
        }
    }

    pub(super) fn save(&self, selection: &Selection) -> io::Result<()> {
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

/// Writes the space the author chose into the app's settings, when the app has them.
pub(super) fn remember(settings: Option<&Path>, selection: &Selection) -> io::Result<()> {
    if let Some(path) = settings {
        store::creation::save_app_setting(path, &serde_json::to_vec(selection)?)?;
    }
    Ok(())
}

pub(super) fn existing_directory(path: &str) -> io::Result<PathBuf> {
    let path = Path::new(path);
    if !path.is_absolute() {
        return Err(io::Error::other("expected an absolute directory"));
    }
    let root = fs::canonicalize(path)?;
    if !root.is_dir() {
        return Err(io::Error::other("expected a directory"));
    }
    Ok(root)
}

fn validate_folder_name(name: &str) -> Result<(), EngineError> {
    if name.is_empty()
        || name.starts_with('.')
        || name.contains(['/', '\\'])
        || name.len() > 200
        || name.chars().any(char::is_control)
    {
        return Err(EngineError::Invalid("invalid folder name".into()));
    }
    Ok(())
}

fn folder_entry(entry: &fs::DirEntry, kit: &vivarium_core::Kit) -> Option<FolderEntry> {
    let mut name = entry.file_name().into_string().ok()?;
    if name.starts_with('.') {
        return None;
    }
    let file = entry.file_type().ok()?;
    let kind = if file.is_dir() {
        name.push('/');
        let folder = entry.path();
        if space::summary(&folder, kit).is_some() {
            FolderEntryKind::Work
        } else if folder.join("bible").is_dir() && folder.join("manuscript").is_dir() {
            FolderEntryKind::Manuscript
        } else {
            FolderEntryKind::Folder
        }
    } else if file.is_file() {
        if name == "AGENTS.md" {
            FolderEntryKind::Guide
        } else {
            FolderEntryKind::File
        }
    } else {
        return None;
    };
    Some(FolderEntry { name, kind })
}

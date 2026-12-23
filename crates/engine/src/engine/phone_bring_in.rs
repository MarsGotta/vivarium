//! Bringing a folder in from the phone: the Mac's half (`serve_phone_bring_in`, which answers each step with the very engine
//! functions the desktop's bring-in commands call) and the phone's half (the copy of the folder the author picked in Files, and
//! the steps it asks the Mac).
//!
//! The phone copies the picked folder into its own author space, one file at a time through the store, as a folder to bring in
//! where the desktop expects one: a folder of the space. It is put together in the phone's own hidden folder first and moved into
//! place whole, so a copy cut off halfway never travels. Nothing in the picked folder is changed, moved or deleted; no link is
//! followed (each component is opened without following one); the name in the space is the picked folder's own name, never a
//! title; and a folder that is more than the phone and the Mac send each other is refused before anything of it is copied. The
//! bringing in itself runs on the Mac, whose engine does each step and whose result reaches the phone by a sync: the phone never
//! converts a file.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;

use serde::{Deserialize, Serialize};

use super::phone_ai::{guard, remember, seen};
use super::{Engine, SyncError, lock};
use vivarium_core::normalize_name;

use crate::error::EngineError;
use crate::hub::{Identity, MacTarget};
use crate::mac_ai::AiContext;
use crate::mac_bring_in::{Asking, BringInCall, BringInReply};
use crate::migration;
use crate::payload::ReviewStage;
use crate::store::{self, Directory, WriteError};
use crate::sync::{MAX_FILE, MAX_FILES, MAX_INBOX, travels};

/// Where the phone puts a copy together before it moves it into the space: hidden, and never sent to the Mac.
const STAGING: &str = ".vivarium/phone/bring-in";
/// The phone's note of where each copied folder came from, as the screen names it («iCloud Drive › tidewater»).
const BROUGHT: &str = ".vivarium/phone/brought.json";
/// How many names a copy tries when the picked folder's own is taken: `tidewater`, `tidewater-2`…
const NAMES: u32 = 20;
/// The most characters of the note of where a folder came from.
const SHOWN: usize = 200;

// ---------------------------------------------------------------------------------------------------------------------
// The Mac
// ---------------------------------------------------------------------------------------------------------------------

/// A proposal a phone asked for: the phone's id and how it stands.
#[derive(Debug, Clone, Default)]
pub(super) struct Asked {
    id: String,
    asking: Asking,
}

/// The proposals phones asked for, by the space and the folder. A run outlives the request that started it: the phone reads how
/// it stands with the folder's view.
pub(super) type Proposals = Mutex<BTreeMap<(PathBuf, String), Asked>>;

fn value<T: Serialize>(payload: &T) -> Result<serde_json::Value, EngineError> {
    serde_json::to_value(payload).map_err(|error| EngineError::Io(error.to_string()))
}

/// The word the phone is told for a refusal, and what the engine said.
fn refusal(error: &EngineError) -> BringInReply {
    let reason = match error {
        EngineError::NotASpace => "noSpace",
        EngineError::NotFound(_) => "notFound",
        EngineError::Invalid(why) if why.contains("already active") || why.contains("running") => {
            "busy"
        }
        EngineError::Invalid(_) => "invalid",
        _ => "bad",
    };
    BringInReply::Refused {
        reason: reason.to_owned(),
        detail: error.to_string(),
    }
}

/// How a run ended, in the desktop's word for it.
fn stage_word(stage: ReviewStage) -> String {
    serde_json::to_value(stage)
        .ok()
        .and_then(|word| word.as_str().map(str::to_owned))
        .unwrap_or_else(|| "error".to_owned())
}

/// The day a branch was published, as the desktop's command reads it: an empty day says it is a draft.
fn said(day: Option<String>) -> Option<Option<String>> {
    day.map(|day| (!day.trim().is_empty()).then_some(day))
}

impl Engine {
    /// Answers one step of a phone's bringing in of a folder of the Mac's space.
    #[must_use]
    pub fn serve_phone_bring_in(&self, context: &AiContext<'_>, call: BringInCall) -> BringInReply {
        let _here = match self.about_this_space(context.space) {
            Ok(held) => held,
            Err(reason) => return BringInReply::refused(reason),
        };
        let answered = match call {
            BringInCall::Offers => {
                value(&self.migration_offers()).map(|offers| BringInReply::Offers { offers })
            }
            BringInCall::View { folder } => self.phone_bring_in_view(&folder),
            BringInCall::Propose { id, folder } => self.phone_propose(context, &id, &folder),
            BringInCall::ConflictTexts { folder, path } => {
                self.phone_conflict_texts(&folder, &path)
            }
            BringInCall::Apply { folder } => self.phone_apply(&folder),
            BringInCall::Undo { folder } => self
                .undo_migration(&folder)
                .map(|kept| BringInReply::Undone { kept }),
            decision => self
                .decided_for_phone(decision)
                .and_then(|folder| self.phone_bring_in_view(&folder)),
        };
        answered.unwrap_or_else(|error| refusal(&error))
    }

    /// The folder as the bring-in screens draw it, and how the request for its proposal stands.
    fn phone_bring_in_view(&self, folder: &str) -> Result<BringInReply, EngineError> {
        let migration = value(&self.migration(folder)?)?;
        let key = (self.root()?, folder.to_owned());
        let asking = guard(&self.phone_ai.proposals)
            .get(&key)
            .map(|known| known.asking.clone())
            .unwrap_or_default();
        Ok(BringInReply::View { migration, asking })
    }

    fn phone_conflict_texts(&self, folder: &str, path: &str) -> Result<BringInReply, EngineError> {
        let texts = value(&self.migration_conflict_texts(folder, path)?)?;
        Ok(BringInReply::Texts { texts })
    }

    fn phone_apply(&self, folder: &str) -> Result<BringInReply, EngineError> {
        let problem = self.apply_migration(folder)?.map(|problem| value(&problem));
        Ok(BringInReply::Applied {
            problem: problem.transpose()?,
        })
    }

    /// Carries out a decision of the proposal, as the desktop's command does, and says which folder it was about.
    fn decided_for_phone(&self, call: BringInCall) -> Result<String, EngineError> {
        match call {
            BringInCall::Group {
                folder,
                kind,
                decision,
            } => self
                .decide_migration_group(&folder, kind, decision)
                .map(|()| folder),
            BringInCall::File {
                folder,
                path,
                decision,
            } => self
                .decide_migration_file(&folder, &path, decision)
                .map(|()| folder),
            BringInCall::Conflict {
                folder,
                path,
                choice,
            } => self
                .decide_migration_conflict(&folder, &path, choice)
                .map(|()| folder),
            BringInCall::Correct {
                folder,
                id,
                name,
                label,
            } => self
                .correct_migration_item(&folder, &id, &name, label)
                .map(|()| folder),
            BringInCall::Kind { folder, id, kind } => {
                self.set_migration_kind(&folder, &id, kind).map(|()| folder)
            }
            BringInCall::Published { folder, id, day } => self
                .set_migration_published(&folder, &id, said(day))
                .map(|()| folder),
            BringInCall::Title { folder, title } => {
                self.set_migration_title(&folder, &title).map(|()| folder)
            }
            _ => Err(EngineError::Invalid("not a decision".to_owned())),
        }
    }

    /// Starts the run that proposes, in the background: it may take minutes, and the phone reads how it stands with the view.
    /// A request the Mac already has, or one for a folder whose proposal is being asked, starts nothing new.
    fn phone_propose(
        &self,
        context: &AiContext<'_>,
        id: &str,
        folder: &str,
    ) -> Result<BringInReply, EngineError> {
        let root = self.root()?;
        migration::folder_dir(&root, folder)?;
        let key = (root, folder.to_owned());
        let mut known = guard(&self.phone_ai.proposals);
        let earlier = known.get(&key);
        // The Mac may have quit since it took the request, so it also looks at what it wrote down.
        if earlier.is_some_and(|earlier| earlier.id == id || earlier.asking.running)
            || seen(context.folder, id).is_some()
        {
            return Ok(BringInReply::Started { repeated: true });
        }
        if self.claude.stopping() || lock(&self.server).agent_active() {
            return Err(EngineError::Invalid(
                "an editorial run is already active".to_owned(),
            ));
        }
        let running = Asking {
            running: true,
            ended: None,
        };
        known.insert(key.clone(), asked_as(id, running));
        drop(known);
        let engine = self.clone();
        let asked = id.to_owned();
        thread::Builder::new()
            .name("vivarium-phone-proposal".to_owned())
            .spawn(move || engine.propose_and_note(&key, &asked))?;
        remember(context.folder, id, "proposal");
        Ok(BringInReply::Started { repeated: false })
    }

    fn propose_and_note(&self, key: &(PathBuf, String), id: &str) {
        let ended = match self.run_migration_proposal(&key.1) {
            Ok(stage) => stage_word(stage),
            Err(error) => refusal(&error).reason().to_owned(),
        };
        let finished = Asking {
            running: false,
            ended: Some(ended),
        };
        guard(&self.phone_ai.proposals).insert(key.clone(), asked_as(id, finished));
    }
}

fn asked_as(id: &str, asking: Asking) -> Asked {
    Asked {
        id: id.to_owned(),
        asking,
    }
}

impl BringInReply {
    /// The word of a refusal; empty for any other answer.
    fn reason(&self) -> &str {
        match self {
            Self::Refused { reason, .. } => reason,
            _ => "",
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// The phone
// ---------------------------------------------------------------------------------------------------------------------

/// Why a file of the picked folder was not copied.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LeftWhy {
    /// It is bigger than a file that travels to the Mac.
    TooBig,
    /// It is in iCloud and not on this device yet.
    NotDownloaded,
    /// Another one beside it has the same name but for case or accents, and they cannot be together on the Mac.
    SameName,
    /// It could not be read, or its path is not one that travels.
    Unreadable,
}

/// A file of the picked folder that stayed where it is and was not copied.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LeftFile {
    /// The file, relative to the picked folder.
    pub path: String,
    /// Why.
    pub why: LeftWhy,
}

/// What a copy of a picked folder came to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CopiedFolder {
    /// The folder's name in the author space, which the bringing in knows it by.
    pub folder: String,
    /// How many files were copied.
    pub copied: u32,
    /// The files that were not, and why.
    pub left: Vec<LeftFile>,
}

/// The files of the picked folder that will be copied, and those that will not.
#[derive(Debug, Default)]
struct Listing {
    /// The folder's name in the space, which every path that travels starts with.
    folder: String,
    files: Vec<String>,
    bytes: u64,
    left: Vec<LeftFile>,
}

impl Listing {
    fn leave(&mut self, path: &Path, why: LeftWhy) {
        self.left.push(LeftFile {
            path: path.to_string_lossy().into_owned(),
            why,
        });
    }

    /// Takes one regular file of the picked folder, or says why not.
    fn take(&mut self, picked: &Directory, path: &Path) {
        let travelling = Path::new(&self.folder).join(path);
        let size = picked
            .open_regular(path)
            .and_then(|file| file.metadata())
            .map(|meta| meta.len());
        match size {
            Err(_) => self.leave(path, LeftWhy::Unreadable),
            Ok(_) if !travelling.to_str().is_some_and(travels) => {
                self.leave(path, LeftWhy::Unreadable);
            }
            Ok(size) if size > MAX_FILE => self.leave(path, LeftWhy::TooBig),
            Ok(size) => {
                self.bytes += size;
                self.files.push(path.to_string_lossy().into_owned());
            }
        }
    }
}

/// The spaces a folder is being copied into now: a space takes one copy at a time.
static COPYING: Mutex<BTreeSet<PathBuf>> = Mutex::new(BTreeSet::new());

fn copying() -> MutexGuard<'static, BTreeSet<PathBuf>> {
    COPYING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A copy under way into one space; the space takes another when it ends.
struct OneCopy(PathBuf);

impl Drop for OneCopy {
    fn drop(&mut self) {
        copying().remove(&self.0);
    }
}

/// The space's one copy, or a refusal while another runs.
fn one_copy(root: &Path) -> Result<OneCopy, EngineError> {
    if copying().insert(root.to_path_buf()) {
        Ok(OneCopy(root.to_path_buf()))
    } else {
        Err(EngineError::Invalid(
            "a folder is already being copied in".to_owned(),
        ))
    }
}

/// The name the copy takes in the space: the picked folder's own, or the next free one.
fn destination(root: &Path, source: &Path) -> Result<String, EngineError> {
    free_name(root, &picked_name(source)?).ok_or(EngineError::FolderTaken)
}

/// The name iCloud gives a file that is not on the device yet (`.parte-1.md.icloud`), as the file's own name.
fn not_downloaded(name: &str) -> Option<&str> {
    name.strip_prefix('.')?.strip_suffix(".icloud")
}

/// Lists the regular files and real folders below `folder` of the picked folder; links and hidden files are passed by.
fn walk(picked: &Directory, folder: &Path, listing: &mut Listing) -> std::io::Result<()> {
    let mut entries = picked.entries(folder)?;
    entries.sort();
    let mut names = BTreeSet::new();
    for (name, is_dir) in entries {
        let Some(name) = name.to_str() else { continue };
        if !names.insert(normalize_name(name)) {
            listing.leave(&folder.join(name), LeftWhy::SameName);
        } else if let Some(waiting) = not_downloaded(name) {
            listing.leave(&folder.join(waiting), LeftWhy::NotDownloaded);
        } else if name.starts_with('.') {
            continue;
        } else if is_dir {
            walk(picked, &folder.join(name), listing)?;
        } else {
            listing.take(picked, &folder.join(name));
        }
    }
    Ok(())
}

/// How many files the author space holds that travel.
fn held(space: &Directory, folder: &Path) -> std::io::Result<usize> {
    let mut count = 0;
    for (name, is_dir) in space.entries(folder)? {
        if name.to_str().is_none_or(|name| name.starts_with('.')) {
            continue;
        }
        count += if is_dir {
            held(space, &folder.join(name))?
        } else {
            1
        };
    }
    Ok(count)
}

/// Refuses a folder that is more than the phone and the Mac send each other, before anything of it is copied: half a folder would
/// be brought in as if it were whole.
fn travels_whole(root: &Path, listing: &Listing) -> Result<(), EngineError> {
    let files = listing.files.len() + held(&Directory::open(root)?, Path::new(""))?;
    if listing.bytes > MAX_INBOX || files > MAX_FILES {
        return Err(EngineError::FolderTooBig {
            bytes: listing.bytes,
            files,
            most_bytes: MAX_INBOX,
            most_files: MAX_FILES,
        });
    }
    Ok(())
}

/// The picked folder's own name, when it is one a folder of the space may have.
fn picked_name(source: &Path) -> Result<String, EngineError> {
    source
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| !name.starts_with('.') && travels(name))
        .map(str::to_owned)
        .ok_or_else(|| EngineError::Invalid("the picked folder has no name to keep".to_owned()))
}

/// The first name the space has nothing under: the folder's own, then with `-2`, `-3`…
fn free_name(space: &Path, wanted: &str) -> Option<String> {
    let space = Directory::open(space).ok()?;
    let free = |name: &Path| space.has_name(name).is_ok_and(|taken| !taken);
    (1..=NAMES)
        .map(|n| {
            if n == 1 {
                wanted.to_owned()
            } else {
                format!("{wanted}-{n}")
            }
        })
        .find(|name| travels(name) && free(Path::new(name)) && free(&Path::new(STAGING).join(name)))
}

/// Removes, through the store, what an earlier copy left in the phone's hidden folder.
fn clear(store: &mut store::Store, folder: &Path) -> Result<(), EngineError> {
    let Ok(listed) = Directory::open(folder) else {
        return Ok(());
    };
    for (name, is_dir) in listed.entries(Path::new(""))? {
        let path = folder.join(&name);
        if is_dir {
            clear(store, &path)?;
            continue;
        }
        let held = listed.read(Path::new(&name))?;
        match store.remove(&path, &store::hash(&held)) {
            Ok(()) | Err(WriteError::Changed) => {}
            Err(WriteError::Io(error)) => return Err(error.into()),
        }
    }
    store::remove_empty_dir(folder)?;
    Ok(())
}

/// What there is to copy of the picked folder; a folder that cannot travel whole is refused.
fn listed(root: &Path, picked: &Directory, folder: &str) -> Result<Listing, EngineError> {
    let mut listing = Listing {
        folder: folder.to_owned(),
        ..Listing::default()
    };
    walk(picked, Path::new(""), &mut listing)?;
    travels_whole(root, &listing)?;
    Ok(listing)
}

impl Engine {
    /// Copies the folder the author picked in Files into this phone's author space, as a folder to bring in, and says under which
    /// name and what stayed behind. `shown_as` is how the screen names where it came from. Each file is read without following a
    /// link and written through the store; the picked folder is only read. Only a phone copies a folder in.
    ///
    /// # Errors
    /// When this is not a phone, the folder cannot be read, it is more than travels to the Mac, it is not a folder the desktop
    /// brings in, or its copy cannot be made.
    pub fn copy_in_folder(
        &self,
        source: &Path,
        shown_as: &str,
        progress: &dyn Fn(u32, u32),
    ) -> Result<CopiedFolder, EngineError> {
        if !self.phone {
            return Err(EngineError::Invalid(
                "only a phone copies a folder in".to_owned(),
            ));
        }
        let root = self.root()?;
        let _one = one_copy(&root)?;
        let picked = Directory::open(source)?;
        let folder = destination(&root, source)?;
        let mut listing = listed(&root, &picked, &folder)?;
        let staged = self.stage(&root, &picked, &mut listing, progress)?;
        self.move_into_place(&root, &staged, &folder)?;
        self.note_where_from(&root, &folder, shown_as)?;
        Ok(CopiedFolder {
            folder,
            copied: u32::try_from(listing.files.len()).unwrap_or(u32::MAX),
            left: listing.left,
        })
    }

    /// Puts the copy together in the phone's hidden folder, one file at a time, and says where it is.
    fn stage(
        &self,
        root: &Path,
        picked: &Directory,
        listing: &mut Listing,
        progress: &dyn Fn(u32, u32),
    ) -> Result<PathBuf, EngineError> {
        let staged = root.join(STAGING).join(&listing.folder);
        clear(&mut lock(&self.state).store, &staged)?;
        store::create_dir(&staged)?;
        self.copy_each(picked, &Directory::open(&staged)?, listing, progress)?;
        // Only a folder the desktop would bring in goes into the space; anything else stays out, and its copy goes.
        if !migration::is_candidate(&staged) {
            clear(&mut lock(&self.state).store, &staged)?;
            return Err(EngineError::Invalid("not a folder to bring in".to_owned()));
        }
        Ok(staged)
    }

    /// Copies each listed file, one at a time; a file that changed into one too big or unreadable since it was listed stays.
    fn copy_each(
        &self,
        picked: &Directory,
        staging: &Directory,
        listing: &mut Listing,
        progress: &dyn Fn(u32, u32),
    ) -> Result<(), EngineError> {
        let total = u32::try_from(listing.files.len()).unwrap_or(u32::MAX);
        let mut copied = Vec::with_capacity(listing.files.len());
        for (done, path) in std::mem::take(&mut listing.files).into_iter().enumerate() {
            progress(u32::try_from(done).unwrap_or(u32::MAX), total);
            match picked.read(Path::new(&path)) {
                Ok(bytes) if bytes.len() as u64 <= MAX_FILE => {
                    self.stage_one(staging, &path, &bytes)?;
                    copied.push(path);
                }
                Ok(_) => listing.leave(Path::new(&path), LeftWhy::TooBig),
                Err(_) => listing.leave(Path::new(&path), LeftWhy::Unreadable),
            }
        }
        progress(total, total);
        listing.files = copied;
        Ok(())
    }

    fn stage_one(&self, staging: &Directory, path: &str, bytes: &[u8]) -> Result<(), EngineError> {
        let relative = Path::new(path);
        staging.parent_of(relative, true)?;
        lock(&self.state)
            .store
            .write_proposal(staging, relative, bytes, None)?;
        Ok(())
    }

    /// Moves the whole copy into the space in one step, never over anything that is there.
    fn move_into_place(&self, root: &Path, staged: &Path, folder: &str) -> Result<(), EngineError> {
        lock(&self.state)
            .store
            .archive(staged, &root.join(folder))?;
        store::remove_empty_dir(&root.join(STAGING))?;
        Ok(())
    }

    /// Where each folder the phone copied in came from, by its name in the space, as the screen names it.
    ///
    /// # Errors
    /// When the app was not launched on a space.
    pub fn brought_from(&self) -> Result<BTreeMap<String, String>, EngineError> {
        let space = Directory::open(&self.root()?)?;
        Ok(space
            .read(Path::new(BROUGHT))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default())
    }

    fn note_where_from(
        &self,
        root: &Path,
        folder: &str,
        shown_as: &str,
    ) -> Result<(), EngineError> {
        let space = Directory::open(root)?;
        let path = Path::new(BROUGHT);
        let held = space.read(path).ok();
        let mut known = self.brought_from()?;
        known.insert(folder.to_owned(), shown_as.chars().take(SHOWN).collect());
        let bytes =
            serde_json::to_vec_pretty(&known).map_err(|e| EngineError::Io(e.to_string()))?;
        space.parent_of(path, true)?;
        let base = held.map(|bytes| store::hash(&bytes));
        lock(&self.state)
            .store
            .write_proposal(&space, path, &bytes, base.as_deref())?;
        Ok(())
    }

    /// Asks the Mac one step of bringing a folder in, after a sync when `sync_first` is asked, so that the Mac has the folder and
    /// her latest decisions' ground; the result of applying comes back by the next sync.
    ///
    /// # Errors
    /// When the Mac cannot be reached or refuses the sync.
    pub async fn ask_mac_bring_in(
        &self,
        identity: &Identity,
        target: &MacTarget,
        device: &str,
        call: BringInCall,
        sync_first: bool,
    ) -> Result<BringInReply, SyncError> {
        // A phone that does not know which space it holds learns it by a sync.
        if sync_first || self.linked_space().is_none() {
            self.sync_with_mac(identity, target, device, &|_| {})
                .await?;
        }
        let mut session = self.session(identity, target).await?;
        Ok(session.bring_in(call).await?)
    }
}

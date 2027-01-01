//! The phone and tablet bridge: a small API over the engine, exported with UniFFI. It reads, and it saves a part exactly as the
//! desktop does: the engine composes the Markdown and writes it through its store.
//!
//! It names no path and builds none: the engine resolves every id against the author space and reads the
//! file through the work's own directory.

use std::path::Path;
use std::sync::mpsc;

use vivarium_engine::{
    BlockEdit, BranchStatus, CanonSearchQuery, CommentEditState, Engine, EngineError, EngineEvent,
    NamedOutcome, SaveReceipt, SpaceStatus,
};

mod additions;
mod ai;
mod board;
mod bring_in;
mod clock;
mod cloud;
mod cover;
mod link;
mod material;
mod record;
mod sync;

pub use ai::MacLink;
pub use bring_in::bring_in_progress;
pub use clock::{pin_clock, zone_at};
pub use cloud::PhoneKeys;
pub use link::{
    DeviceIdentity, LinkError, LinkedMac, MacStatus, check_pairing_code, confirmation_digits,
    hello_mac, new_device_identity, pair_with_mac,
};
pub use record::{note_trouble, open_record, record_copy, record_in_front};
pub use sync::sync_progress;

uniffi::setup_scaffolding!();

mod discoveries;
mod docs;
mod library;
mod new_tree;
mod notebook;
mod notes;
mod pages;
mod review;
mod search;
mod settings;
mod spelling;
mod tree;

pub use docs::ViewChange;
pub use review::Reviewed;

/// What went wrong, in words the app can switch on.
#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum MobileError {
    /// The folder is not an author space.
    #[error("the folder is not an author space")]
    NotASpace,
    /// A work or document is not there.
    #[error("not found: {id}")]
    NotFound { id: String },
    /// The engine could not read.
    #[error("the engine could not read: {detail}")]
    Failed { detail: String },
    /// A picked folder is more than travels to the Mac, and nothing of it was copied: what it weighs and how many files the space
    /// would hold with it, with the most there may be of each.
    #[error("the folder is too big to travel")]
    FolderTooBig {
        bytes: u64,
        files: u64,
        most_bytes: u64,
        most_files: u64,
    },
}

impl From<EngineError> for MobileError {
    fn from(error: EngineError) -> Self {
        match error {
            EngineError::NotASpace => Self::NotASpace,
            EngineError::NotFound(id) => Self::NotFound { id },
            EngineError::FolderTooBig {
                bytes,
                files,
                most_bytes,
                most_files,
            } => Self::FolderTooBig {
                bytes,
                files: files as u64,
                most_bytes,
                most_files: most_files as u64,
            },
            other => Self::Failed {
                detail: other.to_string(),
            },
        }
    }
}

/// One work of the author space.
#[derive(Debug, Clone, uniffi::Record)]
pub struct WorkItem {
    /// The work's folder name, the id the engine resolves.
    pub id: String,
    /// The title in its `index.md`.
    pub title: String,
}

/// One document of a work, in tree order.
#[derive(Debug, Clone, uniffi::Record)]
pub struct DocumentItem {
    /// The document's id in the tree.
    pub id: String,
    /// What the tree calls it.
    pub label: String,
    /// How deep it sits, 0 for the outermost.
    pub depth: u32,
}

/// A payload the desktop also sends, as the JSON its generated TypeScript type describes.
fn json<T: serde::Serialize>(payload: &T) -> Result<String, MobileError> {
    serde_json::to_string(payload).map_err(|error| MobileError::Failed {
        detail: error.to_string(),
    })
}

/// A Markdown file's bytes as the text the engine reads. The bridge hands Markdown over as bytes, never as a string: UniFFI's
/// string conversion drops a leading byte order mark (measured on the simulator), and a file that has one must come back with it.
fn text_of(bytes: Vec<u8>) -> Result<String, MobileError> {
    String::from_utf8(bytes).map_err(|_| MobileError::Failed {
        detail: "the file is not UTF-8 text".to_owned(),
    })
}

/// The blocks of a part's Markdown as the editor is shown them (`Block[]` in `ui/src/engine/bindings.ts`), as JSON. Pure: the
/// text is the caller's bytes and nothing is read or written.
///
/// # Errors
/// When the bytes are not UTF-8 text, or the blocks cannot be written as JSON.
#[uniffi::export]
pub fn markdown_blocks(markdown: Vec<u8>, verse: bool) -> Result<String, MobileError> {
    json(&vivarium_engine::markdown_blocks(text_of(markdown)?, verse))
}

/// The Markdown, as bytes, after the editor's edits (`BlockEdit[]` as JSON, as the desktop sends them to its save), composed as the
/// engine composes a save: the blocks the author left alone keep their bytes. Pure: nothing is read or written.
///
/// # Errors
/// When the bytes are not UTF-8 text, the edits are not valid JSON of that type, or they name a block the text does not have.
#[uniffi::export]
pub fn compose_markdown(
    markdown: Vec<u8>,
    verse: bool,
    edits_json: String,
) -> Result<Vec<u8>, MobileError> {
    let edits: Vec<BlockEdit> =
        serde_json::from_str(&edits_json).map_err(|error| MobileError::Failed {
            detail: error.to_string(),
        })?;
    Ok(vivarium_engine::compose_markdown(text_of(markdown)?, verse, edits)?.into_bytes())
}

/// A part of a work, opened to be written in: what the screen shows around the text and the blocks to edit.
#[derive(Debug, Clone, uniffi::Record)]
pub struct PartView {
    /// The part's id in the tree.
    pub id: String,
    /// Its label, such as «Parte (III)».
    pub label: String,
    /// How a sentence names it: its type's noun, its number and its title.
    pub reference: String,
    /// The gender of its type's noun, `masculine` or `feminine`.
    pub gender: String,
    /// The branch it sits in, as a line names it («8 · Nora»), for the way back.
    pub parent: Option<String>,
    /// `draft`, `approved`, `scheduled` or `published`, or `none` when its file records none.
    pub status: String,
    /// Whether its text is locked until the author unlocks it.
    pub locked: bool,
    /// An approved part that was changed since: it is a draft again until she says.
    pub reopened: bool,
    /// Who tells it, by name, when the work's data names someone: its own choice or the one of the branch it sits in.
    pub narrator: Option<String>,
    /// The day it came out, as `YYYY-MM-DD`, when its file holds one.
    pub published_on: Option<String>,
    /// The blocks the editor is shown (`Block[]`), as JSON.
    pub blocks_json: String,
    /// Whether the blocks were read as verse: a line break is a line of the poem.
    pub verse: bool,
    /// The words of its prose.
    pub words: u32,
    /// Reading time in minutes.
    pub reading_minutes: u32,
    /// A token for the bytes read: the next save is made over it.
    pub revision: String,
    /// When the file last changed, in seconds since 1970.
    pub modified_at: u32,
    /// What the Preparar line is made of (`Preparation`), as JSON, when the engine has it for this part.
    pub preparation_json: Option<String>,
    /// The work's roots (`RootCatalogue`), as JSON, which say who of the part's roots is a person.
    pub catalogue_json: Option<String>,
}

/// What the file of a part holds now.
#[derive(Debug, Clone, uniffi::Record)]
pub struct PartStamp {
    /// A token for the bytes it holds.
    pub revision: String,
    /// When it last changed, in seconds since 1970.
    pub modified_at: u32,
}

/// What a save came to.
#[derive(Debug, Clone, uniffi::Enum)]
pub enum SaveOutcome {
    /// The bytes were written; the next save is made over this revision.
    Saved {
        revision: String,
        reading_minutes: u32,
    },
    /// The file changed on disk since it was read: nothing was written.
    Conflict,
    /// The part is approved or published and was not unlocked: nothing was written.
    Locked,
    /// The folder did not take the file: nothing was written.
    Failed { detail: String },
}

impl From<SaveReceipt> for SaveOutcome {
    fn from(receipt: SaveReceipt) -> Self {
        Self::Saved {
            revision: receipt.revision,
            reading_minutes: receipt.reading_minutes,
        }
    }
}

/// One version of a part, as the phone keeps it: a snapshot under `.vivarium/phone/`.
#[derive(Debug, Clone, uniffi::Record)]
pub struct VersionItem {
    pub id: String,
    /// When it was made, in seconds since 1970.
    pub at: u32,
    pub name: String,
    pub automatic: bool,
}

fn status_word(status: Option<BranchStatus>) -> &'static str {
    match status {
        Some(BranchStatus::Draft) => "draft",
        Some(BranchStatus::Approved) => "approved",
        Some(BranchStatus::Scheduled) => "scheduled",
        Some(BranchStatus::Published) => "published",
        None => "none",
    }
}

impl Space {
    /// Who tells a branch, by name; none when the work names nobody, or when that cannot be read.
    fn narrator(&self, work_id: &str, part_id: &str) -> Option<String> {
        let said = self.engine.branch_point_of_view(work_id, part_id).ok()?;
        said.tells.map(|root| root.name)
    }
}

/// An author space opened on this device. The engine keeps its versions as files and starts no process.
#[derive(uniffi::Object)]
pub struct Space {
    engine: Engine,
    /// The folder the space was opened at: where the one of the copy is brought to.
    folder: String,
    /// What the engine tells on its own: the phone asks for what matters of it, and lets the rest go.
    inbox: std::sync::Mutex<mpsc::Receiver<EngineEvent>>,
    /// The work the engine watches the roots of for mentions: it is opened for that once, not at every typing pause.
    mentioning: std::sync::Mutex<Option<String>>,
}

#[uniffi::export]
impl Space {
    /// Opens the author space at `folder`.
    ///
    /// # Errors
    /// When the engine cannot start or the folder is not an author space.
    #[uniffi::constructor]
    pub fn open(folder: String) -> Result<Self, MobileError> {
        let (events, inbox) = mpsc::channel();
        let engine = Engine::start_on_phone(events, clock::iso_now)?;
        engine.open_space(Path::new(&folder));
        match engine.space_status() {
            SpaceStatus::Space { .. } => Ok(Self {
                engine,
                folder,
                inbox: std::sync::Mutex::new(inbox),
                mentioning: std::sync::Mutex::new(None),
            }),
            _ => Err(MobileError::NotASpace),
        }
    }

    /// The works of the space, as the engine lists them.
    pub fn works(&self) -> Result<Vec<WorkItem>, MobileError> {
        match self.engine.space_status() {
            SpaceStatus::Space { works, .. } => Ok(works
                .into_iter()
                .filter(|work| !work.missing)
                .map(|work| WorkItem {
                    id: work.id,
                    title: work.title,
                })
                .collect()),
            _ => Err(MobileError::NotASpace),
        }
    }

    /// The space as the desktop's `space_status` returns it, as JSON (`SpaceStatus` in `ui/src/engine/bindings.ts`).
    pub fn space_status(&self) -> Result<String, MobileError> {
        json(&self.engine.space_status())
    }

    /// A work's tree as the desktop's `open_work` returns it, read only, as JSON (`WorkView`).
    pub fn work_tree(&self, work_id: String) -> Result<String, MobileError> {
        json(&self.engine.work_tree(&work_id)?)
    }

    /// Where a work stands and the branch to follow, as the desktop's `resume` returns it, as JSON (`Resume`).
    pub fn resume(&self, work_id: String) -> Result<String, MobileError> {
        json(&self.engine.resume(&work_id)?)
    }

    /// The work's roots as the desktop's `list_roots` returns them, as JSON (`RootCatalogue`).
    pub fn roots(&self, work_id: String) -> Result<String, MobileError> {
        json(&self.engine.list_roots(&work_id)?)
    }

    /// One root as the desktop's `open_root` returns it, read only, as JSON (`RootView`).
    pub fn root(&self, work_id: String, root_id: String) -> Result<String, MobileError> {
        json(&self.engine.open_root(&work_id, &root_id)?)
    }

    /// The relationships of a root as the desktop's `root_relations` returns them, as JSON (`RootRelation[]`).
    pub fn root_relations(&self, work_id: String, root_id: String) -> Result<String, MobileError> {
        json(&self.engine.root_relations(&work_id, &root_id)?)
    }

    /// Where the two people of a relationship are together, as the desktop's `relation_scenes` returns it, as JSON (`RelationScenes`).
    pub fn relation_scenes(&self, work_id: String, root_id: String) -> Result<String, MobileError> {
        json(&self.engine.relation_scenes(&work_id, &root_id)?)
    }

    /// Where a root is named, as the desktop's `root_mentions` returns it, as JSON (`RootMentions`).
    pub fn root_mentions(&self, work_id: String, root_id: String) -> Result<String, MobileError> {
        json(&self.engine.root_mentions(&work_id, &root_id, None)?)
    }

    /// Where each root is first named, as the desktop's `first_mentions` returns it (`FirstMention[]`).
    pub fn first_mentions(&self, work_id: String) -> Result<String, MobileError> {
        json(&self.engine.first_mentions(&work_id)?)
    }

    /// What a root knows, or who knows it, as the desktop's `root_knowledge` returns it, as JSON (`RootKnowledge[]`).
    pub fn root_knowledge(&self, work_id: String, root_id: String) -> Result<String, MobileError> {
        json(&self.engine.root_knowledge(&work_id, &root_id)?)
    }

    /// The map of a work as the desktop's `work_map` returns it, as JSON (`MapView`). `group` is the chapter «Un capítulo» draws.
    pub fn work_map(
        &self,
        work_id: String,
        group: Option<String>,
        current: Option<String>,
    ) -> Result<String, MobileError> {
        json(
            &self
                .engine
                .work_map(&work_id, group.as_deref(), current.as_deref())?,
        )
    }

    /// What one line of the map is made of, as the desktop's `map_edge` returns it, as JSON (`MapEdgeDetail`).
    pub fn map_edge(
        &self,
        work_id: String,
        first: String,
        second: String,
    ) -> Result<String, MobileError> {
        json(&self.engine.map_edge(&work_id, &first, &second)?)
    }

    /// The chronology of a work as the desktop's `work_timeline` returns it, as JSON (`Timeline`).
    pub fn work_timeline(
        &self,
        work_id: String,
        group: Option<String>,
        current: Option<String>,
    ) -> Result<String, MobileError> {
        json(
            &self
                .engine
                .work_timeline(&work_id, group.as_deref(), current.as_deref())?,
        )
    }

    /// The views of «Vistas» that have something to show, as the desktop's `work_views` returns them, as JSON (`WorkViews`).
    pub fn work_views(&self, work_id: String) -> Result<String, MobileError> {
        json(&self.engine.work_views(&work_id)?)
    }

    /// Keeps whether «Vistas» stands open, and that the view that appeared was told, on this device.
    pub fn remember_views(
        &self,
        work_id: String,
        open: Option<bool>,
        told: bool,
    ) -> Result<(), MobileError> {
        Ok(self.engine.remember_views(&work_id, open, told)?)
    }

    /// The canon documents of a work as the desktop's `canon_documents` returns them, as JSON (`CanonDocument[]`). The canon stays in
    /// the work's own folder on this device; nothing here publishes or copies it.
    pub fn canon_documents(&self, work_id: String) -> Result<String, MobileError> {
        json(&self.engine.canon_documents(&work_id)?)
    }

    /// One canon document, its scenes and its lines, as the desktop's `canon_document` returns it, as JSON (`CanonDocumentView`).
    pub fn canon_document(
        &self,
        work_id: String,
        document_id: String,
    ) -> Result<String, MobileError> {
        json(&self.engine.canon_document(&work_id, &document_id)?)
    }

    /// A search of the canon by who speaks, to whom and the words, as the desktop's `canon_search` answers it, as JSON (`CanonSearch`).
    /// `query_json` is a `CanonSearchQuery`.
    pub fn canon_search(&self, work_id: String, query_json: String) -> Result<String, MobileError> {
        let query: CanonSearchQuery =
            serde_json::from_str(&query_json).map_err(|error| MobileError::Failed {
                detail: error.to_string(),
            })?;
        json(&self.engine.canon_search(&work_id, &query)?)
    }

    /// The documents of a work in tree order.
    pub fn documents(&self, work_id: String) -> Result<Vec<DocumentItem>, MobileError> {
        Ok(self
            .engine
            .list_documents(&work_id)?
            .into_iter()
            .map(|document| DocumentItem {
                id: document.id,
                label: document.label,
                depth: document.depth,
            })
            .collect())
    }

    /// One document's file, byte for byte: what `markdown_blocks` and `compose_markdown` take. Unlike `document_markdown`, it keeps
    /// a leading byte order mark.
    pub fn document_bytes(
        &self,
        work_id: String,
        document_id: String,
    ) -> Result<Vec<u8>, MobileError> {
        if docs::is_guide(&work_id, &document_id) {
            return Err(MobileError::NotFound { id: document_id });
        }
        Ok(self
            .engine
            .document_markdown(&work_id, &document_id)?
            .into_bytes())
    }

    /// One document's Markdown, as its file holds it.
    pub fn document_markdown(
        &self,
        work_id: String,
        document_id: String,
    ) -> Result<String, MobileError> {
        Ok(self.engine.document_markdown(&work_id, &document_id)?)
    }

    /// Opens a part to be written in: its blocks, its words, how long it reads and the line that prepares it.
    pub fn open_part(&self, work_id: String, part_id: String) -> Result<PartView, MobileError> {
        if docs::is_guide(&work_id, &part_id) {
            return docs::open_guide(self);
        }
        let view = self.engine.open_branch(&work_id, &part_id)?;
        let words = self.engine.part_words(&work_id, &part_id)?;
        let parent = self.engine.work_tree(&work_id).ok().and_then(|work| {
            let node = work.nodes.iter().find(|node| node.id == part_id)?;
            let parent_id = node.parent_id.as_ref()?;
            work.nodes
                .iter()
                .find(|candidate| &candidate.id == parent_id)
                .map(|candidate| candidate.short.clone())
        });
        let preparation = self
            .engine
            .branch_preparation(&work_id, &part_id)
            .ok()
            .flatten();
        let catalogue = preparation
            .as_ref()
            .and_then(|_| self.engine.list_roots(&work_id).ok());
        Ok(PartView {
            id: view.id.clone(),
            label: view.label.clone(),
            reference: view.reference.clone(),
            gender: match view.level.gender {
                vivarium_engine::Gender::Masculine => "masculine",
                vivarium_engine::Gender::Feminine => "feminine",
            }
            .to_owned(),
            parent,
            status: status_word(view.status).to_owned(),
            locked: view.locked,
            reopened: view.reopened,
            narrator: self.narrator(&work_id, &part_id),
            published_on: view.published_on.clone(),
            blocks_json: json(&view.blocks)?,
            verse: view.level.verse,
            words,
            reading_minutes: view.reading_minutes,
            revision: view.revision.clone(),
            modified_at: view.modified_at,
            preparation_json: preparation.as_ref().map(json).transpose()?,
            catalogue_json: catalogue.as_ref().map(json).transpose()?,
        })
    }

    /// What the file holds now, as a revision, without making it the open one: what a file that changed on disk says while the
    /// author's own text is still waiting. Saving over its revision with `keep_mine` is her choice to keep her text.
    pub fn part_stamp(&self, work_id: String, part_id: String) -> Result<PartStamp, MobileError> {
        if docs::is_guide(&work_id, &part_id) {
            return docs::guide_stamp(self);
        }
        let view = self.engine.peek_branch(&work_id, &part_id)?;
        Ok(PartStamp {
            revision: view.revision,
            modified_at: view.modified_at,
        })
    }

    /// Saves the part as the desktop does: the edits (`BlockEdit[]` as JSON) over the revision that was read, composed by the engine
    /// and written through its store. A file that changed on disk since is not overwritten, unless `keep_mine` says the author
    /// chose her text over the one that is there: then `revision` is the one `part_stamp` gave for it. `review_json` is the editor's
    /// `CommentEditState`: where the comments of the part sit in the text she edited, so that they follow it.
    pub fn save_part(
        &self,
        work_id: String,
        part_id: String,
        edits_json: String,
        revision: String,
        keep_mine: bool,
        review_json: Option<String>,
    ) -> Result<SaveOutcome, MobileError> {
        if docs::is_guide(&work_id, &part_id) {
            return docs::save_guide(self, &edits_json, &revision, keep_mine);
        }
        let edits: Vec<BlockEdit> =
            serde_json::from_str(&edits_json).map_err(|error| MobileError::Failed {
                detail: error.to_string(),
            })?;
        let review: Option<CommentEditState> = review_json
            .as_deref()
            .map(serde_json::from_str)
            .transpose()
            .map_err(|error: serde_json::Error| MobileError::Failed {
                detail: error.to_string(),
            })?;
        match self
            .engine
            .save_branch(&work_id, &part_id, edits, &revision, keep_mine, review)
        {
            Ok(receipt) => Ok(SaveOutcome::from(receipt)),
            Err(EngineError::ExternalEditConflict) => Ok(SaveOutcome::Conflict),
            Err(EngineError::Locked) => Ok(SaveOutcome::Locked),
            Err(EngineError::SaveFailed(detail)) => Ok(SaveOutcome::Failed { detail }),
            Err(other) => Err(other.into()),
        }
    }

    /// Puts what she typed and is not saved (`BlockEdit[]` as JSON) into a version, without writing the file: she goes on with the
    /// text that somebody else left in it. Whether one was recorded. Refused when the space keeps versions and none could be made,
    /// so that nothing is chosen over words that are nowhere else.
    pub fn keep_unsaved_text(
        &self,
        work_id: String,
        part_id: String,
        edits_json: String,
    ) -> Result<bool, MobileError> {
        let edits = docs::parsed(&edits_json)?;
        let kept = self.engine.keep_unsaved_text(&work_id, &part_id, edits)?;
        if !kept && self.engine.keeps_versions()? {
            return Err(MobileError::Failed {
                detail: "no version could be made of the text".to_owned(),
            });
        }
        Ok(kept)
    }

    /// The author is typing: the pause that groups what she saved into a version counts from now.
    pub fn still_typing(&self) {
        self.engine.still_typing();
    }

    /// Records now what was saved and is in no version yet: the app is going to the background.
    pub fn record_version(&self) {
        self.engine.record_version();
    }

    /// Names a version of the part as it is saved. Says `saved`, `name_taken`, `not_kept` or `busy`.
    pub fn save_named_version(
        &self,
        work_id: String,
        part_id: String,
        name: String,
    ) -> Result<String, MobileError> {
        Ok(
            match self.engine.save_named_version(&work_id, &part_id, &name)? {
                NamedOutcome::Saved => "saved",
                NamedOutcome::NameTaken => "name_taken",
                NamedOutcome::NotKept => "not_kept",
                NamedOutcome::Busy => "busy",
            }
            .to_owned(),
        )
    }

    /// The versions that hold the part, newest first.
    pub fn part_versions(
        &self,
        work_id: String,
        part_id: String,
    ) -> Result<Vec<VersionItem>, MobileError> {
        Ok(self
            .engine
            .branch_versions(&work_id, &part_id)?
            .versions
            .into_iter()
            .map(|version| VersionItem {
                id: version.id,
                at: version.at,
                name: version.subject,
                automatic: version.automatic,
            })
            .collect())
    }

    /// What a version of the part holds, as the editor's blocks (`Block[]`), as JSON. Nothing is written.
    pub fn version_blocks(
        &self,
        work_id: String,
        part_id: String,
        version_id: String,
    ) -> Result<String, MobileError> {
        json(
            &self
                .engine
                .version_text(&work_id, &part_id, &version_id)?
                .blocks,
        )
    }

    /// Puts a version back into the part that is open, as the Mac does: the text of now goes into a version first, and no
    /// version is lost.
    pub fn restore_version(
        &self,
        work_id: String,
        part_id: String,
        version_id: String,
    ) -> Result<(), MobileError> {
        self.engine
            .restore_version(&work_id, &part_id, &version_id)?;
        Ok(())
    }

    /// The Mac's commit the phone last received; empty while there is no Mac yet.
    pub fn phone_base(&self) -> Result<String, MobileError> {
        Ok(self.engine.phone_base()?.0)
    }
}

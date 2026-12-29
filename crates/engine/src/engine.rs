mod add_tree;
mod additions;
#[cfg(test)]
mod additions_tests;
mod agent;
mod block_move;
mod book;
#[cfg(test)]
mod book_tests;
mod canon;
mod chat;
mod cloud;
#[cfg(test)]
mod cloud_tests;
mod continuity;
mod conversation_note;
#[cfg(test)]
mod conversation_note_tests;
mod cycle;
mod dates;
mod decisions;
mod deleted;
mod deliveries;
#[cfg(test)]
mod deliveries_tests;
pub(crate) mod discoveries;
pub(crate) use discoveries::discoveries_of;
mod discussion;
pub(crate) mod document_views;
#[cfg(test)]
mod document_views_tests;
mod drafts;
mod finder;
mod health_fix;
mod kept_reads;
mod language_tools;
mod library;
mod trees;
#[cfg(test)]
mod trees_tests;
mod views;
#[cfg(test)]
mod views_tests;
pub use add_tree::{ComeIn, FolderHolds, FolderOffer, FolderUse, PickedFolder};
pub(crate) use cloud::declarations as cloud_declarations;
pub use cloud::{
    CloudAnswer, CloudArriving, CloudArrivingTree, CloudChange, CloudChangeDetail, CloudConnect,
    CloudDay, CloudDeletedTree, CloudDevice, CloudFile, CloudFound, CloudIncoming,
    CloudJoinedParagraph, CloudKeys, CloudOutcome, CloudPassage, CloudPlace, CloudProgress,
    CloudQuestion, CloudQuestionKind, CloudRefusal, CloudState, CloudStatus, GithubCopies,
    GithubCopy, GithubCreate, GithubPage, GithubSignIn,
};
pub use drafts::{DraftAction, DraftCursor, DraftState, DraftUpdate, DraftVersion};
pub use finder::{RevealTarget, SystemPane};
pub use library::{FolderEntry, FolderEntryKind, FolderPreview, SpaceChoice};
pub use links::{LinkAt, LinkRepairText};
pub use notebook_marks::{DecisionMark, MarkedEntry};
pub use notes::{NoteDraft, NotePage, NotePart};
pub use outside_files::{OutsidePassage, OutsidePiece, OutsidePieceKind};
pub use phone_ai::{Flushed, FlushedOne, Queued, QueuedKind};
pub use phone_bring_in::{CopiedFolder, LeftFile, LeftWhy};
pub use readings::{LastReading, ReadingDone, ReadingRequest};
pub use root_page::{
    IncomingConnection, IncomingKnowledge, IncomingLink, RemovedProperty, RootPageData,
    RootSourceView, UsedProperty,
};
#[cfg(test)]
mod archived_roots_tests;
#[cfg(test)]
mod around_tests;
#[cfg(test)]
mod bring_in_harness;
#[cfg(test)]
mod firm_tests;
#[cfg(test)]
mod graph_search_tests;
mod links;
#[cfg(test)]
mod links_tests;
mod map_pins;
#[cfg(test)]
mod map_pins_tests;
mod maps;
mod material;
#[cfg(test)]
mod material_tests;
#[cfg(test)]
mod read_tests;
pub(crate) use book::RECORD as PUBLICATION_RECORD;
pub(crate) use map_pins::AT as MAP_PINS;
pub use map_pins::MapPin;
mod media;
mod part_cover;
#[cfg(test)]
mod part_cover_tests;
#[cfg(test)]
mod tree_assets_tests;
pub use media::MediaSlice;
pub use part_cover::{PartCoverReceipt, PartCoverView};
#[cfg(test)]
mod media_readers_tests;
#[cfg(test)]
mod media_tests;
mod mentions;
pub(crate) use mentions::{FileStamp, file_stamp};
mod convert;
mod migration;
#[cfg(test)]
mod migration_labels_tests;
#[cfg(test)]
mod migration_part_labels_tests;
#[cfg(test)]
mod migration_real_tests;
#[cfg(test)]
mod migration_review_tests;
#[cfg(test)]
mod migration_round_tests;
#[cfg(test)]
mod migration_tests;
#[cfg(test)]
mod moments_tests;
mod named_version;
mod new_tree;
mod notebook;
mod notebook_marks;
mod notes;
#[cfg(test)]
mod notes_tests;
mod phone_ai;
mod phone_arrived;
mod phone_bring_in;
#[cfg(test)]
mod phone_bring_in_tests;
mod phone_close;
mod phone_entries;
mod phone_readings;
mod phone_second;
mod phone_settings;
#[cfg(test)]
mod phone_settings_tests;
mod phone_space;
mod phone_sync;
pub(crate) use phone_sync::landing::NotDone as LandingNotDone;
#[cfg(test)]
mod phone_sync_tests;
mod phone_talks;
#[cfg(test)]
mod phone_tests;
mod phone_trash;
mod phone_tree;
mod phone_tree_record;
#[cfg(test)]
mod phone_tree_record_tests;
#[cfg(test)]
pub(super) mod properties_tests;
#[cfg(test)]
mod strict_tests;
#[cfg(test)]
mod trial_tests;
pub use phone_sync::{
    ConflictView, Leaving, StartedOver, SyncChoice, SyncError, SyncProgress, SyncReport, SyncStage,
    SyncState,
};
pub use phone_tree_record::TreeRecord;
mod phone_notes;
#[cfg(test)]
mod phone_notes_tests;
pub use phone_notes::{MergedNotes, Note, NoteConflict, PartNotes};
mod phone_records;
mod root_views;
pub use phone_records::PhoneRecord;
#[cfg(test)]
mod space_plan_tests;
pub(crate) mod thumbnail;
pub use notebook::{KnowledgeView, LedgerKnows, LedgerRow, Notebook, NotebookSection};
mod outline;
mod outline_edit;
#[cfg(test)]
mod outline_edit_tests;
mod outline_views;
#[cfg(test)]
mod outline_views_tests;
mod redone;
pub use outline::{OutlinePerson, OutlineReference, OutlineRow, OutlineSection, OutlineStructure};
mod where_we_are;
pub use where_we_are::WhereWeAreView;
pub(crate) use where_we_are::declarations as where_we_are_declarations;
mod outside;
mod outside_files;
#[cfg(test)]
mod outside_files_tests;
mod preferences;
mod presence;
mod propagation;
pub(crate) mod properties;
mod proposed_changes;
#[cfg(test)]
mod proposed_changes_tests;
mod publication;
#[cfg(test)]
mod publication_tests;
mod queue;
mod read_only;
pub(crate) mod root_page;
pub use read_only::DocumentListing;
mod level_undo;
mod levels;
#[cfg(test)]
mod levels_tests;
mod proposed_passage;
mod proposed_settings;
mod readings;
#[cfg(test)]
mod relation_scenes_tests;
mod root_actions;
#[cfg(test)]
mod root_actions_tests;
#[cfg(test)]
mod root_media_tests;
mod scenes;
mod second_reading;
mod settings;
mod skills;
mod space_documents;
mod space_plan;
mod species;
#[cfg(test)]
mod species_tests;
mod story_checks;
mod story_reads;
mod style;
mod templates;
#[cfg(test)]
mod templates_tests;
pub(crate) use templates::rewritten_roots;
// The Tono's and the practice guide's views: what they need beyond their text, and the guide's own changes.
#[cfg(test)]
mod discoveries_tests;
#[cfg(test)]
mod style_tests;
mod tone_guide;
#[cfg(test)]
mod tone_guide_tests;
mod tray;
mod tree_actions;
#[cfg(test)]
mod tree_delete_tests;
#[cfg(test)]
mod tree_edit_tests;
#[cfg(test)]
mod types_tests;
mod view_marks;
#[cfg(test)]
mod view_marks_tests;
mod voice;
#[cfg(test)]
mod voice_tests;
#[cfg(test)]
mod where_we_are_tests;
mod who_knows;
#[cfg(test)]
mod withheld_tests;
mod work_search;
#[cfg(test)]
mod writers_tests;
pub use language_tools::UnknownNameCard;
pub use mentions::PreviewRoot;
pub(crate) use new_tree::zeed_names;
pub use new_tree::{
    CreatedTree, KitChoice, NewTreeOptions, RootDecision, RootIdea, RootIdeaCard, TreeDetails,
    TreeDraft, TreeReply, TreeTurn, WorkForm, Zeed, ZeedField,
};
pub use preferences::{ExampleCard, PreferenceCard, PreferenceEdit, PreferencesView};
pub(crate) use preferences::{accept_rule, known_rules, read_file as preferences_file};
pub use voice::VoicePart;

use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::thread;
use std::time::Duration;
use std::{collections::BTreeMap, fs};

use vivarium_core::{
    Block as CoreBlock, BlockKind, Document, Edit, GoesOut, Kit, Slip as CoreSlip,
    check as norm_check, read_branch as branch_info, split,
};

use crate::ai;
use crate::comments::{
    self, AcceptedSplice, CommentAction, CommentEditState, CommentPlacement, CommentReceipt,
    CommentStatus, Pending, Review,
};
use crate::dictation::{DictationEvent, DictationModel};
use crate::error::EngineError;
use crate::index::IndexedCraft;
use crate::kit::{KitData, ReviewCriterion, VoiceKind, default_kit, for_work};
use crate::language::{self, Speller, SpellingContext, SpellingEdit, SpellingSettings};
use crate::listen::{self, ListenSettings, SpeechEvent};
use crate::payload::{
    AddOption, AddedBranch, ArchivedBranch, Block, BlockEdit, BranchNode, BranchStatus, BranchView,
    ClaudeStatus, CodexStatus, CommentCreated, CopyReceipt, Follow, LeftBlock, NormKind, NormPiece,
    NormReport, NormSlip, OutsideChange, PlannedReceipt, PublishInfo, PublishReceipt, Resume,
    ReviewProgress, RootCatalogue, RootEdits, RootSummary, RootType, RootView, SaveReceipt,
    SpaceStatus, TypeInfo, VersionInfo, VersionList, VersionText, WorkBlockKind, WorkView,
};
use crate::planned;
use crate::point_of_view::{self, PointOfView, PointOfViewReceipt, PointOfViewRoot};
use crate::publish;
use crate::roots;
use crate::settings::{DictationSettings, Model, Task, TextSettings};
use crate::space::{self, Appearance, Launch};
use crate::store::{self, Action, Decision, Moment, Outcome, SavedFile, Stamp, Store, WriteError};
use crate::tree::{self, Node};
use crate::trouble_log::{Heeded, Level, Line, gave_up, note};
pub use space_documents::{PracticeGuide, SpaceDocument, SpaceDocumentView};

/// How often the open branch's file is looked at for changes made by other programs.
const POLL: Duration = Duration::from_millis(300);

/// How often the engine looks at whether the author's pause has made a version due.
const VERSION_POLL: Duration = Duration::from_secs(1);

/// What the engine tells the app about, through the one channel the app hands it at startup.
#[derive(Debug, Clone)]
pub enum EngineEvent {
    /// The open branch's file changed on disk in a way Vivarium did not write.
    BranchChangedOutside(OutsideChange),
    /// Other programs changed texts of the open work, and they have stopped.
    OutsideFiles(crate::outside_files::OutsideNotice),
    /// An agent left a review comment on a branch.
    CommentCreated(Box<CommentCreated>),
    /// A review has changed stage.
    ReviewProgress(ReviewProgress),
    /// A conversation has received input, progress or a reply.
    ChatUpdated(Box<ai::chat::ChatUpdate>),
    /// A draft generation has changed stage.
    DraftUpdated(DraftUpdate),
    /// An agent at work has given a sign of life: whoever waits for one knows it has not gone.
    AgentHeard,
    /// Claude Code does a task the author started, because the Codex chosen for it is away.
    ClaudeStandsIn,
    /// What waits in the review tray «Por revisar» of this work changed.
    TrayChanged(String),
    /// A natural close left proposals waiting, and the author is told once.
    TrayOffered(crate::agent::TrayOffer),
    /// The names, aliases or dismissals used by the open work changed.
    MentionRulesChanged(String),
    /// A source of the open work's graph changed on disk.
    GraphChanged(String),
    /// A version was recorded in the author space: the versions of the open branch may have grown.
    VersionsChanged,
    /// The state of the copy in the cloud changed.
    CloudChanged,
    /// Where the sign-in of GitHub is.
    GithubSignIn(GithubSignIn),
    /// Another device's changes came from the copy and were written. It is not a change of another program's.
    CloudArrived { device: String, paths: Vec<String> },
    /// The space's appearance was chosen: every window takes it at once.
    AppearanceChanged(Appearance),
    /// The text's font, width or size was chosen: every window applies it at once.
    TextChanged(TextSettings),
    /// The dictation language or shortcut was chosen: every window takes it at once.
    DictationSettingsChanged(DictationSettings),
    /// Another folder became the author space.
    SpaceChanged,
    /// A window changed the spelling preference or author dictionary.
    SpellingSettingsChanged,
    /// A macOS speech utterance began or ended.
    Speech(SpeechEvent),
    /// The conversion of a folder being brought in made progress, ended or was undone.
    MigrationChanged(String),
    /// The dictation model's download moved, stopped or finished.
    DictationModel(DictationModel),
    /// A dictation started, ended or produced text.
    Dictation(DictationEvent),
}

/// The branch in the editor: its file, the text it was read as, and the token for those bytes.
pub(crate) struct Open {
    pub(crate) work_id: String,
    pub(crate) branch_id: String,
    pub(crate) path: PathBuf,
    pub(crate) document: Arc<Document>,
    pub(crate) hash: String,
    pub(crate) stamp: Stamp,
    pub(crate) publishable: bool,
    /// Whether the author unlocked this branch's approved or published text for this opening.
    pub(crate) unlocked: bool,
    /// The published branch's source when the author unlocked it: what her changes are told against.
    pub(crate) redone_from: Option<String>,
    /// The approved branch's source when the author last unlocked it: while she only puts misspelt words right it stays approved.
    pub(crate) approved_from: Option<String>,
    /// Whether a phone's request opened it: no editor of the desktop shows it, and another request may open another.
    pub(crate) for_phone: bool,
    comment_undo: BTreeMap<String, Arc<Document>>,
    pub(crate) comment_checkpoint: Option<String>,
}

impl Open {
    pub(crate) fn read_revision(&self, revision: &str) -> Result<Vec<u8>, EngineError> {
        let bytes = fs::read(&self.path).map_err(|_| EngineError::ExternalEditConflict)?;
        if store::hash(&bytes) != revision {
            return Err(EngineError::ExternalEditConflict);
        }
        Ok(bytes)
    }

    /// Whether the saved text is locked: approved, scheduled or published, and not unlocked.
    pub(crate) fn locked(&self) -> bool {
        !self.unlocked && self.status().is_some_and(vivarium_core::Status::is_locked)
    }

    /// Approved again after it changed: its text is locked like that of any approved part.
    pub(crate) fn approved_again(&mut self) {
        self.unlocked = false;
    }

    /// The state its file records.
    pub(crate) fn status(&self) -> Option<vivarium_core::Status> {
        vivarium_core::read_branch_header(split(self.document.source()).front)
            .and_then(|info| info.status)
    }

    /// Writes a change to the prose: refused while the text is locked, so the author's approved or
    /// published words change only after she unlocks them. Nothing is written then.
    pub(crate) fn write_prose_from(
        &self,
        store: &mut Store,
        source: &str,
        base: &str,
    ) -> Result<(), EngineError> {
        if self.locked() && split(source).body != split(self.document.source()).body {
            return Err(EngineError::Locked);
        }
        self.write_from(store, source, base)
    }

    pub(crate) fn write_from(
        &self,
        store: &mut Store,
        source: &str,
        base: &str,
    ) -> Result<(), EngineError> {
        store
            .write(&self.path, source.as_bytes(), base)
            .map_err(refused)
    }
}

impl Open {
    fn review_target(
        &self,
        work_id: String,
        branch_id: String,
        lenses: Vec<ReviewCriterion>,
        selection: Option<crate::payload::ReviewSelection>,
    ) -> Result<ai::review::ReviewTarget, EngineError> {
        let selection = selection
            .map(|selection| {
                self.selected(&selection).ok_or_else(|| {
                    EngineError::Invalid("the selected passage is no longer available".to_owned())
                })
            })
            .transpose()?;
        Ok(ai::review::ReviewTarget {
            work_id,
            branch_id,
            lenses,
            selection,
            consistency: false,
            copyedit: false,
            reading: None,
            avoid: Vec::new(),
            discussion: None,
            skip_commented: false,
            second_reading: None,
            journal: None,
            watch: None,
        })
    }

    /// The passage the author chose, as the run and the comments it leaves find it: they read the saved file, whose paragraphs do not
    /// carry the editor's names.
    fn selected(
        &self,
        selection: &crate::payload::ReviewSelection,
    ) -> Option<ai::review::Selected> {
        let spans = selection
            .ranges
            .iter()
            .cloned()
            .map(vivarium_core::CommentSpan::from)
            .collect::<Vec<_>>();
        let prose = vivarium_core::CommentProse::new(&self.document);
        let range = prose
            .range(&spans)
            .filter(|_| selection.revision == self.hash)?;
        Some(ai::review::Selected {
            place: comments::Place::of(&prose, range, self.document.body())?,
            ranges: prose
                .reopened(&spans)?
                .into_iter()
                .map(comments::CommentRange::from)
                .collect(),
        })
    }

    pub(crate) fn review_cards(
        &self,
        store: &mut Store,
        work: &Path,
    ) -> Result<Vec<comments::CommentCard>, EngineError> {
        let mut review = Review::read(work, &self.path, &self.hash)?;
        review
            .recover(store, work, &self.branch_id, &self.hash)
            .noted("review", "not-recovered");
        review.track_open(store, &self.document)?;
        Ok(review.cards(&self.document))
    }

    pub(crate) fn compose(
        &self,
        edits: Vec<BlockEdit>,
        checkpoint: Option<&str>,
    ) -> Result<Document, EngineError> {
        let Some(previous) = checkpoint
            .filter(|&saved| self.comment_checkpoint.as_deref() != Some(saved))
            .and_then(|saved| self.comment_undo.get(saved))
        else {
            return Self::compose_edits(&self.document, edits);
        };
        // History only changes the editor's body. Keep any later publication metadata.
        let current = split(self.document.source());
        let body = split(previous.source()).body;
        let previous = previous.resplice(format!("{}{}{body}", current.bom, current.front));
        if editor_edits(&previous) == edits {
            return Ok(previous);
        }
        Self::compose_edits(&previous, edits)
    }

    fn compose_edits(document: &Document, edits: Vec<BlockEdit>) -> Result<Document, EngineError> {
        Ok(document.compose(&edits.into_iter().map(edit).collect::<Vec<_>>())?)
    }

    fn save_edits(
        &mut self,
        store: &mut Store,
        work: &Path,
        edits: Vec<BlockEdit>,
        base: &str,
        on_disk: Vec<u8>,
        edits_review: Option<CommentEditState>,
    ) -> Result<(), EngineError> {
        let (placements, checkpoint) = edits_review.map_or_else(
            || (None, self.comment_checkpoint.clone()),
            |review| (Some(review.placements), review.checkpoint),
        );
        let composed = self.compose(edits, checkpoint.as_deref())?;
        let target = store::hash(composed.source().as_bytes());
        let review = placements
            .map(|placements| {
                self.stage_review_edits(store, work, &composed, &target, Some(placements))
            })
            .transpose()?
            .flatten();
        if on_disk != composed.source().as_bytes() {
            self.write_prose_from(store, composed.source(), base)?;
        }
        advance_review(review, store, &target);
        self.hash = target;
        self.stamp = Stamp::of(&self.path)?;
        self.document = Arc::new(composed);
        self.comment_checkpoint = checkpoint;
        Ok(())
    }

    fn apply_norm_fix(
        &mut self,
        store: &mut Store,
        work: &Path,
        base: &str,
        placements: Option<Vec<CommentPlacement>>,
        (disabled, only): (&[NormKind], Option<&[NormSlip]>),
    ) -> Result<String, EngineError> {
        let mut slips = enabled_slips(&self.document, disabled);
        if let Some(chosen) = only {
            // Each found by what it is and not by its place in a list that the rules may have changed since the check: the
            // others stay as the author wrote them, and a slip that is no longer there is not replaced by another.
            slips.retain(|slip| chosen.contains(&norm_slip(slip)));
            if slips.len() != chosen.len() {
                return Err(EngineError::ExternalEditConflict);
            }
        }
        let source = splice_slips(self.document.source(), &slips);
        // Keep the ids the editor holds: a fresh parse would renumber every block and the next save
        // or undo would name the wrong one.
        let document = self.document.resplice(source);
        // The words of headings, lists, quotes and tables are fixed the way the editor writes them.
        let document = vivarium_core::fix_rich(&document, &slips)?;
        let revision = store::hash(document.source().as_bytes());
        let review = placements
            .map(|placements| {
                self.stage_review_edits(store, work, &document, &revision, Some(placements))
            })
            .transpose()?
            .flatten();
        self.write_prose_from(store, document.source(), base)?;
        advance_review(review, store, &revision);
        self.document = Arc::new(document);
        self.hash.clone_from(&revision);
        self.stamp = Stamp::of(&self.path)?;
        Ok(revision)
    }

    pub(crate) fn stage_review_edits(
        &self,
        store: &mut Store,
        work: &Path,
        composed: &Document,
        target: &str,
        placements: Option<Vec<CommentPlacement>>,
    ) -> Result<Option<Review>, EngineError> {
        let Ok(mut review) = Review::read(work, &self.path, &self.hash) else {
            return Ok(None);
        };
        // A log that cannot be repaired yet must never stop the author from saving prose.
        review
            .recover(store, work, &self.branch_id, &self.hash)
            .noted("review", "not-recovered");
        match placements {
            Some(placements) => review.stage_edits(store, composed, target, placements)?,
            None => review.stage_revision(store, composed, target)?,
        }
        Ok(Some(review))
    }

    /// Finishes a decision that waits before the text is replaced. A decision the journal holds as
    /// applied is recorded later if its log cannot be written now: only one whose proof would be lost
    /// keeps the text from being replaced.
    fn recover_review(&self, store: &mut Store, work: &Path) -> Result<(), EngineError> {
        if let Ok(mut review) = Review::read(work, &self.path, &self.hash) {
            let recovered = review.recover(store, work, &self.branch_id, &self.hash);
            if recovered.is_err() && review.unsettled() {
                return recovered;
            }
        }
        Ok(())
    }

    /// A note, or the removal of a comment: the comments change and the prose does not.
    fn edit_records(
        &self,
        store: &mut Store,
        work: &Path,
        review: &mut Review,
        action: CommentAction,
        (date, at): (&str, &str),
    ) -> Result<(), EngineError> {
        match action {
            CommentAction::Note { id, ranges, text } => {
                review.note(store, &self.document, id, ranges, text, at)
            }
            CommentAction::Delete { id } => self.delete_comment(store, work, review, &id, date),
            _ => Ok(()),
        }
    }

    /// Removes a comment's record and logs it. The prose is never touched.
    fn delete_comment(
        &self,
        store: &mut Store,
        work: &Path,
        review: &mut Review,
        id: &str,
        date: &str,
    ) -> Result<(), EngineError> {
        let quote = review.delete(store, id)?;
        // The removal matters more than its log line, as a copy does.
        store
            .append_decision(
                work,
                &Decision {
                    date,
                    branch: &self.branch_id,
                    action: Action::DeleteComment {
                        comment_id: id,
                        quote: &quote,
                        decided_by: comments::CommentAuthor::Author,
                    },
                },
            )
            .noted("decisions", "not-written");
        Ok(())
    }

    fn review_action(
        &mut self,
        store: &mut Store,
        work: &Path,
        review: &mut Review,
        action: CommentAction,
        date: &str,
        at: &str,
    ) -> Result<(Option<Vec<Block>>, bool), EngineError> {
        let (updated, next, proposed) = match action {
            CommentAction::Note { .. } | CommentAction::Delete { .. } => {
                self.edit_records(store, work, review, action, (date, at))?;
                return Ok((None, true));
            }
            CommentAction::Resolve { .. } | CommentAction::Reject { .. } => {
                (review.plan_close(&action)?, None, None)
            }
            CommentAction::Accept {
                id,
                ranges,
                quote,
                proposal,
                replacement,
            } => {
                let text = replacement.as_deref().unwrap_or(&proposal);
                let next =
                    review.plan_accept(&self.document, &id, ranges, &quote, &proposal, text)?;
                let mut updated = review.decide(&id, CommentStatus::Accepted, None)?;
                let proposed = replacement.filter(|text| text != &proposal).map(|text| {
                    updated.proposal = Some(text);
                    proposal
                });
                (updated, Some(next), proposed)
            }
        };
        self.write_review_decision(store, work, review, updated, (next, proposed), date)
    }

    fn write_review_decision(
        &mut self,
        store: &mut Store,
        work: &Path,
        review: &mut Review,
        updated: comments::Comment,
        (next, proposed): (Option<AcceptedSplice>, Option<String>),
        date: &str,
    ) -> Result<(Option<Vec<Block>>, bool), EngineError> {
        let target = next.as_ref().map_or_else(
            || self.hash.clone(),
            |splice| store::hash(splice.document.source().as_bytes()),
        );
        if let Some(splice) = &next
            && self.hash != target
        {
            review.stage_splice(store, &self.document, splice, &target, &updated.id)?;
        }
        let mut pending = Pending::new(target.clone(), date, updated, proposed);
        review.prepare(store, &pending)?;
        let changed = self.hash != target;
        let blocks = self.write_review_prose(store, review, next, target)?;
        if changed {
            review
                .mark_applied(store, &mut pending)
                .noted("review", "applied-not-marked");
            review
                .advance(store, &self.hash)
                .noted("review", "not-advanced");
        }
        let recorded = review.finish(store, work, &self.branch_id, pending).is_ok();
        Ok((blocks, recorded))
    }

    fn write_review_prose(
        &mut self,
        store: &mut Store,
        review: &mut Review,
        next: Option<AcceptedSplice>,
        target: String,
    ) -> Result<Option<Vec<Block>>, EngineError> {
        let Some(splice) = next else { return Ok(None) };
        let next = splice.document;
        if self.hash != target {
            if let Err(error) = self.write_prose_from(store, next.source(), &self.hash) {
                review.cancel(store).noted("review", "not-cancelled");
                review
                    .advance(store, &self.hash)
                    .noted("review", "not-advanced");
                return Err(error);
            }
            let previous = std::mem::replace(&mut self.document, Arc::new(next));
            self.comment_undo.insert(self.hash.clone(), previous);
            self.comment_undo
                .insert(target.clone(), self.document.clone());
            self.comment_checkpoint = Some(target.clone());
            self.hash = target;
            if let Ok(stamp) = Stamp::of(&self.path) {
                self.stamp = stamp;
            }
        }
        Ok(Some(blocks_of(&self.document)))
    }
}

pub(crate) fn advance_review(review: Option<Review>, store: &mut Store, target: &str) {
    if let Some(mut review) = review {
        review
            .advance(store, target)
            .noted("review", "not-advanced");
    }
}

fn editor_edits(document: &Document) -> Vec<BlockEdit> {
    blocks_of(document)
        .into_iter()
        .map(Block::unchanged_edit)
        .collect()
}

struct State {
    launch: Launch,
    library: library::Library,
    open: Option<Open>,
    open_root: Option<roots::OpenRoot>,
    /// The document of the space the editor holds open, whose blocks the editor's edits name.
    space_open: Option<space_documents::OpenSpaceDocument>,
    reported: Option<String>,
    /// The texts of the open work, watched for what other programs do to them. None on the phone, which has no other program there.
    outside: Option<crate::outside_files::Watched>,
    /// The last move of the Escaleta, which «Deshacer» takes back.
    outline_undo: Option<outline_edit::OutlineUndo>,
    /// The last change of a tree's levels, which «Deshacer» takes back.
    level_undo: Option<level_undo::LevelUndo>,
    /// Her last answer to a question of the copy, which «Deshacer» takes back.
    answered: Option<cloud::Answered>,
    /// The last change to templates, or to a root's template, which «Deshacer» takes back.
    templates_undo: Option<templates::TemplatesUndo>,
    store: Store,
    /// What the notebook's pages changed and can still take back.
    journal: crate::undo::Journal,
    /// The second readings made since the app opened, by the part they read.
    second_readings: crate::second_reading::Held,
    /// What ⌘Z can put back in the author's voice, from this run of the app.
    voice_steps: crate::voice::edits::Steps,
    /// What a sync could not move because she has it open, by the phone that moved it: it moves when she closes the work or quits.
    to_move: std::collections::BTreeMap<PathBuf, Vec<(String, String)>>,
}

impl State {
    /// Keeps a root just written as the open one, unless another is open: a change to a second
    /// root never takes the place of the one whose text the editor still has to save.
    fn keep_open(&mut self, work: &Path, id: &str, root: roots::OpenRoot) {
        if self
            .open_root
            .as_ref()
            .is_none_or(|open| open.matches(work, id))
        {
            self.open_root = Some(root);
        }
    }

    /// The engine as it starts: nothing is open.
    fn at_start() -> State {
        State {
            launch: Launch::None,
            library: library::Library::default(),
            open: None,
            open_root: None,
            templates_undo: None,
            space_open: None,
            reported: None,
            outside: None,
            journal: crate::undo::Journal::default(),
            outline_undo: None,
            level_undo: None,
            answered: None,
            store: Store::default(),
            second_readings: crate::second_reading::Held::new(),
            voice_steps: crate::voice::edits::Steps::default(),
            to_move: std::collections::BTreeMap::new(),
        }
    }

    fn root(&self) -> Result<&Path, EngineError> {
        match &self.launch {
            Launch::Space(root) => Ok(root),
            _ => Err(EngineError::NotASpace),
        }
    }

    fn work(&self, work_id: &str) -> Result<PathBuf, EngineError> {
        space::work_dir(self.root()?, work_id)
            .ok_or_else(|| EngineError::NotFound(work_id.to_owned()))
    }

    /// A change to the open file that Vivarium did not write and has not reported yet.
    ///
    /// Its bytes are compared at every look: a program can leave other bytes with the size and the
    /// modification time the file had, so neither tells whether it changed.
    fn outside_change(&mut self) -> Option<OutsideChange> {
        let open = self.open.as_mut()?;
        let stamp = Stamp::of(&open.path).ok()?;
        let now = store::hash(&fs::read(&open.path).ok()?);
        open.stamp = stamp;
        if now == open.hash || self.reported.as_deref() == Some(now.as_str()) {
            return None;
        }
        let change = OutsideChange {
            work_id: open.work_id.clone(),
            branch_id: open.branch_id.clone(),
            modified_at: stamp.seconds(),
        };
        self.reported = Some(now);
        Some(change)
    }

    /// The files waiting for a version when `moment` has come, with the folder of the space.
    fn due(&mut self, moment: Moment) -> Option<(PathBuf, Vec<SavedFile>, bool)> {
        let root = self.launch.space().ok()?.to_path_buf();
        let (files, expected) = self.store.take(moment)?;
        Some((root, files, expected))
    }
}

/// What a copy left out, as the interface tells it: how many of each kind.
fn left_out(left: std::collections::BTreeMap<vivarium_core::WorkBlock, usize>) -> Vec<LeftBlock> {
    left.into_iter()
        .filter_map(|(kind, count)| {
            Some(LeftBlock {
                kind: WorkBlockKind::of(kind)?,
                count: u32::try_from(count).unwrap_or(u32::MAX),
            })
        })
        .collect()
}

pub(crate) fn lock<T>(state: &Mutex<T>) -> MutexGuard<'_, T> {
    state.lock().unwrap_or_else(PoisonError::into_inner)
}

fn watch(
    state: &Weak<Mutex<State>>,
    recording: &Mutex<()>,
    events: &Sender<EngineEvent>,
    now: &ai::Now,
) {
    loop {
        thread::sleep(POLL);
        let Some(strong) = state.upgrade() else {
            return;
        };
        let change = lock(&strong).outside_change();
        drop(strong);
        if let Some(change) = &change {
            let line = Line::new("file", "changed-outside").id("work", &change.work_id);
            note(Level::Info, line.id("branch", &change.branch_id));
        }
        if let Some(change) = change
            && !outside::tell(state, recording, events, now, change)
        {
            return;
        }
    }
}

/// Records a version each time the author's saved changes have had their pause without typing.
fn version_after_pauses(
    state: &Weak<Mutex<State>>,
    recording: &Mutex<()>,
    events: &Sender<EngineEvent>,
) {
    loop {
        thread::sleep(VERSION_POLL);
        let Some(state) = state.upgrade() else { return };
        record_when_due(&state, recording, events, Moment::AfterPause);
    }
}

/// Records what waits for a version, when `moment` has come. Git refusing is no loss, and the
/// engine goes on: what waited waits for another pause.
///
/// The engine's state is not held while git runs, so the author can save meanwhile, and it is not
/// held either when a refusal is noted: a refused version never keeps the engine to itself.
fn record_when_due(
    state: &Mutex<State>,
    recording: &Mutex<()>,
    events: &Sender<EngineEvent>,
    moment: Moment,
) -> Outcome {
    let _one_at_a_time = lock(recording);
    record_due(state, events, moment)
}

/// Whoever calls this holds the lock that keeps recordings one at a time.
fn record_due(state: &Mutex<State>, events: &Sender<EngineEvent>, moment: Moment) -> Outcome {
    let due = lock(state).due(moment);
    let Some((root, files, expected)) = due else {
        return Outcome::Nothing;
    };
    keep(state, events, &root, &files, expected)
}

/// Records the saved bytes into a version. Git refusing is no loss: the files go on
/// waiting for another pause. Whoever calls this holds the lock that keeps recordings one at a time.
fn keep(
    state: &Mutex<State>,
    events: &Sender<EngineEvent>,
    root: &Path,
    files: &[SavedFile],
    expected: bool,
) -> Outcome {
    let (outcome, left_out) = store::record_batch(root, files, expected);
    {
        let mut state = lock(state);
        if outcome == Outcome::Failed {
            let line = Line::new("versions", "not-recorded").code("git-refused");
            note(
                Level::Error,
                line.num("files", u32::try_from(files.len()).unwrap_or(u32::MAX)),
            );
            state.store.retry(files);
        } else if left_out {
            state.store.note_left_out(true);
        } else if outcome.is_recorded() {
            state.store.note_left_out(false);
        }
    }
    if outcome.is_recorded() {
        let _ = events.send(EngineEvent::VersionsChanged);
    }
    outcome
}

/// Why a file the engine wrote over was not written.
pub(crate) fn refused(error: WriteError) -> EngineError {
    match error {
        WriteError::Changed => EngineError::ExternalEditConflict,
        WriteError::Io(error) => EngineError::SaveFailed(error.to_string()),
    }
}

type ViewsSeen = Mutex<std::collections::BTreeMap<PathBuf, crate::settings::ViewsMemory>>;

/// The engine: the author space on disk, the works and branches in it, and the way text is saved.
#[derive(Clone)]
pub struct Engine {
    state: Arc<Mutex<State>>,
    mention_work: mentions::CurrentWork,
    /// Held while a version is recorded, so that two recordings never meet.
    recording: Arc<Mutex<()>>,
    /// What each work's «Vistas» has had since the app opened: looking at a work writes nothing to it.
    views_seen: Arc<ViewsSeen>,
    events: Sender<EngineEvent>,
    /// The kit a work that names none is read as; each work's own is `kit_for`.
    kit: Arc<Kit>,
    voice_kind: Arc<VoiceKind>,
    /// The Mac's own spelling checker, once the app hands it over.
    speller: Arc<std::sync::OnceLock<Speller>>,
    /// The Mac's Trash, once the app hands it over: what a phone's «Eliminar…» is carried out with.
    trash: Arc<std::sync::OnceLock<phone_trash::Trash>>,
    // Keep the listener outside State so stopping it can wait for writes that need State.
    server: Arc<Mutex<WorkServer>>,
    now: ai::Now,
    claude: Arc<ai::claude::Jobs>,
    /// The folders whose conversion is running in this process.
    migrating: Arc<Mutex<std::collections::BTreeSet<String>>>,
    /// Held while a phone is answered, so that no other space is opened under the answer.
    space_gate: Arc<phone_space::SpaceGate>,
    /// Whether this engine runs on the phone: the space keeps its versions as files and no process is started.
    phone: bool,
    /// The runs the Mac follows for phones, and the queue of the phone's own requests.
    phone_ai: Arc<phone_ai::PhoneAi>,
    /// How many times the author has cancelled saving a whole work.
    book_cancels: Arc<std::sync::atomic::AtomicU64>,
    /// Held while the changes of a card are applied or taken back, so that two answers never run together.
    applying: Arc<Mutex<()>>,
    /// What the searches of the work keep between them.
    search: Arc<crate::work_search::Memory>,
    /// The copy in the cloud: what it is doing and who talks to it.
    cloud: Arc<cloud::Runtime>,
}

#[derive(Default)]
struct WorkServer {
    review: Option<ai::review::AgentRun>,
    close: Option<ai::review::AgentRun>,
    migration: Option<ai::review::AgentRun>,
    canon: Option<ai::review::AgentRun>,
    presence: Option<ai::review::AgentRun>,
    /// The small run that reads what the author rejected or corrected and proposes a preference.
    lessons: Option<ai::review::AgentRun>,
    /// The run that proposes the marks a document's view recognises.
    view_marks: Option<ai::review::AgentRun>,
    /// The preference runs that wait for the run that is active to end.
    queue: queue::Queue,
    /// The conversation the author deleted last, with its bytes, while she may still take it back.
    deleted_chat: Option<chat::DeletedChat>,
    /// The blocks the author moved to another file last, with both files' bytes, while she may still take it back.
    moved_blocks: Option<block_move::MovedBlocks>,
    chat: Option<chat::RunningChat>,
    draft: Option<drafts::RunningDraft>,
    /// Set while the AI fills a new root, which is a run of its own.
    filling: Arc<std::sync::atomic::AtomicBool>,
    vivarium: Option<ai::Vivarium>,
    work_id: Option<String>,
    /// Whether a phone's request opened the work served: no window of the desktop shows it.
    for_phone: bool,
    opening: Option<(String, store::Directory)>,
    #[cfg(any(test, all(debug_assertions, feature = "e2e-webdriver")))]
    test_server: Option<ai::Running>,
}

impl WorkServer {
    /// Whether the author has this work open, or is opening it.
    fn has(&self, work_id: &str) -> bool {
        self.work_id.as_deref() == Some(work_id)
            || self
                .opening
                .as_ref()
                .is_some_and(|(opening, _)| opening == work_id)
    }

    fn can_start_run(&self, work_id: &str) -> bool {
        self.work_id.as_deref() == Some(work_id) && !self.agent_active()
    }
}

/// The text a save writes over, refused when it is not the one the editor was on and she did not choose to keep hers.
fn held_under(open: &Open, base: &str, keep_mine: bool) -> Result<String, EngineError> {
    if !keep_mine && open.hash != base {
        return Err(EngineError::ExternalEditConflict);
    }
    Ok(open.document.source().to_owned())
}

/// What a save answers with, read from the open branch after what followed it.
fn saved(state: &State) -> Result<SaveReceipt, EngineError> {
    let open = state
        .open
        .as_ref()
        .ok_or_else(|| EngineError::Invalid("the branch is not the open one".to_owned()))?;
    Ok(SaveReceipt {
        revision: open.hash.clone(),
        reading_minutes: reading_minutes(&open.document),
        status: None,
    })
}

/// The branch at `path` as the author unlocked it: it stays so when it is read again, with the text it is being redone from.
fn held_unlock<'a>(previous: Option<&'a Open>, path: &Path) -> Option<&'a Open> {
    previous.filter(|open| open.path == path && open.unlocked)
}

/// The landmark of a space opened or refused: every file and folder named from here on is inside it.
pub(crate) fn note_launch(launch: &Launch) {
    let (level, line) = match launch {
        Launch::None => return,
        Launch::Space(_) => (Level::Info, Line::new("space", "opened")),
        Launch::NotASpace { .. } => (Level::Warn, Line::new("space", "refused").code("notASpace")),
    };
    note(level, line);
}

/// Finishes what a closed app left half done in a work; what cannot be finished stays, and is recorded.
fn recover_work(store: &mut Store, work_id: &str, work: &Path, directory: &store::Directory) {
    note(Level::Info, Line::new("work", "opened").id("work", work_id));
    if store::recover_branch_move(directory).is_err() {
        gave_up("work", "branch-move-recovery", work_id);
    }
    store::restore_interrupted_saves(work);
    if store.recover_root_move(directory).is_err() {
        gave_up("work", "root-move-recovery", work_id);
    }
}

impl Engine {
    /// Starts the engine with the app's event channel and ISO 8601 clock.
    ///
    /// # Errors
    /// When the kit data is unreadable or a watcher thread cannot start.
    pub fn start(
        events: Sender<EngineEvent>,
        now: impl Fn() -> String + Send + Sync + 'static,
    ) -> Result<Engine, EngineError> {
        let KitData { kit, voice, .. } = default_kit()?;
        let state = Arc::new(Mutex::new(State::at_start()));
        let weak = Arc::downgrade(&state);
        let for_the_pause = Arc::downgrade(&state);
        let recording = Arc::new(Mutex::new(()));
        let mention_work = mentions::watch(events.clone())?;
        let for_versions = events.clone();
        let for_engine = events.clone();
        let one_at_a_time = Arc::clone(&recording);
        let watch_recording = Arc::clone(&recording);
        let now: ai::Now = Arc::new(now);
        let watch_now = Arc::clone(&now);
        thread::Builder::new()
            .name("vivarium-watch".to_owned())
            .spawn(move || watch(&weak, &watch_recording, &events, &watch_now))?;
        thread::Builder::new()
            .name("vivarium-versions".to_owned())
            .spawn(move || version_after_pauses(&for_the_pause, &one_at_a_time, &for_versions))?;
        outside_files::start(&state, &recording, &for_engine, &now)?;
        let engine = Engine {
            state,
            mention_work,
            recording,
            views_seen: Arc::default(),
            events: for_engine,
            kit: Arc::new(kit),
            voice_kind: Arc::new(voice),
            speller: Arc::default(),
            book_cancels: Arc::default(),
            applying: Arc::default(),
            trash: Arc::default(),
            server: Arc::new(Mutex::new(WorkServer::default())),
            now,
            claude: Arc::default(),
            migrating: Arc::default(),
            space_gate: Arc::default(),
            phone: false,
            phone_ai: Arc::default(),
            search: Arc::default(),
            cloud: Arc::default(),
        };
        engine.watch_quiet_chats();
        engine.hear_claude();
        Ok(engine)
    }

    /// Passes on what Claude Code says of itself.
    fn hear_claude(&self) {
        let for_signs = self.events.clone();
        self.claude.tell_signs(move || {
            let _ = for_signs.send(EngineEvent::AgentHeard);
        });
        let for_stand_in = self.events.clone();
        self.claude.tell_stand_in(move || {
            let _ = for_stand_in.send(EngineEvent::ClaudeStandsIn);
        });
    }

    /// Starts the engine for the phone and tablet: it saves as the desktop does, but the version history is kept as files in the
    /// space (a snapshot and its manifest) and no process is ever started for it.
    ///
    /// # Errors
    /// When the kit data is unreadable or a watcher thread cannot start.
    pub fn start_on_phone(
        events: Sender<EngineEvent>,
        now: impl Fn() -> String + Send + Sync + 'static,
    ) -> Result<Engine, EngineError> {
        Ok(Engine {
            phone: true,
            ..Engine::start(events, now)?
        })
    }

    /// What the phone remembers of the Mac it last met: that Mac's commit and the hash of each file it came with, by path inside
    /// the space. The phone's own changes are the files whose hash differs.
    ///
    /// # Errors
    /// When the app was not launched on a space.
    pub fn phone_base(
        &self,
    ) -> Result<(String, std::collections::BTreeMap<String, String>), EngineError> {
        let base = store::phone_base(&self.root()?);
        Ok((base.commit, base.files))
    }

    /// Remembers what the Mac sent: its commit and the hash of each file.
    ///
    /// # Errors
    /// When the app was not launched on a space or the base cannot be written.
    pub fn set_phone_base(
        &self,
        commit: &str,
        files: std::collections::BTreeMap<String, String>,
    ) -> Result<(), EngineError> {
        store::set_phone_base(
            &self.root()?,
            &store::PhoneBase {
                commit: commit.to_owned(),
                files,
                ..Default::default()
            },
        )
        .map_err(|error| EngineError::SaveFailed(error.to_string()))
    }

    /// Points the engine at the folder the app was launched on. Nothing is written to it.
    pub fn open_space(&self, folder: &Path) {
        if self.phone {
            // One that made way for this and could not be deleted then.
            store::clear_aside(folder).noted("space", "old-copy-not-deleted");
        }
        self.launch(space::launch(folder));
    }

    /// Leaves the engine with no space open: whatever was on its way finds none to write in.
    fn close_space(&self) {
        self.launch(Launch::None);
    }

    fn launch(&self, launch: Launch) {
        note_launch(&launch);
        let _answered = self.space_gate.close();
        let mut server = lock(&self.server);
        *server = WorkServer::default();
        let _one_at_a_time = lock(&self.recording);
        let mut state = lock(&self.state);
        *lock(&self.mention_work) = None;
        state.launch = launch;
        if self.phone
            && let Ok(root) = state.launch.space()
        {
            store::use_phone_side(root);
            // One it could not be given now is tried again the next time the space is opened.
            store::creation::start_phone_versions(root).noted("versions", "not-started");
        }
        state.library = library::Library::default();
        state.open = None;
        state.open_root = None;
        state.store = Store::default();
        state.to_move.clear();
    }

    /// What the app was launched on, with the works of the space.
    #[must_use]
    pub fn space_status(&self) -> SpaceStatus {
        let mut state = lock(&self.state);
        match state.launch.clone() {
            Launch::None => SpaceStatus::None,
            Launch::NotASpace { name, .. } => SpaceStatus::NotASpace { folder: name },
            Launch::Space(root) => self.library_status(&mut state, &root),
        }
    }

    /// Opens a work: its title, whether the space keeps versions, and its branches in tree order.
    ///
    /// A part that an interrupted save left under its aside name is put back first. What recovery
    /// cannot read or move is left as it is and never keeps the work from opening.
    ///
    /// # Errors
    /// When the app was not launched on a space, or the work is not there.
    pub fn open_work(&self, work_id: &str) -> Result<WorkView, EngineError> {
        self.open_work_and(work_id, |server, directory| {
            server.opening = Some((work_id.to_owned(), directory));
            Ok(())
        })
    }

    /// Opens a work as `open_work` does and, while nobody else can move the work served, lets `then` do with it what it is opened for.
    fn open_work_and(
        &self,
        work_id: &str,
        then: impl FnOnce(&mut WorkServer, store::Directory) -> Result<(), EngineError>,
    ) -> Result<WorkView, EngineError> {
        let mut server = lock(&self.server);
        // Hold the same lock as a save so recovery cannot pick up a file still being saved.
        let mut state = lock(&self.state);
        let work = state.work(work_id)?;
        let root = state.root()?.to_path_buf();
        if work != root.join(work_id) {
            return Err(EngineError::NotFound(work_id.to_owned()));
        }
        let directory = store::Directory::open(&work)?;
        let last_here = space::last_here(&work);
        let _files = store::review::lock_at(&directory)?;
        let State { launch, store, .. } = &mut *state;
        let keeps_versions = store.keeps_versions(launch.space()?);
        recover_work(store, work_id, &work, &directory);
        store::drop_space_second_names(&root);
        // Before the app reads any text, so that no change made since is taken for what it showed.
        self.watch_texts(&mut state, work_id, &directory, last_here);
        let view = self.work_view(work_id, &work, &directory, keeps_versions);
        let mentions = mentions::Work::new(work_id, directory.clone(), &self.root_types_for(&work));
        drop(_files);
        drop(state);
        then(&mut server, directory)?;
        *lock(&self.mention_work) = Some(mentions.clone());
        drop(server);
        mentions.refresh();
        if let Some(snapshot) = mentions.snapshot() {
            snapshot.rebuild(&root, &self.work_kit(&work));
        }
        Ok(view)
    }

    /// A work as it is opened: its title, the types its branches may have, its tree and its documents.
    fn work_view(
        &self,
        work_id: &str,
        work: &Path,
        directory: &store::Directory,
        keeps_versions: bool,
    ) -> WorkView {
        let summary = space::summary(work, &self.kit);
        let kit = self.work_kit(work);
        let nodes = tree::scan(work, &kit);
        WorkView {
            id: work_id.to_owned(),
            title: summary
                .as_ref()
                .map_or_else(|| work_id.to_owned(), |found| found.title.clone()),
            kit_name: summary.as_ref().and_then(|found| found.kit_name.clone()),
            readings: self.work_readings(work),
            story_time: crate::kit::story(&kit).is_some(),
            insert: crate::kit::work_insert_words(&kit, work),
            text_only: crate::kit::release_of(&kit, work).goes_out == GoesOut::Text,
            installments: crate::kit::release_of(&kit, work).installments,
            firm_statuses: firm_statuses(crate::kit::release_of(&kit, work).installments),
            types: crate::species_kit::offered(&kit, work, |id| {
                nodes.iter().any(|node| node.level.id == id)
            })
            .iter()
            .map(TypeInfo::from)
            .collect(),
            nodes: (0..nodes.len())
                .map(|index| branch_node(&nodes, index, &kit))
                .collect(),
            archived: archived_branches(directory, &kit),
            documents: outline_views::named_documents(work, &kit),
            keeps_versions,
        }
    }

    /// Starts serving a prepared work after the workspace has opened it.
    pub fn serve_work(&self, work_id: &str) {
        let mut server = lock(&self.server);
        let Some((id, work)) = server.opening.take_if(|(id, _)| id == work_id) else {
            return;
        };
        self.put_in_service(&mut server, id, work, false);
        #[cfg(all(debug_assertions, feature = "e2e-webdriver"))]
        {
            server.test_server = None;
            if std::env::var_os("VIVARIUM_DEBUG_MCP_AGENT").is_some() {
                server.test_server = server.vivarium.clone().and_then(ai::start);
                if let Some(running) = &server.test_server {
                    ai::test_agent::launch(running.address, &running.token);
                }
            }
        }
        drop(server);
        self.offer_left_over(work_id);
    }

    fn put_in_service(
        &self,
        server: &mut WorkServer,
        id: String,
        work: store::Directory,
        for_phone: bool,
    ) {
        drop(server.review.take());
        drop(server.chat.take());
        drop(server.close.take());
        drop(server.draft.take());
        server.work_id = Some(id.clone());
        server.for_phone = for_phone;
        server.vivarium = self.work_tools(id, work);
    }

    fn work_tools(&self, id: String, work: store::Directory) -> Option<ai::Vivarium> {
        if !work.is_current() {
            return None;
        }
        let state = Arc::downgrade(&self.state);
        let write = Arc::new(
            move |work: &store::Directory,
                  file: &Path,
                  proposals: &[comments::Proposal<'_>],
                  scope: Option<&ai::review::Scope>| {
                let state = state
                    .upgrade()
                    .ok_or_else(|| EngineError::Invalid("the engine is closing".to_owned()))?;
                let mut state = lock(&state);
                let _files = store::review::lock_at(work)?;
                let branch = file
                    .strip_prefix(work.path())
                    .map_err(std::io::Error::other)?;
                if !work.is_current() || scope.is_some_and(|scope| !scope.permits_write(branch)) {
                    return Err(EngineError::Invalid(
                        "the branch is outside the active review".to_owned(),
                    ));
                }
                comments::propose(&mut state.store, work, file, proposals)
            },
        );
        let kit = Arc::new(self.work_kit(work.path()).into_owned());
        let story = ai::StoryHost {
            voice_kind: self.voice_kind_for(work.path()).clone(),
            // A work that names no kit is read as the default one, as its tree is.
            root_types: crate::kit::of_work(work.path())
                .map_or(self.default_root_types(), |data| data.root_types.as_slice())
                .into(),
        };
        ai::Vivarium::new(id, work, kit, self.events.clone(), self.now.clone(), write)
            .map(|tools| tools.with_story(story))
    }

    /// Checks the author's own Claude Code session through the CLI.
    pub async fn claude_status(&self) -> ClaudeStatus {
        self.claude.run(None).await
    }

    /// Uses the CLI's official sign-in or sign-out. The browser and session belong to the CLI.
    pub async fn claude_auth(&self, sign_in: bool) -> ClaudeStatus {
        self.claude.run(Some(sign_in)).await
    }

    /// Stops waiting for a browser sign-in that the author cancelled.
    pub fn cancel_claude_auth(&self) {
        self.claude.cancel_auth(false);
    }

    /// Reads the Codex CLI's authentication mode, or starts its ChatGPT sign-in.
    pub async fn codex_connection(&self, login: bool) -> CodexStatus {
        self.claude.run_codex(login).await
    }

    /// Stops waiting for Codex's browser sign-in.
    pub fn cancel_codex_login(&self) {
        self.claude.cancel_auth(true);
    }

    /// The models Claude Code and Codex offer on this Mac, asked of each tool when first needed.
    pub async fn model_catalogue(&self) -> crate::ModelCatalogue {
        self.claude.model_catalogue().await
    }

    /// The connection of a tool is checked again: what it offers is asked again when next needed.
    pub fn forget_model_list(&self, tool: crate::Model) {
        self.claude.forget_models(tool);
    }

    /// Stops and reaps the current review process, if any.
    pub fn cancel_review(&self) {
        drop(lock(&self.server).review.take());
    }

    /// Opens Anthropic's own setup instructions in the default browser.
    ///
    /// # Errors
    /// When macOS cannot open the instructions.
    pub fn claude_setup(&self) -> Result<(), EngineError> {
        ai::claude::setup()?;
        Ok(())
    }

    fn start_agent(
        &self,
        work_id: String,
        branch_id: String,
        requests: Vec<AgentRequest>,
    ) -> Result<(), EngineError> {
        let mut server = lock(&self.server);
        // What she starts comes first: a preference run in progress steps aside and waits for it. It steps
        // aside before the state is held, which the run's own writer may be waiting for.
        server.yield_lessons();
        let mut state = lock(&self.state);
        let models = requests
            .iter()
            .map(|request| self.run_model(&state, &server, request.kind.task(), request.model))
            .collect::<Result<Vec<_>, _>>()?;
        let open = state
            .open
            .as_ref()
            .filter(|open| open.work_id == work_id && open.branch_id == branch_id);
        let open = open.ok_or_else(|| EngineError::NotFound(branch_id.clone()))?;
        self.validate_agent(&server, &work_id, &requests)?;
        requests
            .iter()
            .try_for_each(|request| check_revision(request.revision.as_deref(), &open.hash))?;
        let Some(vivarium) = server.vivarium.clone() else {
            // What follows a second reading that could not start takes the state for itself.
            drop(state);
            if let Some(first) = requests.first() {
                self.review_unavailable(work_id, branch_id, first);
            }
            return Ok(());
        };
        let targets = requests
            .into_iter()
            .map(|request| self.run_target(open, &vivarium, request))
            .collect::<Result<Vec<_>, _>>()?;
        let audit = state.store.review_integrity(vivarium.directory().clone());
        drop(state);
        let agents = models
            .into_iter()
            .map(|model| self.agent_for(model, vivarium.directory()));
        let runs = agents.zip(targets).collect();
        server.review = Some(ai::review::start(
            vivarium,
            self.events.clone(),
            runs,
            audit,
        )?);
        Ok(())
    }

    /// What one run reads and how, on the open part as it is now.
    fn run_target(
        &self,
        open: &Open,
        vivarium: &ai::Vivarium,
        request: AgentRequest,
    ) -> Result<ai::review::ReviewTarget, EngineError> {
        let resumed = request.resumed;
        let chosen = self.select_review_lenses(vivarium.directory().path(), &request.lenses)?;
        let whole = request.selection.is_none();
        let (work, branch) = (open.work_id.clone(), open.branch_id.clone());
        let mut target = open.review_target(work, branch, chosen, request.selection)?;
        shape_target(&mut target, (request.kind, resumed), &open.document);
        target.reading = request.reading;
        target.second_reading = request.second_reading;
        target.watch = request.watch;
        target.journal = Some(self.run_journal(&target, vivarium, &open.document, whole));
        Ok(target)
    }

    /// Tells the window a review cannot reach Vivarium's tools, so that the author can retry.
    fn review_unavailable(&self, work_id: String, branch_id: String, request: &AgentRequest) {
        if let Some(reading) = &request.second_reading {
            (reading.done)(ai::review::ReadingEnd {
                stage: crate::payload::ReviewStage::McpUnavailable,
                found: Vec::new(),
                reset_at: None,
            });
        }
        let progress = ReviewProgress {
            work_id,
            branch_id,
            stage: crate::payload::ReviewStage::McpUnavailable,
            comment_id: None,
            lens: request.lenses.first().cloned(),
            comments_by_lens: Vec::new(),
            reading: request.reading.clone(),
            provider: None,
            fallback: false,
            second_reading: request.second_reading.is_some(),
            same_model_reason: None,
            reset_at: None,
        };
        if let Some(watch) = &request.watch {
            watch(&progress);
        }
        let _ = self.events.send(EngineEvent::ReviewProgress(progress));
    }

    /// What writes a run's entry in the journal when it ends and, for a reading of a whole part, in the
    /// part's history.
    fn run_journal(
        &self,
        target: &ai::review::ReviewTarget,
        vivarium: &ai::Vivarium,
        document: &Document,
        whole: bool,
    ) -> ai::review::RunJournal {
        let journal = self.review_journal(target, vivarium.directory());
        match target.reading.clone().filter(|_| whole) {
            Some(reading) => self.reading_note(
                (vivarium.directory(), &target.branch_id),
                reading,
                readings::marks_of(document),
                journal,
            ),
            None => journal,
        }
    }

    fn validate_agent(
        &self,
        server: &WorkServer,
        work_id: &str,
        requests: &[AgentRequest],
    ) -> Result<(), EngineError> {
        let nothing =
            requests.is_empty() || requests.iter().any(|request| request.lenses.is_empty());
        if self.claude.stopping() || !server.can_start_run(work_id) || nothing {
            Err(EngineError::Invalid(
                "a review cannot start on this branch".to_owned(),
            ))
        } else {
            Ok(())
        }
    }

    /// The lenses the author can choose in this work: those of its kit, and the one that polishes the
    /// voice only while «Pulir mi voz» is on.
    fn work_review_lenses(&self, work: &Path) -> Vec<ReviewCriterion> {
        let Some(data) = crate::kit::of_work(work) else {
            return Vec::new();
        };
        let polish = work.parent().is_some_and(|space| {
            crate::voice::polish(space, &mut store::Store::default(), None).unwrap_or(false)
        });
        data.review_lenses
            .iter()
            .filter(|criterion| polish || !criterion.needs_polish)
            .cloned()
            .collect()
    }

    fn select_review_lenses(
        &self,
        work: &Path,
        ids: &[String],
    ) -> Result<Vec<ReviewCriterion>, EngineError> {
        let available = self.work_review_lenses(work);
        ids.iter()
            .enumerate()
            .map(|(index, id)| {
                available
                    .iter()
                    .find(|criterion| criterion.lens.id == *id)
                    .filter(|_| !ids[..index].contains(id))
                    .cloned()
                    .ok_or_else(|| {
                        EngineError::Invalid("invalid review lens for this work".to_owned())
                    })
            })
            .collect()
    }

    /// What opening a work offers to pick up: "Dónde estamos", and the branch whose file changed
    /// last. Nothing is written and nothing is opened.
    ///
    /// # Errors
    /// When the app was not launched on a space or the work is not there.
    pub fn resume(&self, work_id: &str) -> Result<Resume, EngineError> {
        let work = self.work(work_id)?;
        let kit = self.work_kit(&work);
        let nodes = tree::scan(&work, &kit);
        Ok(Resume {
            where_we_are: roots::where_we_are(&self.root()?, &work),
            follow: tree::last_changed(&work, &nodes, &kit).map(|(at, modified_at)| Follow {
                branch_id: nodes[at].id.clone(),
                level: TypeInfo::from(&nodes[at].level),
                label: nodes[at].label.clone(),
                reference: nodes[at].spoken(),
                modified_at,
            }),
        })
    }

    /// The work open in the main window, if one is: Settings starts its per-work sections there.
    #[must_use]
    pub fn open_work_id(&self) -> Option<String> {
        let server = lock(&self.server);
        server.work_id.clone().filter(|_| !server.for_phone)
    }

    /// Closes the work: nothing stays open. What was saved and is in no version yet goes into one first.
    pub fn close_work(&self) {
        let mut server = lock(&self.server);
        *server = WorkServer::default();
        self.claude.close_chats_except(None);
        self.version(Moment::Now);
        let mut state = lock(&self.state);
        state.open = None;
        state.open_root = None;
        *lock(&self.mention_work) = None;
        state.reported = None;
        state.outside = None;
        state.store.watch_texts(None);
        drop(state);
        drop(server);
        self.move_what_waited();
    }

    /// Stops the listener, drains its writes and records the last version before quitting.
    pub fn shutdown(&self) {
        self.sessions_end_at_quit();
        self.claude.stop();
        self.close_work();
        self.claude.wait();
    }

    /// Lists the work's roots and the types provided by its kit.
    ///
    /// # Errors
    /// When the work or its roots directory cannot be read.
    pub fn list_roots(&self, work_id: &str) -> Result<RootCatalogue, EngineError> {
        let work = self.work(work_id)?;
        let mut catalogue = roots::catalogue(&work, &self.root_types_for(&work))?;
        if let Some(kit) = crate::kit::of_work(&work).filter(|kit| !kit.proposes_templates) {
            crate::templates::offer_blank(&mut catalogue.types, &kit.root_types);
        }
        Ok(catalogue)
    }

    /// Opens a root, marking it read-only when its front matter is unreadable.
    ///
    /// # Errors
    /// When the file or work is missing or the path leaves the work.
    pub fn open_root(&self, work_id: &str, id: &str) -> Result<RootView, EngineError> {
        let mut state = lock(&self.state);
        let work = state.work(work_id)?;
        let root =
            roots::OpenRoot::read(&work, id)?.or_good(|id, now| state.good_text(work_id, id, now));
        let view = root.view(&self.root_types_for(&work));
        state.open_root = Some(root);
        Ok(view)
    }

    /// Creates a draft from a kit template and opens it.
    ///
    /// # Errors
    /// When the type is absent from the work's kit, or the new file cannot be created.
    pub fn create_root(
        &self,
        work_id: &str,
        type_id: &str,
        name: &str,
        date: &str,
        group: Option<&str>,
    ) -> Result<RootView, EngineError> {
        let mut state = lock(&self.state);
        let work = state.work(work_id)?;
        let _files = store::review::lock(&work)?;
        let kind = self.root_type(&work, type_id)?;
        let root = roots::create(&mut state.store, &work, &kind, group, name, date)?;
        let view = root.view(&self.root_types_for(&work));
        state.open_root = Some(root);
        drop(_files);
        drop(state);
        self.refresh_mentions(&work, work_id);
        Ok(view)
    }

    /// Saves the edits to the open root, if they still apply to the on-disk revision.
    ///
    /// # Errors
    /// When the root is read-only, has changed outside the app or the store cannot write it.
    pub fn save_root(
        &self,
        work_id: &str,
        id: &str,
        base: &str,
        changes: RootEdits,
    ) -> Result<RootView, EngineError> {
        let _recording = lock(&self.recording);
        let mut state = lock(&self.state);
        let work = state.work(work_id)?;
        let _files = store::review::lock(&work)?;
        let space = state.root()?.to_path_buf();
        if let Some(root) = state
            .open_root
            .as_mut()
            .filter(|root| root.matches(&work, id))
        {
            root.convert_on_save =
                changes.says_something() && self.may_convert(&space, &work, root);
        }
        if state
            .open_root
            .as_ref()
            .is_some_and(roots::OpenRoot::converts)
        {
            self.give_templates(&mut state.store, &space, &work);
        }
        let State {
            open_root, store, ..
        } = &mut *state;
        let root = open_root
            .as_mut()
            .filter(|root| root.matches(&work, id))
            .ok_or_else(|| EngineError::Invalid("the root is not the open one".to_owned()))?;
        let confirmed = (changes.confirm == Some(true)).then(|| self.today());
        let types = &self.root_types_for(&work);
        let view = root.save(store, types, base, changes, confirmed.as_deref())?;
        drop(_files);
        drop(state);
        self.refresh_mentions(&work, work_id);
        Ok(view)
    }

    /// Changes only the selected root's title and name history.
    ///
    /// # Errors
    /// If the root no longer holds the selected revision or its header cannot be edited safely.
    pub fn rename_root(
        &self,
        work_id: &str,
        id: &str,
        base: &str,
        name: &str,
    ) -> Result<RootView, EngineError> {
        let mut state = lock(&self.state);
        let work = state.work(work_id)?;
        let _files = store::review::lock(&work)?;
        let mut root = match &state.open_root {
            Some(open) if open.matches(&work, id) => open.clone(),
            _ => roots::OpenRoot::read(&work, id)?,
        };
        if !root.matches(&work, id) {
            return Err(EngineError::ExternalEditConflict);
        }
        let view = root.rename(&mut state.store, &self.root_types_for(&work), base, name)?;
        state.open_root = Some(root);
        drop(_files);
        drop(state);
        self.refresh_mentions(&work, work_id);
        Ok(view)
    }

    /// Makes a named folder within the selected type.
    ///
    /// # Errors
    /// If the type or name is invalid or the directory cannot be created.
    pub fn create_root_group(
        &self,
        work_id: &str,
        type_id: &str,
        name: &str,
    ) -> Result<(), EngineError> {
        let mut state = lock(&self.state);
        let path = state.work(work_id)?;
        let work = store::Directory::open(&path)?;
        let _files = store::review::lock_at(&work)?;
        roots::create_group(
            &mut state.store,
            &work,
            &self.root_type(&path, type_id)?,
            name,
        )
    }

    /// Saves the selected order of roots sharing one folder and type.
    ///
    /// # Errors
    /// If the sibling set has changed or any of its metadata cannot be edited safely.
    pub fn reorder_roots(
        &self,
        work_id: &str,
        order: &[(String, String)],
    ) -> Result<Vec<RootSummary>, EngineError> {
        let mut state = lock(&self.state);
        let path = state.work(work_id)?;
        let work = store::Directory::open(&path)?;
        let _files = store::review::lock_at(&work)?;
        let State {
            store, open_root, ..
        } = &mut *state;
        roots::reorder(
            store,
            &work,
            &self.root_types_for(&path),
            open_root.as_mut(),
            order,
        )
    }

    /// Moves a root to a folder of its type and leaves an OKF redirect.
    ///
    /// # Errors
    /// If the revisions, type or target do not match, or the move cannot be saved.
    pub fn move_root_to_group(
        &self,
        work_id: &str,
        type_id: &str,
        root_id: &str,
        group_id: &str,
        base: &str,
    ) -> Result<RootView, EngineError> {
        let mut state = lock(&self.state);
        let path = state.work(work_id)?;
        let work = store::Directory::open(&path)?;
        let _files = store::review::lock_at(&work)?;
        state.store.recover_root_move(&work).map_err(refused)?;
        let root = roots::move_to_group(
            &mut state.store,
            &work,
            &self.root_type(&path, type_id)?,
            root_id,
            group_id,
            base,
        )?;
        let view = root.view(&self.root_types_for(&path));
        if state
            .open_root
            .as_ref()
            .is_some_and(|open| open.matches(&path, root_id))
        {
            state.open_root = Some(root);
        }
        drop(_files);
        drop(state);
        self.refresh_mentions(&path, work_id);
        Ok(view)
    }

    fn root_type(&self, work: &Path, type_id: &str) -> Result<RootType, EngineError> {
        self.root_types_for(work)
            .iter()
            .find(|kind| kind.id == type_id)
            .cloned()
            // Every work has the blank root, whatever its kit gives it.
            .or_else(|| (type_id == crate::templates::BLANK).then(crate::templates::blank_type))
            .ok_or_else(|| EngineError::Invalid("unknown root type".to_owned()))
    }

    /// The kinds of root the work's kit gives it: none for a work that names no kit Vivarium knows.
    fn root_types_for(&self, work: &Path) -> Cow<'static, [RootType]> {
        let kit = crate::kit::of_work(work).map_or(&[][..], |data| data.root_types.as_slice());
        crate::templates::root_types(work, kit)
    }

    /// The kinds of root of the kit a folder that is no work yet is read with.
    pub(crate) fn default_root_types(&self) -> &'static [RootType] {
        crate::kit::registry()
            .first()
            .map_or(&[], |data| data.root_types.as_slice())
    }

    /// The kit a work is of: the one its `index.md` names, or the default for a work that names none.
    pub(crate) fn kit_for(&self, work: &Path) -> &Kit {
        crate::kit::of_work(work).map_or(&self.kit, |data| &data.kit)
    }

    /// The kit as the work uses it: its form's preset and the types the work added.
    pub(crate) fn work_kit(&self, work: &Path) -> std::borrow::Cow<'_, Kit> {
        for_work(self.kit_for(work), work)
    }

    /// The kind of writing the work's voice is kept for in the author space.
    pub(crate) fn voice_kind_for(&self, work: &Path) -> &VoiceKind {
        crate::kit::of_work(work).map_or(&self.voice_kind, |data| &data.voice)
    }

    /// Opens a branch: reads its file, splits it into blocks and starts watching it.
    ///
    /// # Errors
    /// When the work or the branch is not there, or the file is not text.
    pub fn open_branch(&self, work_id: &str, branch_id: &str) -> Result<BranchView, EngineError> {
        let mut state = lock(&self.state);
        self.open_branch_in(&mut state, work_id, branch_id, false)
    }

    fn open_branch_in(
        &self,
        state: &mut State,
        work_id: &str,
        branch_id: &str,
        for_phone: bool,
    ) -> Result<BranchView, EngineError> {
        let work = state.work(work_id)?;
        let _files = store::review::lock(&work)?;
        let good = |now: &[u8]| state.good_text(work_id, branch_id, now);
        let (mut view, mut open) =
            self.read_branch(&work, (work_id, branch_id), state.open.as_ref(), good)?;
        if let Some(old) = state
            .open
            .as_mut()
            .filter(|old| old.path == open.path && old.hash == open.hash)
        {
            open.comment_undo = std::mem::take(&mut old.comment_undo);
            open.comment_checkpoint = old.comment_checkpoint.take();
        }
        view.comments = open.review_cards(&mut state.store, &work).ok();
        open.for_phone = for_phone;
        state.open = Some(open);
        state.reported = None;
        Ok(view)
    }

    /// Reads a branch as the file holds it now without making it the open one: what a file that
    /// changed outside Vivarium says, while the author's own version is still waiting.
    ///
    /// # Errors
    /// When the work or the branch is not there, or the file is not text.
    pub fn peek_branch(&self, work_id: &str, branch_id: &str) -> Result<BranchView, EngineError> {
        let work = self.work(work_id)?;
        let good = |now: &[u8]| self.good_text(work_id, branch_id, now);
        let (mut view, open) = self.read_branch(&work, (work_id, branch_id), None, good)?;
        view.comments = Review::read(&work, &open.path, &open.hash)
            .ok()
            .map(|review| review.cards(&open.document));
        Ok(view)
    }

    /// Reads the review cards against the saved editor revision without writing review metadata.
    ///
    /// # Errors
    /// If this branch or revision is no longer current, or its review cannot be read.
    pub fn branch_comments(
        &self,
        work_id: &str,
        branch_id: &str,
        revision: &str,
    ) -> Result<Vec<comments::CommentCard>, EngineError> {
        let state = lock(&self.state);
        let work = state.work(work_id)?;
        let _files = store::review::lock(&work)?;
        let open = state
            .open
            .as_ref()
            .filter(|open| {
                open.work_id == work_id && open.branch_id == branch_id && open.hash == revision
            })
            .ok_or(EngineError::StaleComment)?;
        open.read_revision(revision)?;
        Ok(Review::read(&work, &open.path, revision)?.cards(&open.document))
    }

    /// Saves what the editor holds for the open branch.
    ///
    /// The text is written only over the editor's revision, or the outside revision the author
    /// chose to replace with their own version. Nothing is written when the file holds anything else.
    ///
    /// # Errors
    /// When the file changed outside (nothing is written), when the folder does not let the file be
    /// written (nothing is written), or when the branch is not the open one.
    pub fn save_branch(
        &self,
        work_id: &str,
        branch_id: &str,
        edits: Vec<BlockEdit>,
        base: &str,
        keep_mine: bool,
        review: Option<CommentEditState>,
    ) -> Result<SaveReceipt, EngineError> {
        let mut state = lock(&self.state);
        let work = state.work(work_id)?;
        let files = store::review::lock(&work)?;
        let State {
            open,
            reported,
            store,
            ..
        } = &mut *state;
        let open = open
            .as_mut()
            .filter(|open| open.work_id == work_id && open.branch_id == branch_id)
            .ok_or_else(|| EngineError::Invalid("the branch is not the open one".to_owned()))?;
        let held = held_under(open, base, keep_mine)?;
        let on_disk = open.read_revision(base)?;
        open.save_edits(store, &work, edits, base, on_disk, review)?;
        *reported = None;
        let approved = self.after_redoing(&mut state, &work, &held);
        let receipt = saved(&state)?;
        drop(files);
        drop(state);
        Ok(if approved {
            self.settled(receipt, work_id, branch_id)
        } else {
            receipt
        })
    }

    /// How many words the open branch's prose holds, as saved: the front matter does not count.
    ///
    /// # Errors
    /// When the branch is not the open one.
    pub fn part_words(&self, work_id: &str, branch_id: &str) -> Result<u32, EngineError> {
        let state = lock(&self.state);
        let open = state
            .open
            .as_ref()
            .filter(|open| open.work_id == work_id && open.branch_id == branch_id)
            .ok_or_else(|| EngineError::Invalid("the branch is not the open one".to_owned()))?;
        Ok(vivarium_core::word_count(open.document.body()))
    }

    /// How many words the saved text of a branch holds, read from its file without making it the open one: what tells a part that
    /// is written from one that is still to be written.
    ///
    /// # Errors
    /// When the work or the branch is not there.
    pub fn saved_words(&self, work_id: &str, branch_id: &str) -> Result<u32, EngineError> {
        let markdown = self.document_markdown(work_id, branch_id)?;
        Ok(vivarium_core::word_count(
            vivarium_core::split(&markdown).body,
        ))
    }

    /// Keeps a note or resolves an open review comment on the saved branch.
    ///
    /// # Errors
    /// If the branch changed, the comment is stale, or its files cannot be written.
    pub fn comment_action(
        &self,
        work_id: &str,
        branch_id: &str,
        revision: &str,
        action: CommentAction,
        date: &str,
        at: &str,
    ) -> Result<CommentReceipt, EngineError> {
        let mut state = lock(&self.state);
        let work = state.work(work_id)?;
        let _files = store::review::lock(&work)?;
        let State {
            open,
            reported,
            store,
            ..
        } = &mut *state;
        let open = open
            .as_mut()
            .filter(|open| open.work_id == work_id && open.branch_id == branch_id)
            .ok_or(EngineError::StaleComment)?;
        if open.hash != revision {
            return Err(EngineError::StaleComment);
        }
        open.read_revision(revision)?;
        let mut review = Review::read(&work, &open.path, revision)?;
        review.recover(store, &work, branch_id, revision)?;
        let asked = self.card_asked(&action, &review);
        let (blocks, recorded) = open.review_action(store, &work, &mut review, action, date, at)?;
        let receipt = CommentReceipt {
            revision: open.hash.clone(),
            reading_minutes: blocks.as_ref().map(|_| reading_minutes(&open.document)),
            cards: review.cards(&open.document),
            blocks,
            recorded,
        };
        *reported = None;
        drop(state);
        self.keep_card(asked, format!("{work_id}/{branch_id}"), date, &review);
        Ok(receipt)
    }

    /// The author is typing: the pause that groups her saved text into a version counts from now.
    /// The editor sends this lightly, a few times a minute at most, while she keeps typing.
    pub fn still_typing(&self) {
        lock(&self.state).store.typing();
    }

    fn left_out(&self) -> bool {
        lock(&self.state).store.left_out()
    }

    /// What the Versions tab lists for a branch: when its file last changed, and the versions that
    /// changed it, newest first. Nothing is written.
    ///
    /// # Errors
    /// When the app was not launched on a space, the branch is not there, or the space's repository
    /// cannot be read.
    pub fn branch_versions(
        &self,
        work_id: &str,
        branch_id: &str,
    ) -> Result<VersionList, EngineError> {
        // One that is gone has its history all the same: what she eliminated is still there to open.
        let (file, gone) = match self.branch_file(work_id, branch_id) {
            Ok(file) => (file, None),
            Err(missing) => (self.gone_branch(work_id, branch_id)?, Some(missing)),
        };
        let root = self.root()?;
        let listed = store::list(&root, &file).ok_or_else(|| {
            EngineError::Io("the versions of the branch could not be read".to_owned())
        })?;
        let modified_at = match gone {
            None => Stamp::of(&file)?.seconds(),
            Some(missing) => listed.first().ok_or(missing)?.at,
        };
        Ok(VersionList {
            modified_at,
            versions: listed
                .into_iter()
                .map(|version| VersionInfo {
                    id: version.id,
                    at: version.at,
                    subject: version.subject,
                    automatic: version.automatic,
                })
                .collect(),
            left_out: self.left_out(),
        })
    }

    /// A version of a branch as the editor's blocks show its prose: what reading a version shows.
    /// Nothing is written.
    ///
    /// # Errors
    /// When the app was not launched on a space, the branch is not there, or no version of the
    /// branch has that identifier.
    pub fn version_text(
        &self,
        work_id: &str,
        branch_id: &str,
        version_id: &str,
    ) -> Result<VersionText, EngineError> {
        let file = self.branch_file(work_id, branch_id)?;
        let root = self.root()?;
        let bytes = store::bytes_of(&root, version_id, &file)
            .ok_or_else(|| EngineError::NotFound(version_id.to_owned()))?;
        let source = String::from_utf8(bytes)
            .map_err(|_| EngineError::Invalid("the version is not UTF-8 text".to_owned()))?;
        let verse = tree::is_verse(&self.work(work_id)?, branch_id);
        let document = Document::parse_as(source, verse);
        Ok(VersionText {
            id: version_id.to_owned(),
            blocks: document
                .blocks()
                .iter()
                .map(|block| block_view(&document, block))
                .collect(),
        })
    }

    /// Records now a version of what the store saved and no version holds yet: the app is quitting.
    pub fn record_version(&self) {
        self.version(Moment::Now);
    }

    /// Puts a version's exact bytes back into the open branch's file and records the result as a new
    /// version. No version is replaced and none is lost: what was saved and is in no version yet is
    /// recorded first. The bytes are written only over the bytes the editor was based on, so a change
    /// made outside is never written over without the author choosing.
    ///
    /// # Errors
    /// When the file changed outside, when the branch is not the open one, when no version of the
    /// branch has that identifier, or when what was saved and is in no version yet could not be put
    /// into one first. Nothing is written then.
    pub fn restore_version(
        &self,
        work_id: &str,
        branch_id: &str,
        version_id: &str,
    ) -> Result<BranchView, EngineError> {
        // Nothing else is recorded from here to the new version, so what the author last saved is
        // never left out of every version by the file changing under it.
        let _one_at_a_time = lock(&self.recording);
        let file = self.branch_file(work_id, branch_id)?;
        let bytes = store::bytes_of(&self.root()?, version_id, &file)
            .ok_or_else(|| EngineError::NotFound(version_id.to_owned()))?;
        let source = String::from_utf8(bytes)
            .map_err(|_| EngineError::Invalid("the version is not UTF-8 text".to_owned()))?;
        if tree::document_kind(branch_id).is_none()
            && branch_info(split(&source).front, self.kit_for(&self.work(work_id)?)).is_none()
        {
            return Err(EngineError::Invalid(
                "the version does not contain a branch".to_owned(),
            ));
        }
        self.record_waiting()?;
        let result = self.write_back(work_id, branch_id, source);
        let _ = self.events.send(EngineEvent::VersionsChanged);
        result
    }

    /// Records now what was saved and is in no version yet, before a version is put back. Whoever calls
    /// this holds the lock that keeps recordings one at a time.
    fn record_waiting(&self) -> Result<(), EngineError> {
        let due = lock(&self.state).due(Moment::Now);
        if let Some((root, files, expected)) = due
            && keep(&self.state, &self.events, &root, &files, expected) == Outcome::Failed
        {
            return Err(EngineError::SaveFailed(
                "the text that is in no version yet could not be put in one".to_owned(),
            ));
        }
        Ok(())
    }

    /// Puts a part's saved text on the clipboard, ready to publish, whether it is open or not, and records it.
    ///
    /// # Errors
    /// When the part is not there or is not text, or the clipboard does not take it.
    pub fn copy_part(
        &self,
        work_id: &str,
        branch_id: &str,
        date: &str,
        write_clipboard: impl FnOnce(&str, &str) -> Result<(), EngineError>,
    ) -> Result<CopyReceipt, EngineError> {
        let mut state = lock(&self.state);
        let work = state.work(work_id)?;
        let _files = store::review::lock(&work)?;
        let path = tree::resolve(&work, branch_id)
            .ok_or_else(|| EngineError::NotFound(branch_id.to_owned()))?;
        let source = String::from_utf8(fs::read(path)?)
            .map_err(|_| EngineError::Invalid("the branch is not UTF-8 text".to_owned()))?;
        let release = crate::kit::release_of(&self.work_kit(&work), &work);
        let copy = Document::parse(source).publishing_copy_of(release.goes_out);
        write_clipboard(&copy.plain, &copy.html)?;
        let decision = Decision {
            date,
            branch: branch_id,
            action: Action::Copy,
        };
        let recorded = state.store.append_decision(&work, &decision).is_ok();
        Ok(CopyReceipt {
            minutes: u32::try_from(copy.minutes).unwrap_or(u32::MAX),
            recorded,
            left: left_out(copy.left),
            in_files: copy.in_files,
        })
    }

    /// Copies the saved, open branch to the clipboard and records the successful copy.
    ///
    /// # Errors
    /// If this branch is no longer open, the on-disk bytes have changed, or the clipboard write fails.
    pub fn copy_for_publishing(
        &self,
        work_id: &str,
        branch_id: &str,
        revision: &str,
        date: &str,
        write_clipboard: impl FnOnce(&str, &str) -> Result<(), EngineError>,
    ) -> Result<CopyReceipt, EngineError> {
        let mut state = lock(&self.state);
        let work = state.work(work_id)?;
        let _files = store::review::lock(&work)?;
        let open = state
            .open
            .as_ref()
            .filter(|open| open.work_id == work_id && open.branch_id == branch_id)
            .ok_or_else(|| EngineError::Invalid("the branch is not the open one".to_owned()))?;
        if !open.publishable {
            return Err(EngineError::Invalid(
                "the branch is not publishable".to_owned(),
            ));
        }
        if open.hash != revision {
            return Err(EngineError::ExternalEditConflict);
        }
        let bytes = open.read_revision(revision)?;
        let source = String::from_utf8(bytes)
            .map_err(|_| EngineError::Invalid("the branch is not UTF-8 text".to_owned()))?;
        let release = crate::kit::release_of(&self.work_kit(&work), &work);
        let copy = Document::parse(source).publishing_copy_of(release.goes_out);
        write_clipboard(&copy.plain, &copy.html)?;
        let recorded = state
            .store
            .append_decision(
                &work,
                &Decision {
                    date,
                    branch: branch_id,
                    action: Action::Copy,
                },
            )
            .is_ok();
        Ok(CopyReceipt {
            minutes: u32::try_from(copy.minutes).unwrap_or(u32::MAX),
            recorded,
            left: left_out(copy.left),
            in_files: copy.in_files,
        })
    }

    /// Checks the saved text of the open branch against the typographic norms, with no model and no
    /// network, and reads its craft. Nothing is written or noted: it is what the panel shows «Al momento»
    /// and what it keeps up with as the author types.
    ///
    /// # Errors
    /// When the branch is not the open one or its saved text cannot be read.
    pub fn norm_now(&self, work_id: &str, branch_id: &str) -> Result<NormReport, EngineError> {
        let (disabled, tracked) = (self.norm_disabled()?, self.crutch_words(None)?);
        let state = lock(&self.state);
        let open = state
            .open
            .as_ref()
            .filter(|open| open.work_id == work_id && open.branch_id == branch_id)
            .ok_or_else(|| EngineError::Invalid("the branch is not the open one".to_owned()))?;
        saved_norm_report(open, &disabled, &tracked)
    }

    /// Checks as `norm_now` does and adds one dated entry to the work's decision log with the count of
    /// slips it found, a clean result included; no AI reading has run.
    ///
    /// # Errors
    /// When the branch is not the open one or its saved text cannot be read.
    pub fn check_norm(
        &self,
        work_id: &str,
        branch_id: &str,
        date: &str,
    ) -> Result<NormReport, EngineError> {
        let mut report = self.norm_now(work_id, branch_id)?;
        let mut state = lock(&self.state);
        let work = state.work(work_id)?;
        // The check matters more than its record, as a copy does. A decision log that cannot take the
        // entry leaves the check as it is: the author still sees the slips, and is told it was not noted.
        report.recorded = store::review::lock(&work).is_ok_and(|_files| {
            state
                .store
                .append_decision(
                    &work,
                    &Decision {
                        date,
                        branch: branch_id,
                        action: Action::Check {
                            norm_warnings: report.slips.len(),
                            consistency: false,
                        },
                    },
                )
                .is_ok()
        });
        drop(state);
        if report.recorded {
            self.keep_record(PhoneRecord::Check {
                path: format!("{work_id}/{branch_id}"),
                date: date.to_owned(),
                warnings: u32::try_from(report.slips.len()).unwrap_or(u32::MAX),
            });
        }
        Ok(report)
    }

    /// Fixes every norm slip of the open branch in one change, splicing only the slips' bytes, and
    /// only over the bytes the check read. With `only`, some slips of the check as they were given, it fixes
    /// those alone, each found by its block, kind, marked range and replacements; when one is no longer among
    /// the slips (a rule was turned off since) nothing is written. Nothing is written when the file holds anything else.
    ///
    /// # Errors
    /// When the branch is not the open one, or the file changed since the check (nothing is written).
    pub fn fix_norm(
        &self,
        work_id: &str,
        branch_id: &str,
        base: &str,
        placements: Option<Vec<CommentPlacement>>,
        only: Option<&[NormSlip]>,
    ) -> Result<SaveReceipt, EngineError> {
        let disabled = self.norm_disabled()?;
        let mut state = lock(&self.state);
        let work = state.work(work_id)?;
        let _files = store::review::lock(&work)?;
        let State {
            open,
            reported,
            store,
            ..
        } = &mut *state;
        let open = open
            .as_mut()
            .filter(|open| open.work_id == work_id && open.branch_id == branch_id)
            .ok_or_else(|| EngineError::Invalid("the branch is not the open one".to_owned()))?;
        if open.hash != base {
            return Err(EngineError::ExternalEditConflict);
        }
        open.read_revision(base)?;
        let revision = open.apply_norm_fix(store, &work, base, placements, (&disabled, only))?;
        *reported = None;
        Ok(SaveReceipt {
            revision,
            reading_minutes: reading_minutes(&open.document),
            status: None,
        })
    }

    /// What the «Añadir rama» menu offers around `around`, nearest first.
    ///
    /// # Errors
    /// When the work is not there.
    pub fn add_options(
        &self,
        work_id: &str,
        around: Option<&str>,
    ) -> Result<Vec<AddOption>, EngineError> {
        let work = self.work(work_id)?;
        let kit = self.work_kit(&work);
        let nodes = tree::scan(&work, &kit);
        Ok(tree::add_options(&nodes, around, &kit))
    }

    /// Adds an empty branch of type `type_id` (or of none) inside the branch `parent_id`, or at the top
    /// of the work when there is none. A parent that is a file becomes a folder. Its file waits for the
    /// next version with the rest of what is saved.
    ///
    /// # Errors
    /// When the work or the parent is not there, or the file cannot be created.
    pub fn add_branch(
        &self,
        work_id: &str,
        parent_id: Option<&str>,
        type_id: Option<&str>,
    ) -> Result<AddedBranch, EngineError> {
        let mut state = lock(&self.state);
        let work = state.work(work_id)?;
        let _files = store::review::lock(&work)?;
        let kit = self.work_kit(&work);
        let nodes = tree::scan(&work, &kit);
        let (id, parent) =
            tree::add_branch(&mut state.store, &work, &nodes, parent_id, type_id, &kit)?;
        Ok(AddedBranch { id, parent })
    }

    /// Records what waits for a version when `moment` has come.
    fn version(&self, moment: Moment) -> Outcome {
        record_when_due(&self.state, &self.recording, &self.events, moment)
    }

    /// Ends the pause without typing and records what waited for it. The engine's own round looks for a pause that is over at any
    /// time: the lock of the recordings is held from before the pause ends, so that round never takes what the test records.
    #[cfg(test)]
    fn version_once_paused(&self) -> Outcome {
        let _one_at_a_time = lock(&self.recording);
        lock(&self.state).store.finish_pause();
        record_due(&self.state, &self.events, Moment::AfterPause)
    }

    /// Writes the version's bytes over the open branch's file, only over the bytes the editor was
    /// based on. Builds the view from the same bytes before they are written.
    fn write_back(
        &self,
        work_id: &str,
        branch_id: &str,
        source: String,
    ) -> Result<BranchView, EngineError> {
        let mut state = lock(&self.state);
        let work = state.work(work_id)?;
        let _files = store::review::lock(&work)?;
        let State {
            open,
            launch,
            reported,
            store,
            ..
        } = &mut *state;
        let root = launch.space()?;
        let open = open
            .as_mut()
            .filter(|open| open.work_id == work_id && open.branch_id == branch_id)
            .ok_or_else(|| EngineError::Invalid("the branch is not the open one".to_owned()))?;
        let document = open.document.reread(source);
        let kit = self.work_kit(&work);
        let nodes = tree::scan_with_source(&work, &kit, &work.join(branch_id), document.source());
        let index = nodes
            .iter()
            .position(|node| node.id == branch_id)
            .ok_or_else(|| EngineError::NotFound(branch_id.to_owned()))?;
        let current = open.read_revision(&open.hash)?;
        open.recover_review(store, &work)?;
        let snapshot = SavedFile::new(&open.path, current);
        let bytes = document.source().as_bytes();
        let revision = store::hash(bytes);
        let stamp = store::recover(root, snapshot, bytes.to_vec()).map_err(refused)?;
        open.publishable = kit.is_publishable(&nodes[index].level.id);
        let mut view = branch_view(&nodes, index, &document, revision, stamp, open.publishable);
        open.hash = view.revision.clone();
        open.stamp = stamp;
        open.document = Arc::new(document);
        open.comment_undo.clear();
        open.comment_checkpoint = None;
        view.comments = open.review_cards(store, &work).ok();
        *reported = None;
        Ok(view)
    }

    fn read_branch(
        &self,
        work: &Path,
        (work_id, branch_id): (&str, &str),
        previous: Option<&Open>,
        good: impl Fn(&[u8]) -> Option<Vec<u8>>,
    ) -> Result<(BranchView, Open), EngineError> {
        let kit = self.work_kit(work);
        let nodes = tree::scan(work, &kit);
        let index = nodes.iter().position(|node| node.id == branch_id);
        if index.is_none() && !tree::opens_apart_from_the_tree(branch_id) {
            return Err(EngineError::NotFound(branch_id.to_owned()));
        }
        let path = tree::resolve(work, branch_id)
            .ok_or_else(|| EngineError::NotFound(branch_id.to_owned()))?;
        let bytes = fs::read(&path)?;
        let source = String::from_utf8(good(&bytes).unwrap_or(bytes))
            .map_err(|_| EngineError::Invalid("the file is not UTF-8 text".to_owned()))?;
        let stamp = Stamp::of(&path)?;
        let revision = store::hash(source.as_bytes());
        // A watcher reload of bytes the editor already has must keep the block ids from its saves.
        let document = previous
            .filter(|open| open.path == path && open.hash == revision)
            .map_or_else(
                || {
                    let verse = index.is_some_and(|index| nodes[index].level.verse);
                    Arc::new(Document::parse_as(source, verse))
                },
                |open| open.document.clone(),
            );
        let publishable = index.is_some_and(|index| kit.is_publishable(&nodes[index].level.id));
        let approved_from = previous
            .filter(|open| open.path == path)
            .and_then(|open| open.approved_from.clone());
        let held = held_unlock(previous, &path);
        let mut view = match index {
            Some(index) => branch_view(&nodes, index, &document, revision, stamp, publishable),
            None => other_view(&nodes, branch_id, &document, revision, stamp),
        };
        view.locked &= held.is_none();
        let open = Open {
            work_id: work_id.to_owned(),
            branch_id: branch_id.to_owned(),
            path,
            document,
            hash: view.revision.clone(),
            stamp,
            publishable,
            unlocked: held.is_some(),
            redone_from: held.and_then(|open| open.redone_from.clone()),
            approved_from,
            for_phone: false,
            comment_undo: BTreeMap::new(),
            comment_checkpoint: None,
        };
        Ok((view, open))
    }

    /// The file of a branch, which must be one of the work.
    fn branch_file(&self, work_id: &str, branch_id: &str) -> Result<PathBuf, EngineError> {
        tree::resolve(&self.work(work_id)?, branch_id)
            .ok_or_else(|| EngineError::NotFound(branch_id.to_owned()))
    }

    /// Where the text of a branch that is not there was: inside its work's branches and nowhere else.
    fn gone_branch(&self, work_id: &str, branch_id: &str) -> Result<PathBuf, EngineError> {
        let relative = Path::new(branch_id);
        let plain = relative
            .components()
            .all(|part| matches!(part, std::path::Component::Normal(_)));
        let branch = plain && relative.starts_with("branches") && branch_id.ends_with(".md");
        let work = self.work(work_id)?;
        if !branch {
            return Err(EngineError::NotFound(branch_id.to_owned()));
        }
        Ok(work.join(relative))
    }

    fn root(&self) -> Result<PathBuf, EngineError> {
        lock(&self.state).root().map(Path::to_path_buf)
    }

    fn work(&self, work_id: &str) -> Result<PathBuf, EngineError> {
        lock(&self.state).work(work_id)
    }

    /// Reads or updates the author space dictionary and spelling preference.
    pub fn spelling_settings(
        &self,
        edit: Option<SpellingEdit>,
    ) -> Result<SpellingSettings, EngineError> {
        let mut state = lock(&self.state);
        let root = state.root()?.to_path_buf();
        let edited = edit.is_some();
        let settings = language::settings(&root, &mut state.store, edit)?;
        if edited {
            let _ = self.events.send(EngineEvent::SpellingSettingsChanged);
        }
        Ok(settings)
    }

    /// Loads the accepted words before invoking the native checker: the space's, with the work's own root names and ignored
    /// words when a work is given. A text outside every work (the practice guide opened from the library) has the space's words only.
    pub fn spelling_context(&self, work_id: Option<&str>) -> Result<SpellingContext, EngineError> {
        let settings = self.spelling_settings(None)?;
        let Some(work_id) = work_id else {
            let names = Arc::new(crate::roots::RootNames::from_roots(Vec::new()));
            return Ok(SpellingContext::new(
                settings,
                names,
                &crate::IgnoredWords::default(),
            ));
        };
        let work = self.work(work_id)?;
        Ok(SpellingContext::new(
            settings,
            self.root_names(&work)?,
            &language::ignored(&work)?,
        ))
    }

    /// Reads the space's Listen preferences, or changes them through the store.
    pub fn listen_settings(
        &self,
        next: Option<ListenSettings>,
    ) -> Result<ListenSettings, EngineError> {
        let mut state = lock(&self.state);
        let root = state.root()?.to_path_buf();
        listen::settings(&root, &mut state.store, next)
    }

    /// Reads the appearance the space is shown in, or changes it through the store. A change is
    /// announced to every window, which takes it at once.
    ///
    /// # Errors
    /// When the app was not launched on a space, or the space's settings cannot be read or written.
    pub fn appearance(&self, next: Option<Appearance>) -> Result<Appearance, EngineError> {
        let mut state = lock(&self.state);
        let root = state.root()?.to_path_buf();
        let appearance = space::appearance(&root, &mut state.store, next)?;
        if next.is_some() {
            let _ = self.events.send(EngineEvent::AppearanceChanged(appearance));
        }
        Ok(appearance)
    }

    /// Sets the planned delivery date of the open branch, or clears it when `planned` is `None`:
    /// the branch's front matter holds the day as `YYYY-MM-DD`, and no other byte changes.
    ///
    /// # Errors
    /// When the branch is not the open one, when its file changed outside since it was read (nothing
    /// is written), when the date is not a day, or when the folder does not let the file be written
    /// (nothing is written).
    pub fn set_branch_planned(
        &self,
        work_id: &str,
        branch_id: &str,
        planned: Option<&str>,
        base: &str,
    ) -> Result<PlannedReceipt, EngineError> {
        let mut state = lock(&self.state);
        let work = state.work(work_id)?;
        let _files = store::review::lock(&work)?;
        let State {
            open,
            reported,
            store,
            ..
        } = &mut *state;
        let open = open
            .as_mut()
            .filter(|open| {
                open.work_id == work_id && open.branch_id == branch_id && open.publishable
            })
            .ok_or_else(|| {
                EngineError::Invalid("the open branch is not a publishable branch".to_owned())
            })?;
        let receipt = planned::set(store, open, planned, base)?;
        *reported = None;
        Ok(receipt)
    }

    /// Says who tells a branch: its point of view, and the one it takes from its chapter when it has
    /// none of its own.
    ///
    /// # Errors
    /// When the work or the branch is not there.
    pub fn branch_point_of_view(
        &self,
        work_id: &str,
        branch_id: &str,
    ) -> Result<PointOfView, EngineError> {
        let work = self.work(work_id)?;
        let directory = store::Directory::open(&work)?;
        let nodes = tree::scan_open(&directory, &self.work_kit(&work));
        let index = nodes
            .iter()
            .position(|node| node.id == branch_id)
            .ok_or_else(|| EngineError::NotFound(branch_id.to_owned()))?;
        let narrators = point_of_view::Narrators::read(&directory, &nodes);
        let catalogue = roots::catalogue(&work, &self.root_types_for(&work))?;
        Ok(PointOfView {
            own: narrators.own(index).map(str::to_owned),
            tells: narrators.of(index).map(|(id, own)| PointOfViewRoot {
                id: id.to_owned(),
                name: catalogue
                    .roots
                    .iter()
                    .find(|root| root.id == id)
                    .map_or_else(|| id.to_owned(), |root| root.name.clone()),
                inherited: !own,
            }),
        })
    }

    /// The path a branch keeps for a character root of the work.
    fn character_path(&self, work: &Path, root: &str) -> Result<String, EngineError> {
        let directory = store::Directory::open(work)?;
        let types = &self.root_types_for(work);
        let catalogue = roots::catalogue(work, types)?;
        roots::live_id(&directory, root)
            .filter(|id| {
                catalogue.roots.iter().any(|candidate| {
                    candidate.id == *id
                        && types
                            .iter()
                            .any(|kind| kind.id == candidate.type_id && kind.relation_member)
                })
            })
            .map(|id| format!("/{id}"))
            .ok_or_else(|| EngineError::Invalid("the point of view is not a character".to_owned()))
    }

    /// Sets the point of view of the open branch to a character root, or clears it when `root` is
    /// `None`: the branch's front matter holds the root's path, and no other byte changes.
    ///
    /// # Errors
    /// When the branch is not the open one, when its file changed outside since it was read, when the
    /// root is not a character of the work, or when the folder does not let the file be written.
    pub fn set_branch_point_of_view(
        &self,
        work_id: &str,
        branch_id: &str,
        root: Option<&str>,
        base: &str,
    ) -> Result<PointOfViewReceipt, EngineError> {
        let mut state = lock(&self.state);
        let work = state.work(work_id)?;
        let _files = store::review::lock(&work)?;
        let written = root
            .map(|root| self.character_path(&work, root))
            .transpose()?;
        let State {
            open,
            reported,
            store,
            ..
        } = &mut *state;
        let open = open
            .as_mut()
            .filter(|open| open.work_id == work_id && open.branch_id == branch_id)
            .ok_or_else(|| EngineError::Invalid("the branch is not the open one".to_owned()))?;
        let receipt = point_of_view::set(store, open, written.as_deref(), base)?;
        *reported = None;
        Ok(receipt)
    }

    /// Sends a native speech callback through the engine's event channel.
    pub fn report_speech(&self, event: SpeechEvent) {
        let _ = self.events.send(EngineEvent::Speech(event));
    }

    /// Sends where the dictation model's download stands through the engine's event channel.
    pub fn report_dictation_model(&self, model: DictationModel) {
        let _ = self.events.send(EngineEvent::DictationModel(model));
    }

    /// Sends what a dictation did through the engine's event channel.
    pub fn report_dictation(&self, event: DictationEvent) {
        for event in self.dictation_events(event) {
            let _ = self.events.send(EngineEvent::Dictation(event));
        }
    }

    /// What the publish dialog tells the author about the branch before they confirm.
    ///
    /// # Errors
    /// When the work or the branch is not there, or the file cannot be read.
    pub fn publish_info(&self, work_id: &str, branch_id: &str) -> Result<PublishInfo, EngineError> {
        let work = self.work(work_id)?;
        let file = tree::resolve(&work, branch_id)
            .ok_or_else(|| EngineError::NotFound(branch_id.to_owned()))?;
        let source = fs::read_to_string(&file)?;
        Ok(PublishInfo {
            open_comments: comments::open_comments(&work, &file),
            cover: vivarium_core::part_cover(&source).map(Into::into),
            reading_minutes: reading_minutes(&Document::parse(source)),
            facts: publish::established_facts(
                &store::Directory::open(&work)?,
                branch_id,
                &self.work_kit(&work),
            ),
        })
    }

    /// Marks the open branch as published, with the words the editor holds, in one write.
    ///
    /// # Errors
    /// When the branch is not the open one, when the file changed outside since it was read and the
    /// editor holds unsaved words, or since the read made to mark it (nothing is written), or when
    /// the folder does not let the file be written (nothing is written).
    pub fn publish_branch(
        &self,
        work_id: &str,
        branch_id: &str,
        edits: Option<Vec<BlockEdit>>,
        base: &str,
        date: &str,
        review: Option<CommentEditState>,
    ) -> Result<PublishReceipt, EngineError> {
        let mut state = lock(&self.state);
        let work = state.work(work_id)?;
        let _files = store::review::lock(&work)?;
        let State {
            open,
            reported,
            store,
            ..
        } = &mut *state;
        let open = open
            .as_mut()
            .filter(|open| open.work_id == work_id && open.branch_id == branch_id)
            .filter(|open| open.publishable)
            .ok_or_else(|| EngineError::Invalid("the branch is not the open one".to_owned()))?;
        let kit = self.work_kit(&work);
        let receipt = publish::publish(store, &work, &kit, open, edits, base, date, review)?;
        if receipt.blocks.is_some() {
            open.comment_undo.clear();
            open.comment_checkpoint = None;
        }
        *reported = None;
        Ok(receipt)
    }
}

/// What starts a run of the review runner: the lenses, and what makes it a consistency check, a
/// copy-editing pass, a carried-on review or a review of a selection.
#[derive(Default)]
struct AgentRequest {
    lenses: Vec<String>,
    selection: Option<crate::payload::ReviewSelection>,
    revision: Option<String>,
    model: Option<Model>,
    /// It carries on from a run that stopped.
    resumed: bool,
    kind: RunKind,
    reading: Option<String>,
    second_reading: Option<ai::review::SecondReading>,
    watch: Option<ai::review::RunWatch>,
}

/// What a run of the review runner is, which decides its prompt and the task whose model does it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum RunKind {
    #[default]
    Review,
    /// The part against the rest of the work.
    Consistency,
    /// Fine punctuation and style.
    Copyedit,
}

impl RunKind {
    /// The task it belongs to in Settings: the copy-editing pass is a review.
    const fn task(self) -> Task {
        match self {
            Self::Consistency => Task::Consistency,
            Self::Review | Self::Copyedit => Task::Review,
        }
    }
}

/// Marks a review target as a consistency check, a copy-editing pass or a carried-on review.
fn shape_target(
    target: &mut ai::review::ReviewTarget,
    (kind, resumed): (RunKind, bool),
    document: &Document,
) {
    target.consistency = kind == RunKind::Consistency;
    target.skip_commented = resumed;
    if kind == RunKind::Copyedit {
        target.copyedit = true;
        target.avoid = norm_passages(document);
    }
}

/// The passages the fixed norm check marks, with a few words around each, so that the copy-editing
/// pass does not comment on them twice.
fn norm_passages(document: &Document) -> Vec<String> {
    const AROUND: usize = 24;
    let source = document.source();
    let mut seen = Vec::new();
    for slip in vivarium_core::check(document)
        .into_iter()
        .filter(|slip| !slip.rich)
    {
        for piece in &slip.pieces {
            let start = (piece.source.start.saturating_sub(AROUND)..=piece.source.start)
                .find(|at| source.is_char_boundary(*at));
            let end = (piece.source.end..=(piece.source.end + AROUND).min(source.len()))
                .rev()
                .find(|at| source.is_char_boundary(*at));
            if let (Some(start), Some(end)) = (start, end) {
                let text = source[start..end].replace('\n', " ");
                if !seen.contains(&text) {
                    seen.push(text);
                }
            }
        }
    }
    seen.truncate(60);
    seen
}

fn check_revision(revision: Option<&str>, open: &str) -> Result<(), EngineError> {
    if revision.is_some_and(|base| base != open) {
        return Err(EngineError::Invalid(
            "the checked revision is no longer open".to_owned(),
        ));
    }
    Ok(())
}

fn saved_norm_report(
    open: &Open,
    disabled: &[NormKind],
    tracked: &[String],
) -> Result<NormReport, EngineError> {
    let source = fs::read_to_string(&open.path)?;
    let revision = store::hash(source.as_bytes());
    let document = if revision == open.hash {
        None
    } else {
        Some(open.document.reread(source))
    };
    let document = document.as_ref().unwrap_or(&open.document);
    // Keep the editor's block ids when its document matches the file.
    let slips = enabled_slips(document, disabled);
    Ok(NormReport {
        revision,
        slips: slips.iter().map(norm_slip).collect(),
        craft: IndexedCraft::measure(document, tracked),
        recorded: false,
    })
}

/// The branches the author archived, as the navigator lists them under «Archivadas».
fn archived_branches(directory: &store::Directory, kit: &Kit) -> Vec<ArchivedBranch> {
    tree::scan_archived(directory, kit)
        .into_iter()
        .map(|found| ArchivedBranch {
            id: found.id,
            level: TypeInfo::from(&found.level),
            label: found.label,
            name: found.name,
            archived_on: found.archived_on,
            container: found.container,
        })
        .collect()
}

fn branch_node(nodes: &[Node], index: usize, kit: &Kit) -> BranchNode {
    let node = &nodes[index];
    BranchNode {
        name: node.name.clone(),
        title: node.title.clone(),
        number_text: node.number_text(),
        typed: node.typed,
        headless: node.headless,
        folder: node.dir.is_some(),
        publishable: kit.is_publishable(&node.level.id),
        id: node.id.clone(),
        parent_id: node.parent.map(|at| nodes[at].id.clone()),
        depth: node.depth,
        level: TypeInfo::from(&node.level),
        label: node.label.clone(),
        short: tree::short_label(nodes, index),
        code: tree::code_label(nodes, index),
        status: node.shown,
        firm: node.firm || node.shown == Some(crate::payload::NodeStatus::Published),
        // A row shows its arrow only while something is inside it right now: a folder whose branches
        // were all archived holds none, so it reads as a leaf until another is added. Nodes are in tree order: the first child follows its parent.
        container: nodes
            .get(index + 1)
            .is_some_and(|next| next.parent == Some(index)),
        movable: tree::movable(nodes, index),
        planned: node.planned.clone().filter(|_| {
            node.saved_status != Some(vivarium_core::Status::Stable)
                && kit.is_publishable(&node.level.id)
        }),
    }
}

/// A root document of the work as the editor shows it: prose to edit, with none of a branch's
/// level, status or planned day.
fn document_view(id: &str, document: &Document, revision: String, stamp: Stamp) -> BranchView {
    BranchView {
        id: id.to_owned(),
        level: TypeInfo::from(&vivarium_core::NodeType {
            label: "Documento".to_owned(),
            noun: "documento".to_owned(),
            plural: "documentos".to_owned(),
            gender: vivarium_core::Gender::Masculine,
            ..vivarium_core::NodeType::generic("document")
        }),
        label: id.to_owned(),
        reference: id.to_owned(),
        trail: vec![id.to_owned()],
        status: None,
        planned: None,
        published_on: None,
        locked: false,
        reopened: false,
        publishable: false,
        blocks: blocks_of(document),
        cover: None,
        reading_minutes: reading_minutes(document),
        revision,
        modified_at: stamp.seconds(),
        comments: None,
        scenes: Vec::new(),
    }
}

/// What the editor shows of a file that is no part of the tree: one of the work's root documents, or the notes beside
/// its branches.
fn other_view(
    nodes: &[Node],
    id: &str,
    document: &Document,
    revision: String,
    stamp: Stamp,
) -> BranchView {
    if tree::document_kind(id).is_some() {
        document_view(id, document, revision, stamp)
    } else {
        notes_view(nodes, id, document, revision, stamp)
    }
}

/// The notes kept beside the branches of an episode, as the editor shows them: a document named after the branch whose
/// folder holds them, never by its path.
fn notes_view(
    nodes: &[Node],
    id: &str,
    document: &Document,
    revision: String,
    stamp: Stamp,
) -> BranchView {
    let folder = id.rsplit_once('/').map_or("", |(folder, _)| folder);
    let holder = nodes
        .iter()
        .find(|node| node.id == format!("{folder}/branch.md"));
    let label = holder.map_or_else(
        || "Notas".to_owned(),
        |node| format!("Notas de {}", node.label),
    );
    let mut view = document_view(id, document, revision, stamp);
    view.trail = vec![label.clone()];
    view.reference = label.clone();
    view.label = label;
    view
}

fn branch_view(
    nodes: &[Node],
    index: usize,
    document: &Document,
    revision: String,
    stamp: Stamp,
    publishable: bool,
) -> BranchView {
    let node = &nodes[index];
    let info = vivarium_core::read_branch_header(split(document.source()).front);
    let status = info
        .as_ref()
        .and_then(|info| info.status)
        .map(branch_status);
    let published_on = info.and_then(|info| info.published_on);
    let locked = status.is_some_and(|status| status != BranchStatus::Draft);
    BranchView {
        id: node.id.clone(),
        level: TypeInfo::from(&node.level),
        label: node.label.clone(),
        reference: node.spoken(),
        trail: tree::trail(nodes, index),
        status,
        planned: node.planned.clone(),
        published_on,
        locked,
        reopened: status == Some(BranchStatus::Draft)
            && crate::deliveries::reopened_on(document.source()).is_some(),
        publishable,
        blocks: blocks_of(document),
        cover: vivarium_core::part_cover(document.source()).map(Into::into),
        reading_minutes: reading_minutes(document),
        revision,
        modified_at: stamp.seconds(),
        comments: None,
        scenes: crate::scenes::infos(document),
    }
}

/// The states that make a text's facts firm in a work released this way.
fn firm_statuses(installments: bool) -> Vec<BranchStatus> {
    use vivarium_core::Status;
    [
        Status::Draft,
        Status::Approved,
        Status::Scheduled,
        Status::Stable,
    ]
    .into_iter()
    .filter(|status| status.is_firm(installments))
    .map(branch_status)
    .collect()
}

/// The status a view shows for the publication state a file records.
pub(crate) fn branch_status(status: vivarium_core::Status) -> BranchStatus {
    match status {
        vivarium_core::Status::Draft => BranchStatus::Draft,
        vivarium_core::Status::Approved => BranchStatus::Approved,
        vivarium_core::Status::Scheduled => BranchStatus::Scheduled,
        vivarium_core::Status::Stable => BranchStatus::Published,
    }
}

pub(crate) fn reading_minutes(document: &Document) -> u32 {
    u32::try_from(document.publishing_copy().minutes).unwrap_or(u32::MAX)
}

/// The blocks of a file as the editor shows them: a picture, sound or film on its own line is a media block.
pub(crate) fn blocks_of(document: &Document) -> Vec<Block> {
    document
        .blocks()
        .iter()
        .map(|block| match document.media_of(block) {
            Some(line) => Block::Media {
                id: block.id.clone(),
                file_kind: media_kind(line.kind),
                text: line.text,
                path: line.path,
            },
            None => block_view(document, block),
        })
        .collect()
}

fn media_kind(kind: vivarium_core::MediaKind) -> crate::payload::MediaBlockKind {
    match kind {
        vivarium_core::MediaKind::Image => crate::payload::MediaBlockKind::Image,
        vivarium_core::MediaKind::Audio => crate::payload::MediaBlockKind::Audio,
        vivarium_core::MediaKind::Video => crate::payload::MediaBlockKind::Video,
    }
}

fn core_media_kind(kind: crate::payload::MediaBlockKind) -> vivarium_core::MediaKind {
    match kind {
        crate::payload::MediaBlockKind::Image => vivarium_core::MediaKind::Image,
        crate::payload::MediaBlockKind::Audio => vivarium_core::MediaKind::Audio,
        crate::payload::MediaBlockKind::Video => vivarium_core::MediaKind::Video,
    }
}

fn block_view(document: &Document, block: &CoreBlock) -> Block {
    match (block.kind, document.rich_of(block)) {
        (BlockKind::Paragraph, _) => Block::Paragraph {
            id: block.id.clone(),
            runs: document
                .runs_of(block)
                .into_iter()
                .map(crate::rich::run)
                .collect(),
        },
        (BlockKind::Rich, Some(node)) => crate::rich::block(block.id.clone(), node),
        (kind, _) => Block::Fixed {
            id: block.id.clone(),
            text: document.text_of(block).to_owned(),
            rule: kind == BlockKind::Fixed { rule: true },
        },
    }
}

/// The blocks of one Markdown text, as the editor is shown them (`open_branch` sends the same for a branch's file). Nothing is
/// read or written: this is the pure half of opening a part, for a place that holds the text itself (the phone).
#[must_use]
pub fn markdown_blocks(source: String, verse: bool) -> Vec<Block> {
    blocks_of(&Document::parse_as(source, verse))
}

/// The Markdown text after the editor's `edits`, composed as the engine's save composes it: every block the author left
/// alone keeps its bytes, and only a changed paragraph is spliced. Nothing is read or written.
///
/// # Errors
/// When an edit names a block the text does not have, or the edits leave out a block the editor cannot model.
pub fn compose_markdown(
    source: String,
    verse: bool,
    edits: Vec<BlockEdit>,
) -> Result<String, EngineError> {
    let document = Document::parse_as(source, verse);
    let composed = document.compose(&edits.into_iter().map(edit).collect::<Vec<_>>())?;
    Ok(composed.source().to_owned())
}

pub(crate) fn edit(edit: BlockEdit) -> Edit {
    match edit {
        BlockEdit::Paragraph { id, runs } => Edit::Paragraph {
            id: id.unwrap_or_default(),
            runs: runs.into_iter().map(crate::rich::core_run).collect(),
        },
        BlockEdit::Rich { id, node } => Edit::Rich {
            id: id.unwrap_or_default(),
            node: crate::rich::node(node),
        },
        BlockEdit::Media {
            id,
            file_kind,
            text,
            path,
        } => Edit::Media {
            id,
            kind: core_media_kind(file_kind),
            text,
            path,
        },
        BlockEdit::Fixed { id, text } => Edit::Fixed { id, text },
        BlockEdit::NewFixed { id, text } => Edit::NewFixed { id, text },
        BlockEdit::Removed { id } => Edit::Removed { id },
    }
}

/// The slips of the rules the author left on.
fn enabled_slips(document: &Document, disabled: &[NormKind]) -> Vec<CoreSlip> {
    let mut slips = norm_check(document);
    slips.retain(|slip| !disabled.contains(&norm_kind(slip)));
    slips
}

pub(crate) fn norm_kind(slip: &CoreSlip) -> NormKind {
    match slip.kind {
        vivarium_core::SlipKind::Dash => NormKind::Dash,
        vivarium_core::SlipKind::Quotes => NormKind::Quotes,
        vivarium_core::SlipKind::Opening => NormKind::Opening,
        vivarium_core::SlipKind::Dots => NormKind::Dots,
        vivarium_core::SlipKind::Space => NormKind::Space,
    }
}

fn norm_slip(slip: &CoreSlip) -> NormSlip {
    NormSlip {
        block_id: slip.block_id.clone(),
        kind: norm_kind(slip),
        mark_start: unit(slip.mark.start),
        mark_end: unit(slip.mark.end),
        pieces: slip
            .pieces
            .iter()
            .map(|piece| NormPiece {
                start: unit(piece.plain.start),
                end: unit(piece.plain.end),
                replacement: piece.replacement.clone(),
            })
            .collect(),
    }
}

fn unit(offset: usize) -> u32 {
    u32::try_from(offset).unwrap_or(u32::MAX)
}

/// The source with every slip's pieces spliced in, last first, so each offset stays valid and every
/// byte outside the slips keeps its value.
fn splice_slips(source: &str, slips: &[CoreSlip]) -> String {
    let mut pieces: Vec<&vivarium_core::Piece> = slips
        .iter()
        .filter(|slip| !slip.rich)
        .flat_map(|slip| &slip.pieces)
        .collect();
    pieces.sort_by_key(|piece| std::cmp::Reverse(piece.source.start));
    let mut out = source.to_owned();
    for piece in pieces {
        out.replace_range(piece.source.clone(), &piece.replacement);
    }
    out
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use super::*;
    use std::process::Command;
    use std::sync::mpsc;

    /// The text of the part an interrupted save left aside in [`space_with_a_part_moved_aside`].
    const ORIGINAL: &str =
        "---\ntype: Branch\nx-vivarium-level: part\nx-vivarium-order: 2\n---\n\nLa marea subía.";
    const WORK: &str = "tidewater";
    const BRANCH: &str = "branches/part-2.md";

    /// An author space with the work "tidewater", whose branches folder holds a part that an
    /// interrupted save moved aside: the space, the branches folder and the name it was moved to.
    fn space_with_a_part_moved_aside()
    -> Result<(tempfile::TempDir, PathBuf, PathBuf), Box<dyn std::error::Error>> {
        let space = tempfile::tempdir()?;
        let work = space.path().join("tidewater");
        let branches = work.join("branches");
        fs::create_dir_all(&branches)?;
        fs::write(space.path().join("vivarium.yml"), "")?;
        fs::write(work.join("index.md"), "---\nokf_version: \"0.3\"\n---\n")?;
        let backup = branches.join(".part-2.md.vivarium-old-123-0");
        fs::write(&backup, ORIGINAL)?;
        Ok((space, branches, backup))
    }

    /// A folder of the work that Vivarium may not look into.
    fn unreadable_folder(work: &Path) -> std::io::Result<PathBuf> {
        let folder = work.join("reference");
        fs::create_dir(&folder)?;
        fs::write(folder.join("notes.md"), "Notas")?;
        fs::set_permissions(&folder, fs::Permissions::from_mode(0o000))?;
        Ok(folder)
    }

    const COMMENT_ID: &str = "735bf8e1-f71f-4f20-917a-abac5059a4e7";

    fn branch_with_comment(
        source: &str,
        suffix: &str,
    ) -> Result<(tempfile::TempDir, Engine, PathBuf, BranchView), Box<dyn std::error::Error>> {
        let (space, branches, backup) = space_with_a_part_moved_aside()?;
        let path = branches.join("part-2.md");
        fs::rename(backup, &path)?;
        fs::write(&path, source)?;
        let work = space.path().join(WORK);
        store::review::leaves(&store::Directory::open(&work)?, &path)?.save(&mut Store::default(), &serde_json::json!({
            "version": 1,
            "comments": [{
                "id": COMMENT_ID, "author": "ai", "label": "voz",
                "quote": "marea", "prefix": "La ", "suffix": suffix,
                "rationale": "Elige la palabra precisa.", "proposal": "niebla",
                "status": "open", "reason": null, "createdAt": "2026-12-09T12:00:00Z", "thread": []
            }]
        })).map_err(EngineError::from)?;
        let (events, _receiver) = std::sync::mpsc::channel();
        let engine = Engine::start(events, || "2026-12-09T12:00:00Z".to_owned())?;
        engine.open_space(space.path());
        let shown = engine.open_branch(WORK, BRANCH)?;
        Ok((space, engine, path, shown))
    }

    fn offered_ranges(shown: &BranchView) -> Vec<comments::CommentRange> {
        shown
            .comments
            .as_deref()
            .and_then(|cards| cards.first())
            .map_or_else(Vec::new, |card| card.ranges.clone())
    }

    #[test]
    fn comment_acceptance_and_undo_preserve_exact_bytes_and_record_authorship()
    -> Result<(), Box<dyn std::error::Error>> {
        let original = ORIGINAL.replace("marea", "**marea**").replace('\n', "\r\n");
        let (space, engine, path, shown) = branch_with_comment(&original, "** subía.")?;
        let accepted = engine.comment_action(
            WORK,
            BRANCH,
            &shown.revision,
            CommentAction::Accept {
                id: COMMENT_ID.to_owned(),
                ranges: offered_ranges(&shown),
                quote: "marea".to_owned(),
                proposal: "niebla".to_owned(),
                replacement: None,
            },
            "2026-12-09",
            "2026-12-09T12:00:00Z",
        )?;
        assert!(accepted.recorded);
        assert_eq!(
            fs::read_to_string(&path)?,
            original.replace("marea", "niebla")
        );
        assert_eq!(accepted.cards[0].comment.status, CommentStatus::Accepted);
        let log = fs::read_to_string(space.path().join(WORK).join(".vivarium/decisions.jsonl"))?;
        let decision: serde_json::Value = serde_json::from_str(&log)?;
        assert_eq!(decision["quote"], "marea");
        assert_eq!(decision["proposedBy"], "ai");
        assert_eq!(decision["decidedBy"], "author");

        let undo = editor_edits(&Document::parse(original.clone()));
        engine.save_branch(
            WORK,
            BRANCH,
            undo,
            &accepted.revision,
            false,
            Some(CommentEditState {
                placements: vec![],
                checkpoint: Some(shown.revision),
            }),
        )?;
        assert_eq!(fs::read_to_string(path)?, original);
        Ok(())
    }

    #[test]
    fn two_acceptances_can_be_undone_before_one_save_without_losing_an_escape() -> Tested {
        let original = ORIGINAL.replace("subía.", r"subía\!");
        let (space, engine, path, _) = branch_with_comment(&original, " subía!")?;
        add_punctuation_comment(&space.path().join(WORK), &path)?;

        let shown = engine.open_branch(WORK, BRANCH)?;
        let cards = shown.comments.as_deref().ok_or("missing cards")?;
        let first = accept_card(&engine, &shown.revision, &cards[1])?;
        let second = accept_card(&engine, &first.revision, &first.cards[0])?;
        assert_eq!(
            fs::read_to_string(&path)?,
            original.replace(r"\!", "?").replace("marea", "niebla")
        );
        engine.save_branch(
            WORK,
            BRANCH,
            editor_edits(&Document::parse(original.clone())),
            &second.revision,
            false,
            Some(CommentEditState {
                placements: vec![],
                checkpoint: Some(shown.revision),
            }),
        )?;
        assert_eq!(fs::read_to_string(path)?, original);
        Ok(())
    }

    fn add_punctuation_comment(work: &Path, path: &Path) -> Tested {
        let mut leaves = store::review::leaves(&store::Directory::open(work)?, path)?;
        let mut data = leaves
            .decode::<serde_json::Value>()?
            .ok_or("missing leaves")?;
        let comments = data["comments"].as_array_mut().ok_or("missing comments")?;
        let mut punctuation = comments[0].clone();
        punctuation["id"] = "punctuation".into();
        punctuation["quote"] = "!".into();
        punctuation["prefix"] = "La marea subía".into();
        punctuation["suffix"] = "".into();
        punctuation["proposal"] = "?".into();
        comments.push(punctuation);
        leaves
            .save(&mut Store::default(), &data)
            .map_err(EngineError::from)?;
        Ok(())
    }

    fn accept_card(
        engine: &Engine,
        revision: &str,
        card: &comments::CommentCard,
    ) -> Result<CommentReceipt, EngineError> {
        engine.comment_action(
            WORK,
            BRANCH,
            revision,
            CommentAction::Accept {
                id: card.comment.id.clone(),
                ranges: card.ranges.clone(),
                quote: card.comment.quote.clone(),
                proposal: card
                    .comment
                    .proposal
                    .clone()
                    .ok_or(EngineError::StaleComment)?,
                replacement: None,
            },
            "2026-12-09",
            "2026-12-09T12:00:00Z",
        )
    }

    #[test]
    fn acceptance_refuses_a_replacement_changed_after_the_card_was_read() -> Tested {
        let (space, engine, path, shown) = branch_with_comment(ORIGINAL, " subía.")?;
        let mut leaves =
            store::review::leaves(&store::Directory::open(&space.path().join(WORK))?, &path)?;
        let mut data = leaves
            .decode::<serde_json::Value>()?
            .ok_or("missing leaves")?;
        data["comments"][0]["proposal"] = "mar".into();
        leaves
            .save(&mut Store::default(), &data)
            .map_err(EngineError::from)?;
        let cards = shown.comments.as_deref().ok_or("missing cards")?;
        assert!(matches!(
            accept_card(&engine, &shown.revision, &cards[0]),
            Err(EngineError::StaleComment)
        ));
        assert_eq!(fs::read_to_string(path)?, ORIGINAL);
        Ok(())
    }

    #[test]
    fn a_known_repeat_keeps_its_position_through_publication_and_detaches_after_an_outside_edit()
    -> Tested {
        let head = split(ORIGINAL).front;
        let paragraph = format!("{}eco{}", "a".repeat(32), "b".repeat(32));
        let source = format!("{head}\n{paragraph}\n\n{paragraph}");
        let (_space, engine, path, shown) = branch_with_comment(&source, " subía.")?;
        const NOTE: &str = "dbe172ff-504d-4612-9b67-a0d62cd45b02";
        engine.comment_action(
            WORK,
            BRANCH,
            &shown.revision,
            CommentAction::Note {
                id: NOTE.to_owned(),
                ranges: vec![comments::CommentRange {
                    block_id: "b0".to_owned(),
                    start: 32,
                    end: 35,
                }],
                text: "Revisar el eco.".to_owned(),
            },
            "2026-12-09",
            "2026-12-09T12:00:00Z",
        )?;
        engine.publish_branch(WORK, BRANCH, None, &shown.revision, "2026-12-09", None)?;
        let published = engine.open_branch(WORK, BRANCH)?;
        let note = published
            .comments
            .as_deref()
            .unwrap_or_default()
            .iter()
            .find(|card| card.comment.id == NOTE)
            .ok_or("missing note")?;
        assert_eq!(note.ranges[0].block_id, "b0");

        let published_source = fs::read_to_string(&path)?;
        let outside = format!("{}\n{paragraph}", split(&published_source).front);
        fs::write(&path, outside)?;
        let reloaded = engine.open_branch(WORK, BRANCH)?;
        let note = reloaded
            .comments
            .as_deref()
            .unwrap_or_default()
            .iter()
            .find(|card| card.comment.id == NOTE)
            .ok_or("missing note")?;
        assert!(note.ranges.is_empty());
        Ok(())
    }

    #[test]
    fn a_pending_acceptance_allows_a_save_and_is_recorded_after_an_outside_revision() -> Tested {
        let (space, engine, path, shown) = branch_with_comment(ORIGINAL, " subía.")?;
        let log = space.path().join(WORK).join(".vivarium/decisions.jsonl");
        fs::create_dir(&log)?;
        let cards = shown.comments.as_deref().ok_or("missing cards")?;
        let accepted = accept_card(&engine, &shown.revision, &cards[0])?;
        assert!(!accepted.recorded);
        let (edited, typed) = save_after_outside_edit(&engine, &path)?;
        fs::remove_dir(&log)?;
        save_test_prose(&engine, &edited.revision, &typed)?;
        assert_recovered_comment(&engine, &log)
    }

    /// comments-edges: an acceptance whose log entry cannot be written yet does not keep the author from
    /// putting a version back; it is recorded once the log can be written again.
    #[test]
    fn an_unwritable_log_does_not_block_restoring_a_version_while_an_acceptance_waits() -> Tested {
        let (space, engine, path, shown) = branch_with_comment(ORIGINAL, " subía.")?;
        first_version(space.path())?;
        let versions = engine.branch_versions(WORK, BRANCH)?.versions;
        let first = versions.first().ok_or("no first version")?.id.clone();
        let log = accepted_with_an_unwritable_log(&engine, space.path(), &shown)?;
        assert_ne!(fs::read_to_string(&path)?, ORIGINAL);

        engine.restore_version(WORK, BRANCH, &first)?;

        assert_eq!(fs::read_to_string(&path)?, ORIGINAL);
        recorded_on_opening(&engine, &log)
    }

    /// comments-edges: an acceptance written to the text and not yet to the log keeps its proof before the
    /// text can change again, so a later save does not leave the applied proposal open.
    #[test]
    fn an_applied_acceptance_waiting_for_its_log_survives_the_next_save() -> Tested {
        let (space, engine, path, shown) = branch_with_comment(ORIGINAL, " subía.")?;
        let journal = space
            .path()
            .join(WORK)
            .join(".vivarium/comment-decisions/branches");
        // The journal refuses to be marked as applied, as a crash just after the text was written leaves it.
        let log = stop_marking_applied(&journal, || {
            accepted_with_an_unwritable_log(&engine, space.path(), &shown)
        })??;
        let held = fs::read_to_string(journal.join("part-2.md.json"))?;
        assert!(
            held.contains(r#""applied":false"#),
            "the window is open: {held}"
        );

        let typed = fs::read_to_string(&path)?.replace("subía.", "subía despacio.");
        let saved = engine.open_branch(WORK, BRANCH)?;
        save_test_prose(&engine, &saved.revision, &typed)?;

        recorded_on_opening(&engine, &log)
    }

    /// The decision log made a folder, so that it cannot be written, and the comment accepted then: the log.
    fn accepted_with_an_unwritable_log(
        engine: &Engine,
        space: &Path,
        shown: &BranchView,
    ) -> Result<PathBuf, Box<dyn std::error::Error>> {
        let log = space.join(WORK).join(".vivarium/decisions.jsonl");
        fs::create_dir(&log)?;
        let cards = shown.comments.as_deref().ok_or("missing cards")?;
        let accepted = accept_card(engine, &shown.revision, &cards[0])?;
        assert!(!accepted.recorded, "the log took the entry");
        Ok(log)
    }

    /// Lets the log be written again and opens the branch: the acceptance is in the log, once, and the
    /// comment says it was accepted.
    fn recorded_on_opening(engine: &Engine, log: &Path) -> Tested {
        fs::remove_dir(log)?;
        let cards = engine
            .open_branch(WORK, BRANCH)?
            .comments
            .ok_or("missing cards")?;
        assert_eq!(cards[0].comment.status, CommentStatus::Accepted);
        let entry: serde_json::Value = serde_json::from_str(&fs::read_to_string(log)?)?;
        assert_eq!(entry["commentId"], COMMENT_ID);
        Ok(())
    }

    /// Runs `act` with the folder of the decision journal made read-only in the moment the part's new text
    /// is about to go in place: the journal keeps what it held before the text was written.
    fn stop_marking_applied<T>(
        journal: &Path,
        act: impl FnOnce() -> T,
    ) -> Result<T, Box<dyn std::error::Error>> {
        let folder = journal.to_path_buf();
        store::on_aside_read(Some(Box::new(move |aside: &Path| {
            let part = aside.file_name().is_some_and(|name| {
                name.to_string_lossy()
                    .starts_with(".part-2.md.vivarium-old-")
            });
            if part {
                let _ = fs::set_permissions(&folder, fs::Permissions::from_mode(0o555));
            }
        })));
        let result = act();
        store::on_aside_read(None);
        fs::set_permissions(journal, fs::Permissions::from_mode(0o755))?;
        Ok(result)
    }

    fn save_after_outside_edit(
        engine: &Engine,
        path: &Path,
    ) -> Result<(SaveReceipt, String), Box<dyn std::error::Error>> {
        let outside = fs::read_to_string(path)? + "\n\nTexto de fuera.";
        fs::write(path, &outside)?;
        let reloaded = engine.open_branch(WORK, BRANCH)?;
        let typed = outside.replace("de fuera", "del autor");
        let edited = save_test_prose(engine, &reloaded.revision, &typed)?;
        assert_eq!(fs::read_to_string(path)?, typed);
        Ok((edited, typed))
    }

    fn assert_recovered_comment(engine: &Engine, log: &Path) -> Tested {
        let entry: serde_json::Value = serde_json::from_str(&fs::read_to_string(log)?)?;
        assert_eq!(entry["commentId"], COMMENT_ID);
        let cards = engine
            .open_branch(WORK, BRANCH)?
            .comments
            .ok_or("missing cards")?;
        assert_eq!(cards[0].comment.status, CommentStatus::Accepted);
        Ok(())
    }

    fn save_test_prose(
        engine: &Engine,
        revision: &str,
        source: &str,
    ) -> Result<SaveReceipt, EngineError> {
        engine.save_branch(
            WORK,
            BRANCH,
            editor_edits(&Document::parse(source.to_owned())),
            revision,
            false,
            Some(CommentEditState {
                placements: vec![],
                checkpoint: None,
            }),
        )
    }

    #[test]
    fn discuss_1_a_rejection_requires_the_proposal_the_author_saw() -> Tested {
        let (space, engine, path, shown) = branch_with_comment(ORIGINAL, " subía.")?;
        let rejected = engine.comment_action(
            WORK,
            BRANCH,
            &shown.revision,
            CommentAction::Reject {
                id: COMMENT_ID.to_owned(),
                proposal: Some("bruma".to_owned()),
                reason: None,
            },
            "2026-12-09",
            "2026-12-09T12:00:00Z",
        );
        assert!(matches!(rejected, Err(EngineError::StaleComment)));
        assert_eq!(fs::read_to_string(path)?, ORIGINAL);
        assert!(
            !space
                .path()
                .join(WORK)
                .join(".vivarium/decisions.jsonl")
                .exists()
        );
        Ok(())
    }

    /// The outcomes line the engine writes down for a rejected comment.
    fn assert_rejection_recorded(line: &str) {
        assert!(line.contains("\"outcome\":\"rejected\""), "{line}");
        assert!(line.contains(COMMENT_ID), "{line}");
    }

    #[test]
    fn versioning_a_rejection_keeps_the_leaves_and_log_without_changing_prose() -> Tested {
        let (space, engine, path, shown) = branch_with_comment(ORIGINAL, " subía.")?;
        let root = space.path();
        first_version(root)?;
        engine.comment_action(
            WORK,
            BRANCH,
            &shown.revision,
            CommentAction::Reject {
                id: COMMENT_ID.to_owned(),
                proposal: Some("niebla".to_owned()),
                reason: Some(comments::CommentReason::Estilo),
            },
            "2026-12-09",
            "2026-12-09T12:00:00Z",
        )?;
        engine.close_work();

        let leaves = format!("{WORK}/.vivarium/leaves/{BRANCH}.json");
        let log = format!("{WORK}/.vivarium/decisions.jsonl");
        // The engine also writes down what became of the proposal, in the layer's outcomes, and, since
        // she gave a reason, the correction a later run may learn a preference from (owner decision of
        // 19 December, learn-from-every-correction).
        let outcomes = format!("{WORK}/.vivarium/agent/outcomes.jsonl");
        let corrections = format!("{WORK}/.vivarium/agent/corrections.jsonl");
        let changed = ask_in(
            root,
            &["diff-tree", "--no-commit-id", "--name-only", "-r", "HEAD"],
        )?;
        assert_eq!(
            changed.lines().collect::<Vec<_>>(),
            [&corrections, &outcomes, &log, &leaves]
        );
        assert_rejection_recorded(&fs::read_to_string(root.join(&outcomes))?);
        assert!(
            fs::read_to_string(root.join(&corrections))
                .unwrap_or_default()
                .contains("\"reason\":\"Es mi estilo\"")
        );
        for file in [&corrections, &outcomes, &log, &leaves] {
            assert_eq!(
                ask_in(root, &["show", &format!("HEAD:{file}")])?,
                fs::read_to_string(root.join(file))?,
            );
        }
        assert_eq!(fs::read_to_string(path)?, ORIGINAL);
        Ok(())
    }

    #[test]
    fn a_deleted_anchor_stays_detached_even_when_the_same_words_return()
    -> Result<(), Box<dyn std::error::Error>> {
        let original = format!("{ORIGINAL}\n\nLa marea bajaba.");
        let (_space, engine, path, shown) = branch_with_comment(&original, " subía.")?;
        assert_eq!(offered_ranges(&shown).len(), 1);
        let changed = original.replacen("marea", "niebla", 1);
        let typing = editor_edits(&Document::parse(changed.clone()));
        let placements = vec![CommentPlacement {
            id: COMMENT_ID.to_owned(),
            ranges: vec![],
        }];
        engine.save_branch(
            WORK,
            BRANCH,
            typing,
            &shown.revision,
            false,
            Some(CommentEditState {
                placements,
                checkpoint: None,
            }),
        )?;
        assert_eq!(fs::read_to_string(&path)?, changed);
        engine.close_work();
        assert!(offered_ranges(&engine.open_branch(WORK, BRANCH)?).is_empty());
        fs::write(path, original)?;
        assert!(offered_ranges(&engine.open_branch(WORK, BRANCH)?).is_empty());
        Ok(())
    }

    #[test]
    fn a_proposal_cannot_write_over_an_outside_edit_before_the_watcher_fires()
    -> Result<(), Box<dyn std::error::Error>> {
        let (space, engine, path, shown) = branch_with_comment(ORIGINAL, " subía.")?;
        let outside = ORIGINAL.replace("marea", "mar");
        fs::write(&path, &outside)?;
        let refused = engine.comment_action(
            WORK,
            BRANCH,
            &shown.revision,
            CommentAction::Accept {
                id: COMMENT_ID.to_owned(),
                ranges: offered_ranges(&shown),
                quote: "marea".to_owned(),
                proposal: "niebla".to_owned(),
                replacement: None,
            },
            "2026-12-09",
            "2026-12-09T12:00:00Z",
        );
        assert!(matches!(refused, Err(EngineError::ExternalEditConflict)));
        assert_eq!(fs::read_to_string(path)?, outside);
        assert!(
            !space
                .path()
                .join(WORK)
                .join(".vivarium/decisions.jsonl")
                .exists()
        );
        assert_eq!(
            engine
                .open_branch(WORK, BRANCH)?
                .comments
                .unwrap_or_default()[0]
                .comment
                .status,
            CommentStatus::Open
        );
        Ok(())
    }

    #[test]
    fn copy_flush_refuses_a_snapshot_older_than_the_reloaded_file()
    -> Result<(), Box<dyn std::error::Error>> {
        let (space, branches, backup) = space_with_a_part_moved_aside()?;
        let path = branches.join("part-2.md");
        fs::rename(backup, &path)?;
        let (events, _receiver) = std::sync::mpsc::channel();
        let engine = Engine::start(events, || "2026-12-09T12:00:00Z".to_owned())?;
        engine.open_space(space.path());
        let shown = engine.open_branch(WORK, BRANCH)?;
        let outside = format!("{ORIGINAL}\n\nNota del margen.");
        fs::write(&path, &outside)?;
        engine.open_branch(WORK, BRANCH)?;

        let save = engine.save_branch(WORK, BRANCH, Vec::new(), &shown.revision, false, None);

        assert!(matches!(save, Err(EngineError::ExternalEditConflict)));
        assert_eq!(fs::read_to_string(path)?, outside);
        Ok(())
    }

    #[test]
    fn check_records_an_outside_edit_before_the_branch_is_reloaded()
    -> Result<(), Box<dyn std::error::Error>> {
        let (space, branches, backup) = space_with_a_part_moved_aside()?;
        let path = branches.join("part-2.md");
        fs::rename(backup, &path)?;
        let (events, _receiver) = std::sync::mpsc::channel();
        let engine = Engine::start(events, || "2026-12-09T12:00:00Z".to_owned())?;
        engine.open_space(space.path());
        engine.open_branch(WORK, BRANCH)?;
        let outside = format!("{ORIGINAL} Y entonces...");
        fs::write(&path, &outside)?;

        let report = engine.check_norm(WORK, BRANCH, "2026-12-09")?;
        let log = fs::read_to_string(space.path().join(WORK).join(".vivarium/decisions.jsonl"))?;

        assert_eq!(report.revision, store::hash(outside.as_bytes()));
        assert_eq!(report.slips.len(), 1);
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&log)?["normWarnings"],
            1
        );
        assert_eq!(fs::read_to_string(path)?, outside);
        Ok(())
    }

    #[test]
    fn opening_a_work_restores_an_interrupted_save_before_scanning_branches()
    -> Result<(), Box<dyn std::error::Error>> {
        let (space, branches, backup) = space_with_a_part_moved_aside()?;
        let (events, _receiver) = std::sync::mpsc::channel();
        let engine = Engine::start(events, || "2026-12-09T12:00:00Z".to_owned())?;
        engine.open_space(space.path());
        let opened = engine.open_work("tidewater")?;

        assert!(
            opened
                .nodes
                .iter()
                .any(|node| node.id == "branches/part-2.md")
        );
        assert_eq!(fs::read(branches.join("part-2.md"))?, ORIGINAL.as_bytes());
        assert!(!backup.exists());
        Ok(())
    }

    #[test]
    fn opening_a_work_restores_an_interrupted_save_beside_a_folder_it_cannot_read()
    -> Result<(), Box<dyn std::error::Error>> {
        let (space, branches, _) = space_with_a_part_moved_aside()?;
        let reference = unreadable_folder(&space.path().join("tidewater"))?;
        let (events, _receiver) = std::sync::mpsc::channel();
        let engine = Engine::start(events, || "2026-12-09T12:00:00Z".to_owned())?;
        engine.open_space(space.path());
        let opened = engine.open_work("tidewater")?;
        fs::set_permissions(&reference, fs::Permissions::from_mode(0o755))?;

        assert!(
            opened
                .nodes
                .iter()
                .any(|node| node.id == "branches/part-2.md"),
            "the work opens with the part an interrupted save left aside"
        );
        assert_eq!(fs::read(branches.join("part-2.md"))?, ORIGINAL.as_bytes());
        Ok(())
    }

    /// A test that fails on an error instead of on an assertion.
    type Tested = Result<(), Box<dyn std::error::Error>>;

    /// The one branch of the test work, as the engine names it.
    const PART: &str = "branches/part-1.md";
    const FRONT: &str = "---\ntype: Branch\nx-vivarium-level: part\ntitle: Parte (I)\n---\n\n";
    const FIRST_PROSE: &str = "La primera versión.\n";

    /// What git prints in a folder; fails the test when git refused.
    fn ask_in(dir: &Path, args: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
        let out = Command::new("git").args(args).current_dir(dir).output()?;
        assert!(
            out.status.success(),
            "git {args:?} refused: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        Ok(String::from_utf8(out.stdout)?)
    }

    /// An author space open in an engine, in a temporary folder that goes away with it.
    struct Space {
        engine: Engine,
        root: PathBuf,
        /// What the part's bytes were when it was opened.
        revision: String,
        _events: mpsc::Receiver<EngineEvent>,
    }

    /// Writes a space with one work and two parts into `folder`.
    fn write_space(folder: &Path) -> Result<(), Box<dyn std::error::Error>> {
        let part = format!("{FRONT}{FIRST_PROSE}");
        let files = [
            ("vivarium.yml", "vivarium: 1\nkind: author-space\n"),
            (
                "work/index.md",
                "---\nokf_version: \"0.3\"\ntitle: Tidewater\n---\n",
            ),
            (
                "work/branches/other.md",
                "---\ntype: Branch\nx-vivarium-level: part\n---\n\nOtra.\n",
            ),
            ("work/branches/part-1.md", part.as_str()),
        ];
        for (rel, text) in files {
            let file = folder.join(rel);
            fs::create_dir_all(file.parent().ok_or("the file has no folder")?)?;
            fs::write(file, text)?;
        }
        Ok(())
    }

    /// Makes the folder a repository whose every file is in a first version.
    fn first_version(folder: &Path) -> Result<(), Box<dyn std::error::Error>> {
        ask_in(folder, &["init", "-q", "-b", "main"])?;
        ask_in(folder, &["add", "-A"])?;
        let author = [
            "-c",
            "user.name=Author",
            "-c",
            "user.email=author@example.invalid",
        ];
        let commit = [&author[..], &["commit", "-q", "-m", "First"][..]].concat();
        ask_in(folder, &commit).map(|_: String| ())
    }

    impl Space {
        /// Opens a space with one work and one part. With `repository` it keeps versions, and its
        /// files are in a first version.
        fn open(name: &str, repository: bool) -> Result<Self, Box<dyn std::error::Error>> {
            let root =
                std::env::temp_dir().join(format!("vivarium-engine-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            write_space(&root)?;
            if repository {
                first_version(&root)?;
            }
            Self::started(root, repository)
        }

        /// Starts an engine on the space at `root` and opens its part.
        fn started(root: PathBuf, keeps: bool) -> Result<Self, Box<dyn std::error::Error>> {
            let (sender, events) = mpsc::channel();
            let engine = Engine::start(sender, || "2026-12-09T12:00:00Z".to_owned())?;
            engine.open_space(&root);
            assert_eq!(engine.open_work("work")?.keeps_versions, keeps);
            let revision = engine.open_branch("work", PART)?.revision;
            Ok(Space {
                engine,
                root,
                revision,
                _events: events,
            })
        }

        fn part(&self) -> PathBuf {
            self.root.join("work").join(PART)
        }

        fn git(&self, args: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
            ask_in(&self.root, args)
        }

        fn read(&self) -> Result<String, Box<dyn std::error::Error>> {
            Ok(fs::read_to_string(self.part())?)
        }

        /// The short name of the branch the space has checked out.
        fn checked_out(&self) -> Result<String, Box<dyn std::error::Error>> {
            Ok(self
                .git(&["symbolic-ref", "--short", "HEAD"])?
                .trim()
                .to_owned())
        }

        /// The names of the versions that changed the part, oldest first.
        fn history(&self) -> Result<Vec<String>, Box<dyn std::error::Error>> {
            let path = format!("work/{PART}");
            let listing = self.git(&["log", "--reverse", "--format=%s", "--", &path])?;
            Ok(listing.lines().map(str::to_owned).collect())
        }

        /// The identifiers of the versions that changed the part, newest first.
        fn versions(&self) -> Result<Vec<String>, Box<dyn std::error::Error>> {
            Ok(self
                .engine
                .branch_versions("work", PART)?
                .versions
                .into_iter()
                .map(|version| version.id)
                .collect())
        }

        /// Types `text` in the part's first paragraph, as the editor saves it.
        fn type_in(&self, text: &str) -> Result<(), EngineError> {
            type_in(&self.engine, text)
        }

        /// The prose of a version, paragraph by paragraph.
        fn prose_of(&self, version: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
            let text = self.engine.version_text("work", PART, version)?;
            Ok(text
                .blocks
                .into_iter()
                .map(|block| match block {
                    crate::payload::Block::Paragraph { runs, .. } => {
                        runs.into_iter().map(|run| run.text).collect()
                    }
                    crate::payload::Block::Rich { .. }
                    | crate::payload::Block::Media { .. }
                    | crate::payload::Block::Fixed { .. } => String::new(),
                })
                .collect())
        }
    }

    /// Types `text` in the part's first paragraph of the open branch, as the editor saves it: over
    /// the bytes the part holds.
    fn type_in(engine: &Engine, text: &str) -> Result<(), EngineError> {
        let base = engine.peek_branch("work", PART)?.revision;
        engine.save_branch("work", PART, vec![paragraph_edit(text)], &base, false, None)?;
        Ok(())
    }

    fn paragraph_edit(text: &str) -> BlockEdit {
        BlockEdit::Paragraph {
            id: Some("b0".to_owned()),
            runs: vec![crate::payload::Run {
                text: text.to_owned(),
                bold: false,
                italic: false,
                ..Default::default()
            }],
        }
    }

    #[test]
    fn docs_1_only_the_documents_that_exist_as_files_are_listed() -> Tested {
        let space = Space::open("root-documents-listed", false)?;
        let work = space.root.join("work");
        fs::write(work.join("tone.md"), "---\ntype: Tone\n---\n")?;
        fs::write(work.join("outline.md"), "---\ntype: Outline\n---\n")?;
        fs::create_dir(work.join("zeed.md"))?;
        let listed = space.engine.open_work("work")?.documents;
        let ids: Vec<&str> = listed.iter().map(|document| document.id.as_str()).collect();
        assert_eq!(ids, ["tone.md", "outline.md"]);
        Ok(())
    }

    #[test]
    fn docs_3_a_root_document_opens_and_saves_like_a_branch() -> Tested {
        let space = Space::open("root-documents-saved", false)?;
        let file = space.root.join("work/tone.md");
        fs::write(&file, "---\ntype: Tone\n---\n\nFrases cortas.\n")?;
        let shown = space.engine.open_branch("work", "tone.md")?;
        assert!(!shown.publishable);
        assert_eq!(
            shown.blocks.len(),
            1,
            "the front matter never enters the editor"
        );
        let edit = paragraph_edit("Frases cortas. Voz de Nora.");
        space
            .engine
            .save_branch("work", "tone.md", vec![edit], &shown.revision, false, None)?;
        assert_eq!(
            fs::read_to_string(file)?,
            "---\ntype: Tone\n---\n\nFrases cortas. Voz de Nora.\n"
        );
        Ok(())
    }

    #[test]
    fn blocks_1_the_blocks_a_document_saves_in_another_order_keep_every_byte() -> Tested {
        let space = Space::open("root-documents-reordered", false)?;
        let file = space.root.join("work/tone.md");
        let original = "---\ntype: Tone\n---\n\nUno *claro*.\n\n<div class=\"x\">\n  html\n</div>\n\n# Título\n\nDos.\n";
        fs::write(&file, original)?;
        let shown = space.engine.open_branch("work", "tone.md")?;
        assert_eq!(shown.blocks.len(), 4);
        // The author drags the last paragraph to the top and the read-only block to the end.
        let mut blocks: Vec<Option<BlockEdit>> = shown
            .blocks
            .into_iter()
            .map(|block| Some(block.unchanged_edit()))
            .collect();
        let order = [3, 0, 2, 1];
        let edits: Vec<BlockEdit> = order.iter().filter_map(|&at| blocks[at].take()).collect();
        let receipt =
            space
                .engine
                .save_branch("work", "tone.md", edits, &shown.revision, false, None)?;
        let saved = fs::read_to_string(&file)?;
        assert_eq!(
            saved,
            "---\ntype: Tone\n---\n\nDos.\n\nUno *claro*.\n\n# Título\n\n<div class=\"x\">\n  html\n</div>\n"
        );
        // Reopened, the part holds the same blocks in the new order, and a move back restores the file.
        let again = space.engine.open_branch("work", "tone.md")?;
        assert_eq!(again.revision, receipt.revision);
        let mut back: Vec<Option<BlockEdit>> = again
            .blocks
            .into_iter()
            .map(|block| Some(block.unchanged_edit()))
            .collect();
        let edits: Vec<BlockEdit> = [1, 3, 2, 0]
            .iter()
            .filter_map(|&at| back[at].take())
            .collect();
        space
            .engine
            .save_branch("work", "tone.md", edits, &again.revision, false, None)?;
        assert_eq!(fs::read_to_string(&file)?, original);
        Ok(())
    }

    #[test]
    fn blocks_2_a_read_only_block_is_copied_or_taken_away_only_when_the_author_asks() -> Tested {
        let space = Space::open("root-documents-fixed-explicit", false)?;
        let file = space.root.join("work/tone.md");
        let original =
            "---\ntype: Tone\n---\n\nUno.\n\n<!-- nota -->\n\n[^1]: Fue en noviembre.\n\nDos.\n";
        fs::write(&file, original)?;
        let shown = space.engine.open_branch("work", "tone.md")?;
        let ids: Vec<String> = shown.blocks.iter().map(|b| b.id().to_owned()).collect();
        let all = |blocks: Vec<crate::payload::Block>| -> Vec<BlockEdit> {
            blocks.into_iter().map(|b| b.unchanged_edit()).collect()
        };
        // Leaving the note out of an ordinary save is refused and writes nothing.
        let mut left_out = all(shown.blocks.clone());
        left_out.remove(1);
        assert!(
            space
                .engine
                .save_branch("work", "tone.md", left_out, &shown.revision, false, None)
                .is_err()
        );
        assert_eq!(fs::read_to_string(&file)?, original);
        // Asked for, the copy and the removal are written and nothing else moves.
        let mut asked = all(shown.blocks);
        asked.insert(
            2,
            BlockEdit::NewFixed {
                id: "copia".to_owned(),
                text: "<!-- nota -->".to_owned(),
            },
        );
        asked[3] = BlockEdit::Removed { id: ids[2].clone() };
        let receipt =
            space
                .engine
                .save_branch("work", "tone.md", asked, &shown.revision, false, None)?;
        let saved = fs::read_to_string(&file)?;
        assert_eq!(
            saved,
            "---\ntype: Tone\n---\n\nUno.\n\n<!-- nota -->\n\n<!-- nota -->\n\nDos.\n"
        );
        assert_eq!(
            space.engine.open_branch("work", "tone.md")?.revision,
            receipt.revision
        );
        Ok(())
    }

    #[test]
    fn docs_3_only_the_root_documents_open_as_branches() -> Tested {
        let space = Space::open("root-documents-only", false)?;
        fs::write(space.root.join("work/notes.md"), "Notas")?;
        assert!(space.engine.open_branch("work", "notes.md").is_err());
        assert!(space.engine.open_branch("work", "../index.md").is_err());
        Ok(())
    }

    #[test]
    fn close_9_keeps_publication_and_pending_prose_out_of_automatic_versions() -> Tested {
        let space = Space::open("publish-version", true)?;
        let head = space.git(&["rev-parse", "HEAD"])?;
        space.engine.publish_branch(
            "work",
            PART,
            Some(vec![paragraph_edit("The last edit before publication.")]),
            &space.revision,
            "2026-12-09",
            None,
        )?;
        let published = space.read()?;
        assert!(published.contains("The last edit before publication."));

        space.engine.close_work();

        assert_eq!(space.git(&["rev-parse", "HEAD"])?, head);
        assert_eq!(space.read()?, published);
        Ok(())
    }

    impl Drop for Space {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    #[test]
    fn a_save_waits_for_its_pause_and_shares_a_version_with_what_is_saved_after_it() -> Tested {
        let space = Space::open("pause", true)?;

        space.type_in("Una línea.")?;
        assert_eq!(
            space.engine.version(Moment::AfterPause),
            Outcome::Nothing,
            "a version was recorded before the pause without typing"
        );
        space.type_in("Otra línea.")?;
        assert!(space.engine.version(Moment::Now).is_recorded());

        assert_eq!(
            space.history()?,
            ["First", "Automática"],
            "both saves are in one version"
        );
        assert_eq!(space.read()?, format!("{FRONT}Otra línea.\n"));
        assert_eq!(
            space.engine.version(Moment::Now),
            Outcome::Nothing,
            "one save made two versions"
        );
        assert!(matches!(
            space._events.try_recv(),
            Ok(EngineEvent::VersionsChanged)
        ));
        Ok(())
    }

    #[test]
    fn closing_the_work_records_what_was_saved_and_is_in_no_version() -> Tested {
        let space = Space::open("close", true)?;

        space.type_in("Lo último.")?;
        space.engine.close_work();

        assert_eq!(space.history()?, ["First", "Automática"]);
        assert_eq!(
            space.engine.version(Moment::Now),
            Outcome::Nothing,
            "the close's version was asked for twice"
        );
        Ok(())
    }

    #[test]
    fn quitting_the_app_records_what_was_saved_and_is_in_no_version() -> Tested {
        let space = Space::open("quit", true)?;

        space.type_in("Antes de salir.")?;
        space.engine.record_version();

        assert_eq!(space.history()?, ["First", "Automática"]);
        Ok(())
    }

    #[test]
    fn a_space_that_keeps_no_versions_records_none_and_gets_no_repository() -> Tested {
        let space = Space::open("plain", false)?;

        space.type_in("Texto sin versiones.")?;
        space.engine.record_version();
        space.engine.close_work();

        assert!(
            !space.root.join(".git").exists(),
            "a repository was created"
        );
        assert!(space.versions()?.is_empty());
        Ok(())
    }

    #[test]
    fn a_new_branch_waits_for_the_next_version_with_the_rest() -> Tested {
        let space = Space::open("added", true)?;

        let added = space.engine.add_branch("work", None, Some("part"))?;

        assert!(space.engine.version(Moment::Now).is_recorded());
        let path = format!("work/{}", added.id);
        assert_eq!(
            space
                .git(&["log", "--reverse", "--format=%s", "--", &path])?
                .lines()
                .collect::<Vec<_>>(),
            ["Automática"],
            "the new branch's file is not in the version"
        );
        Ok(())
    }

    /// A space where the author typed one paragraph, saved it, and then recovered the version
    /// before it. Gives the space, the version recovered and the versions now listed, newest first.
    fn recovered(name: &str) -> Result<(Space, String, Vec<String>), Box<dyn std::error::Error>> {
        let space = Space::open(name, true)?;
        let first = space.versions()?.remove(0);
        space.type_in("Lo que se arrepiente.")?;
        let recovered = space.engine.restore_version("work", PART, &first)?;
        assert_eq!(
            recovered.revision, space.revision,
            "the branch does not read as the version's bytes"
        );
        let versions = space.versions()?;
        Ok((space, first, versions))
    }

    #[test]
    fn recovering_a_version_writes_its_exact_bytes_and_adds_a_version_without_losing_any() -> Tested
    {
        let (space, first, versions) = recovered("recover")?;

        assert_eq!(
            space.read()?,
            format!("{FRONT}{FIRST_PROSE}"),
            "the file does not hold the version's exact bytes"
        );
        assert_eq!(space.history()?, ["First", "Automática", "Automática"]);
        assert_eq!(versions.len(), 3, "a version is gone");
        assert_eq!(
            versions[2], first,
            "the version recovered is no longer listed"
        );
        Ok(())
    }

    #[test]
    fn what_was_saved_before_recovering_is_in_a_version_of_its_own() -> Tested {
        let (space, _, versions) = recovered("kept")?;

        assert_eq!(
            space.prose_of(&versions[1])?,
            ["Lo que se arrepiente."],
            "the text that was there before recovering is in no version"
        );
        assert_eq!(space.prose_of(&versions[0])?, [FIRST_PROSE.trim_end()]);
        Ok(())
    }

    #[test]
    fn recovery_checkpoints_the_current_draft_even_without_a_pending_save() -> Tested {
        let space = Space::open("recover-unversioned", true)?;
        let first = space.versions()?.remove(0);
        let draft = format!("{FRONT}A draft with no version.\n");
        fs::write(space.part(), &draft)?;
        space.engine.open_branch("work", PART)?;

        space.engine.restore_version("work", PART, &first)?;

        let versions = space.versions()?;
        assert_eq!(versions.len(), 3);
        assert_eq!(space.read()?, format!("{FRONT}{FIRST_PROSE}"));
        assert_eq!(space.prose_of(&versions[1])?, ["A draft with no version."]);
        assert_eq!(versions[2], first);
        Ok(())
    }

    #[test]
    fn a_pending_save_keeps_its_bytes_when_the_file_is_replaced_or_missing() -> Tested {
        let space = Space::open("saved-snapshot", true)?;
        space.type_in("Saved in Vivarium.")?;
        fs::write(space.part(), format!("{FRONT}Outside edit.\n"))?;
        space.engine.open_branch("work", PART)?;
        let moved = space.part().with_extension("tmp");
        fs::rename(space.part(), &moved)?;

        assert!(space.engine.version(Moment::Now).is_recorded());

        assert_eq!(
            space.git(&["show", &format!("HEAD:work/{PART}")])?,
            format!("{FRONT}Saved in Vivarium.\n")
        );
        assert_eq!(
            fs::read_to_string(moved)?,
            format!("{FRONT}Outside edit.\n")
        );
        assert!(!space.part().exists());
        Ok(())
    }

    #[test]
    fn recovering_bytes_that_already_match_creates_a_visible_version() -> Tested {
        let space = Space::open("recover-same", true)?;
        let first = space.versions()?.remove(0);

        space.engine.restore_version("work", PART, &first)?;

        let versions = space.versions()?;
        assert_eq!(versions.len(), 2);
        assert_eq!(space.prose_of(&versions[0])?, [FIRST_PROSE.trim_end()]);
        assert_eq!(versions[1], first);
        assert_eq!(space.read()?, format!("{FRONT}{FIRST_PROSE}"));
        Ok(())
    }

    #[test]
    fn a_recovery_that_cannot_advance_the_ref_leaves_the_current_bytes_in_place() -> Tested {
        let space = Space::open("recover-locked", true)?;
        let first = space.versions()?.remove(0);
        space.type_in("The draft that stays.")?;
        assert!(space.engine.version(Moment::Now).is_recorded());
        let before = space.read()?;
        let versions = space.versions()?;
        fs::write(space.root.join(".git/refs/heads/main.lock"), "")?;

        let result = space.engine.restore_version("work", PART, &first);

        assert!(matches!(result, Err(EngineError::SaveFailed(_))));
        assert_eq!(space.read()?, before);
        assert_eq!(space.versions()?, versions);
        Ok(())
    }

    #[test]
    fn recovery_refuses_historical_markdown_without_branch_metadata_before_writing() -> Tested {
        let (space, invalid) = opened_after_legacy("recover-without-branch")?;
        space.type_in("The current draft.")?;
        let head = space.git(&["rev-parse", "HEAD"])?;
        let before = space.read()?;
        let index = fs::read(space.root.join(".git/index"))?;

        let result = space.engine.restore_version("work", PART, invalid.trim());

        assert!(matches!(result, Err(EngineError::Invalid(_))));
        assert_eq!(space.read()?, before);
        assert_eq!(space.git(&["rev-parse", "HEAD"])?, head);
        assert_eq!(fs::read(space.root.join(".git/index"))?, index);
        assert!(space.engine.open_branch("work", PART).is_ok());
        Ok(())
    }

    /// A space whose first version of the part is older than branches having a header, and whose second
    /// has the part as it is. Both are there before the engine starts, so nothing changes under it.
    fn opened_after_legacy(name: &str) -> Result<(Space, String), Box<dyn std::error::Error>> {
        let root =
            std::env::temp_dir().join(format!("vivarium-engine-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        write_space(&root)?;
        let part = root.join("work").join(PART);
        let current = fs::read(&part)?;
        fs::write(&part, "Markdown from before the migration.\n")?;
        first_version(&root)?;
        let legacy = ask_in(&root, &["rev-parse", "HEAD"])?;
        fs::write(&part, current)?;
        ask_in(&root, &["add", "-A"])?;
        let author = [
            "-c",
            "user.name=Author",
            "-c",
            "user.email=author@example.invalid",
        ];
        ask_in(
            &root,
            &[&author[..], &["commit", "-q", "-m", "Migrated"][..]].concat(),
        )?;
        Ok((Space::started(root, true)?, legacy))
    }

    #[test]
    fn the_editor_goes_on_from_the_recovered_text() -> Tested {
        let (space, first, _) = recovered("after")?;

        space.type_in("Después de recuperar.")?;

        assert_eq!(space.read()?, format!("{FRONT}Después de recuperar.\n"));
        assert_eq!(
            space.versions()?.last().cloned().as_deref(),
            Some(first.as_str())
        );
        Ok(())
    }

    #[test]
    fn recovering_writes_nothing_over_a_change_made_outside() -> Tested {
        let space = Space::open("outside", true)?;
        let first = space.versions()?.remove(0);
        let outside = format!("{FRONT}Cambio de otro programa.\n");
        fs::write(space.part(), &outside)?;
        let revision = space.engine.peek_branch("work", PART)?.revision;
        assert_ne!(revision, space.revision, "the outside change is not seen");

        let refused = space.engine.restore_version("work", PART, &first);

        assert!(
            matches!(refused, Err(EngineError::ExternalEditConflict)),
            "the outside change was written over"
        );
        assert_eq!(space.read()?, outside);
        // The change made outside may be a version by now; recovering added none.
        let history = space.history()?;
        assert!(
            history == ["First"] || history == ["First", outside::OUTSIDE],
            "{history:?}"
        );
        Ok(())
    }

    #[test]
    fn reading_a_version_writes_nothing() -> Tested {
        let space = Space::open("read", true)?;
        let first = space.versions()?.remove(0);
        space.type_in("Nuevo texto.")?;

        let text = space.engine.version_text("work", PART, &first)?;

        assert_eq!(text.blocks.len(), 1);
        assert_eq!(space.read()?, format!("{FRONT}Nuevo texto.\n"));
        assert_eq!(
            space.history()?,
            ["First"],
            "reading a version recorded one"
        );
        assert!(
            space
                .engine
                .version_text("work", PART, "no-such-version")
                .is_err()
        );
        assert!(
            space
                .engine
                .restore_version("work", "branches/other.md", &first)
                .is_err()
        );
        Ok(())
    }

    /// Runs `what` in another thread and gives its answer, or gives up when it does not answer.
    fn answered<T: Send + 'static>(
        what: impl FnOnce() -> T + Send + 'static,
    ) -> Result<T, Box<dyn std::error::Error>> {
        let (sender, receiver) = mpsc::channel();
        thread::spawn(move || {
            let _ = sender.send(what());
        });
        receiver
            .recv_timeout(std::time::Duration::from_secs(5))
            .map_err(|_| "the engine did not answer: a refused version holds it".into())
    }

    #[test]
    fn a_refused_version_never_holds_the_engine_and_waits_for_another_try() -> Tested {
        let space = Space::open("refused", true)?;
        let lock = space.root.join(".git/refs/heads/main.lock");
        space.type_in("Lo que sea.")?;
        fs::write(&lock, "")?;
        let engine = space.engine.clone();

        let refused = answered(move || {
            record_when_due(
                &engine.state,
                &engine.recording,
                &engine.events,
                Moment::Now,
            )
        })?;

        assert_eq!(refused, Outcome::Failed);
        let engine = space.engine.clone();
        let saved = answered(move || type_in(&engine, "Y sigue escribiendo.").is_ok())?;
        assert!(
            saved,
            "the author's save was refused while a version waited"
        );
        assert_eq!(
            space.history()?,
            ["First"],
            "a version was recorded while the branch was locked"
        );

        fs::remove_file(lock)?;
        let engine = space.engine.clone();
        let retried = answered(move || {
            record_when_due(
                &engine.state,
                &engine.recording,
                &engine.events,
                Moment::Now,
            )
        })?;
        assert!(
            retried.is_recorded(),
            "what was refused is not recorded once the repository can be written to"
        );
        assert_eq!(
            space.read()?,
            format!("{FRONT}Y sigue escribiendo.\n"),
            "the version recorded afterwards is not the text on disk"
        );
        Ok(())
    }

    #[test]
    fn a_check_whose_log_entry_cannot_be_written_still_shows_and_says_it_was_not_noted() -> Tested {
        let space = Space::open("check-log-refused", true)?;
        let log = space.root.join("work/.vivarium/decisions.jsonl");
        fs::create_dir_all(&log)?;

        let report = space.engine.check_norm("work", PART, "2026-12-09")?;

        assert!(!report.recorded);
        assert!(!report.revision.is_empty());
        Ok(())
    }

    #[test]
    fn checking_and_copying_put_the_decision_log_in_the_next_version() -> Tested {
        let space = Space::open("decisions-version", true)?;
        let date = "2026-12-09";
        assert!(space.engine.check_norm("work", PART, date)?.recorded);
        let copied =
            space
                .engine
                .copy_for_publishing("work", PART, &space.revision, date, |_, _| Ok(()))?;
        assert!(copied.recorded);
        assert!(space.engine.version(Moment::Now).is_recorded());

        let log = "work/.vivarium/decisions.jsonl";
        let version = space.git(&["show", &format!("HEAD:{log}")])?;
        assert_eq!(version, fs::read_to_string(space.root.join(log))?);
        assert!(version.contains(r#""kind":"check""#));
        assert!(version.contains(r#""kind":"copy""#));
        assert_eq!(space.history()?, ["First"]);
        Ok(())
    }

    #[test]
    fn a_repository_unreadable_at_opening_keeps_saved_bytes_pending_for_the_next_pause() -> Tested {
        let root = tempfile::tempdir()?;
        let root = root.path().canonicalize()?;
        write_space(&root)?;
        first_version(&root)?;
        let repo = root.join(".git");
        let permissions = fs::metadata(&repo)?.permissions();
        fs::set_permissions(&repo, fs::Permissions::from_mode(0o000))?;
        let space = Space::started(root, false)?;
        space.type_in("Save with the repository unreadable.")?;
        let outcome = space.engine.version(Moment::Now);
        fs::set_permissions(&repo, permissions)?;

        assert_eq!(outcome, Outcome::Failed);
        assert_retry_records_saved_bytes(&space)
    }

    #[test]
    fn a_repository_missing_after_opening_keeps_saved_bytes_pending_for_the_next_pause() -> Tested {
        let space = Space::open("unavailable-repository", true)?;
        let repo = space.root.join(".git");
        let unavailable = space.root.join(".git-away");
        space.type_in("Save while the repository is unavailable.")?;
        fs::rename(&repo, &unavailable)?;

        assert_eq!(space.engine.version(Moment::Now), Outcome::Failed);
        fs::rename(&unavailable, &repo)?;
        assert_retry_records_saved_bytes(&space)
    }

    #[test]
    fn versions_9_a_branch_switch_before_the_pause_records_on_the_branch_of_the_save() -> Tested {
        let space = Space::open("switch-before-pause", true)?;
        let on_main = space.checked_out()?;
        space.type_in("Escrito en la rama de siempre.")?;
        let saved = space.read()?;
        space.git(&["switch", "-q", "-c", "otra"])?;
        let other_tip = space.git(&["rev-parse", "otra"])?;

        assert!(space.engine.version(Moment::Now).is_recorded());

        let version = space.git(&["show", &format!("{on_main}:work/{PART}")])?;
        assert_eq!(version, saved, "the bytes are on the branch of the save");
        assert_untouched(&space, &other_tip, &saved)
    }

    /// The branch the author has checked out is where it was, and so is her text.
    fn assert_untouched(space: &Space, tip: &str, saved: &str) -> Tested {
        assert_eq!(space.git(&["rev-parse", "otra"])?, tip);
        assert_eq!(space.checked_out()?, "otra");
        assert_eq!(space.read()?, saved, "her work tree is as she left it");
        Ok(())
    }

    #[test]
    fn versions_10_saved_text_whose_branch_is_gone_is_left_out_and_versiones_says_so() -> Tested {
        let space = Space::open("branch-gone", true)?;
        let on_main = space
            .git(&["symbolic-ref", "--short", "HEAD"])?
            .trim()
            .to_owned();
        space.type_in("Escrito en una rama que se borra.")?;
        space.git(&["switch", "-q", "-c", "otra"])?;
        space.git(&["branch", "-q", "-D", &on_main])?;

        assert_eq!(space.engine.version(Moment::Now), Outcome::Nothing);

        assert!(space.engine.branch_versions("work", PART)?.left_out);
        assert_eq!(
            space.git(&["branch", "--list"])?.trim(),
            "* otra",
            "no branch came back"
        );
        // A version recorded since ends the note.
        space.type_in("Ahora en la rama de ahora.")?;
        assert!(space.engine.version(Moment::Now).is_recorded());
        assert!(!space.engine.branch_versions("work", PART)?.left_out);
        Ok(())
    }

    #[test]
    fn versions_12_the_pause_counts_from_the_last_keystroke() -> Tested {
        let space = Space::open("still-typing", true)?;
        space.type_in("Guardado.")?;
        {
            let _no_round_meanwhile = super::lock(&space.engine.recording);
            super::lock(&space.engine.state).store.finish_pause();
            // The pause since the save is over, but she has typed since: nothing is due.
            space.engine.still_typing();
        }
        assert_eq!(space.engine.version(Moment::AfterPause), Outcome::Nothing);
        assert_eq!(space.history()?, ["First"]);
        // Closing records it at once all the same.
        assert!(space.engine.version(Moment::Now).is_recorded());
        Ok(())
    }

    fn assert_retry_records_saved_bytes(space: &Space) -> Tested {
        assert_eq!(space.history()?, ["First"]);
        assert!(
            super::lock(&space.engine.state)
                .due(Moment::AfterPause)
                .is_none()
        );

        let outcome = space.engine.version_once_paused();

        assert!(outcome.is_recorded());
        assert_eq!(
            space.git(&["show", &format!("HEAD:work/{PART}")])?,
            space.read()?
        );
        Ok(())
    }
}

#[cfg(test)]
mod agent_contract_tests;
#[cfg(test)]
mod agent_models_tests;
#[cfg(test)]
mod agent_tests;
#[cfg(test)]
mod background_runs_tests;
#[cfg(test)]
mod block_move_tests;
#[cfg(test)]
mod canon_tests;
#[cfg(test)]
mod checks_tests;
#[cfg(test)]
mod codex_runs_tests;
#[cfg(test)]
mod comment_marks_tests;
#[cfg(test)]
mod continuity_tests;
#[cfg(test)]
mod corrections_tests;
#[cfg(test)]
mod decisions_tests;
#[cfg(test)]
mod functions_tests;
#[cfg(test)]
mod installed_tools_tests;
#[cfg(test)]
mod kits_tests;
#[cfg(test)]
mod notebook_tests;
#[cfg(test)]
mod outline_tests;
#[cfg(test)]
mod pack_tests;
#[cfg(test)]
mod presence_tests;
#[cfg(test)]
mod scenes_tests;
#[cfg(test)]
mod second_reading_tests;
#[cfg(test)]
mod space_documents_tests;
#[cfg(test)]
mod story_checks_tests;
#[cfg(test)]
mod story_tests;
#[cfg(test)]
pub(crate) mod tool_server_tests;
#[cfg(test)]
mod tray_tests;
#[cfg(test)]
mod writing_meanwhile_tests;

#[cfg(test)]
mod space_restore_tests {
    use super::*;

    type Tested = Result<(), Box<dyn std::error::Error>>;

    fn engine() -> Result<Engine, EngineError> {
        let (events, _receiver) = std::sync::mpsc::channel();
        Engine::start(events, || "2026-12-09T12:00:00Z".to_owned())
    }

    #[test]
    fn a_saved_space_that_is_gone_shows_the_welcome_and_can_be_chosen_again() -> Tested {
        let home = tempfile::tempdir()?;
        let gone = home.path().join("gone");
        fs::create_dir(&gone)?;
        let settings = home.path().join("settings.json");
        fs::write(
            &settings,
            serde_json::to_vec(&serde_json::json!({ "folder": gone, "name": "gone" }))?,
        )?;
        fs::remove_dir(&gone)?;
        let engine = engine()?;

        engine.restore_space(settings, None);

        assert!(matches!(engine.space_status(), SpaceStatus::None));
        let other = tempfile::tempdir()?;
        engine.choose_space(SpaceChoice {
            folder: other.path().to_string_lossy().into_owned(),
            name: Some("Mi espacio".into()),
            versions: false,
        })?;
        Ok(())
    }

    fn corrupt_draft_file(engine: &Engine, root: &Path) -> Tested {
        let path = lock(&engine.state).library.draft_path_for_tests(root);
        let path = path.ok_or("no draft path")?;
        fs::create_dir_all(path.parent().ok_or("no parent")?)?;
        Ok(fs::write(path, b"{ not json")?)
    }

    #[test]
    fn a_corrupt_paused_conversation_file_is_no_draft() -> Tested {
        let home = tempfile::tempdir()?;
        let space = tempfile::tempdir()?;
        fs::write(space.path().join("vivarium.yml"), "")?;
        let engine = engine()?;
        engine.restore_space(home.path().join("settings.json"), Some(space.path()));
        corrupt_draft_file(&engine, &fs::canonicalize(space.path())?)?;

        assert!(engine.new_tree_options()?.drafts.is_empty());
        Ok(())
    }

    // settings-5. A folder that cannot be remembered is not opened: memory and disk both keep the old space.
    #[test]
    fn a_new_space_that_cannot_be_remembered_leaves_the_current_one_open() -> Tested {
        let home = tempfile::tempdir()?;
        let (current, other) = (tempfile::tempdir()?, tempfile::tempdir()?);
        for space in [&current, &other] {
            fs::write(space.path().join("vivarium.yml"), "")?;
        }
        // The app's settings cannot be written: their folder is a file.
        fs::write(home.path().join("blocked"), "")?;
        let engine = engine()?;
        engine.restore_space(
            home.path().join("blocked").join("settings.json"),
            Some(current.path()),
        );
        let folder = engine.space_folder()?;

        assert!(
            engine
                .change_space(&other.path().to_string_lossy())
                .is_err()
        );

        assert_eq!(engine.space_folder()?, folder);
        assert!(!home.path().join("blocked").join("settings.json").exists());
        Ok(())
    }
}

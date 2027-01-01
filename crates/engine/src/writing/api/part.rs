use std::fs;
use std::path::{Path, PathBuf};

use vivarium_core::Document;

use crate::base::error::EngineError;
use crate::engine::{Engine, State};
use crate::kit::payload::TypeInfo;
use crate::language::slips::norm_passages;
use crate::roots;
use crate::store::{self, SavedFile, Stamp};
use crate::team::api::runs::RunKind;
use crate::team::review;
use crate::text::payload::BlockEdit;
use crate::tree;
use crate::writing::comments::{CommentEditState, Review};
use crate::writing::open_part::{FileText, Open};
use crate::writing::part::{branch_view, held_under, other_view, saved};
use crate::writing::payload::{BranchView, Follow, Resume, SaveReceipt};

/// Marks a review target as a consistency check, a copy-editing pass or a carried-on review.
pub(crate) fn shape_target(
    target: &mut review::ReviewTarget,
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

impl Engine {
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

    /// Opens a branch: reads its file, splits it into blocks and starts watching it.
    ///
    /// # Errors
    /// When the work or the branch is not there, or the file is not text.
    pub fn open_branch(&self, work_id: &str, branch_id: &str) -> Result<BranchView, EngineError> {
        let mut state = self.state();
        self.open_branch_in(&mut state, work_id, branch_id, false)
    }

    pub(crate) fn open_branch_in(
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
        view.comments = open.review_cards(&mut state.store, &work).ok();
        open.for_phone = for_phone;
        state.open = Some(open);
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
        view.comments = Review::read(&work, open.path(), open.hash())
            .ok()
            .map(|review| review.cards(open.document()));
        Ok(view)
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
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        let (open, store) = state.editing(work_id, branch_id)?;
        let held = held_under(open, base, keep_mine)?;
        let edits = open.hers(edits, base, keep_mine);
        open.save(store, work.path(), edits, base, review)?;
        let approved = self.after_redoing((open, store), work.path(), &held);
        let receipt = saved(open);
        drop(hold);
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
        let state = self.state();
        let open = state.opened(work_id, branch_id)?;
        Ok(vivarium_core::word_count(open.document().body()))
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

    /// The author is typing: the pause that groups her saved text into a version counts from now.
    /// The editor sends this lightly, a few times a minute at most, while she keeps typing.
    pub fn still_typing(&self) {
        self.state().store.typing();
    }

    /// Writes the version's bytes over the open branch's file, only over the bytes the editor was
    /// based on. Builds the view from the same bytes before they are written.
    pub(crate) fn write_back(
        &self,
        work_id: &str,
        branch_id: &str,
        source: String,
    ) -> Result<BranchView, EngineError> {
        let (document, recovery) = self.ready_to_write_back(work_id, branch_id, source)?;
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        let (open, store) = state.editing(work_id, branch_id)?;
        let kit = self.work_kit(work.path());
        let nodes = tree::scan_with_source(
            work.path(),
            &kit,
            &work.path().join(branch_id),
            document.source(),
        );
        let index = nodes
            .iter()
            .position(|node| node.id == branch_id)
            .ok_or_else(|| EngineError::NotFound(branch_id.to_owned()))?;
        let stamp = store.put_back(recovery)?;
        open.put_back(document, kit.is_publishable(&nodes[index].level.id));
        let mut view = branch_view(&nodes, index, open, stamp);
        view.comments = open.review_cards(store, work.path()).ok();
        Ok(view)
    }

    /// What `write_back` writes, with the versions it needs made. Neither the state nor the files are held while git makes them:
    /// what she saves meanwhile stays, and the version is then not put over it.
    fn ready_to_write_back(
        &self,
        work_id: &str,
        branch_id: &str,
        source: String,
    ) -> Result<(Document, store::Recovery), EngineError> {
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        let root = state.root()?.to_path_buf();
        let (open, store) = state.editing(work_id, branch_id)?;
        let document = open.document().reread(source);
        let current = open.read_revision(open.hash())?;
        open.recover_review(store, work.path())?;
        let snapshot = SavedFile::new(open.path(), current);
        drop(hold);
        let bytes = document.source().as_bytes().to_vec();
        let recovery = store::ready_to_recover(&root, snapshot, bytes)?;
        Ok((document, recovery))
    }

    pub(crate) fn read_branch(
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
        let level = index.map(|index| &nodes[index].level);
        let file = FileText {
            work_id: work_id.to_owned(),
            branch_id: branch_id.to_owned(),
            path,
            source,
            verse: level.is_some_and(|level| level.verse),
            publishable: level.is_some_and(|level| kit.is_publishable(&level.id)),
        };
        let open = Open::read(file, previous);
        let mut view = match index {
            Some(index) => branch_view(&nodes, index, &open, stamp),
            None => other_view(&nodes, &open, stamp),
        };
        view.locked &= !open.unlocked();
        Ok((view, open))
    }

    /// The file of a branch, which must be one of the work.
    pub(crate) fn branch_file(
        &self,
        work_id: &str,
        branch_id: &str,
    ) -> Result<PathBuf, EngineError> {
        tree::resolve(&self.work(work_id)?, branch_id)
            .ok_or_else(|| EngineError::NotFound(branch_id.to_owned()))
    }

    /// Where the text of a branch that is not there was: inside its work's branches and nowhere else.
    pub(crate) fn gone_branch(
        &self,
        work_id: &str,
        branch_id: &str,
    ) -> Result<PathBuf, EngineError> {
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
}

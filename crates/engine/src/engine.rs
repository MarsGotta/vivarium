use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::thread;
use std::time::Duration;

use vivarium_core::{
    Block as CoreBlock, BlockKind, Document, Edit, Kit, Run as CoreRun, Slip as CoreSlip,
    check as norm_check, field, split,
};

use crate::comments;
use crate::error::EngineError;
use crate::kit::default_kit;
use crate::payload::{
    AddOption, AddedBranch, Block, BlockEdit, BranchNode, BranchStatus, BranchView, CopyReceipt,
    Follow, LevelInfo, NormKind, NormPiece, NormReport, NormSlip, OutsideChange, PublishInfo,
    PublishReceipt, Resume, Run, SaveReceipt, SpaceStatus, WorkView,
};
use crate::publish;
use crate::roots;
use crate::space::{self, Launch};
use crate::store::decisions::{self, Action, Decision};
use crate::store::{self, Stamp, WriteError};
use crate::tree::{self, Node};

/// How often the open branch's file is looked at for changes made by other programs.
const POLL: Duration = Duration::from_millis(300);

/// What the engine tells the app about, through the one channel the app hands it at startup.
#[derive(Debug, Clone)]
pub enum EngineEvent {
    /// The open branch's file changed on disk in a way Vivarium did not write.
    BranchChangedOutside(OutsideChange),
}

/// The branch in the editor: its file, the text it was read as, and the token for those bytes.
pub(crate) struct Open {
    pub(crate) work_id: String,
    pub(crate) branch_id: String,
    pub(crate) path: PathBuf,
    pub(crate) document: Document,
    pub(crate) hash: String,
    pub(crate) stamp: Stamp,
    pub(crate) publishable: bool,
}

impl Open {
    fn read_revision(&self, revision: &str) -> Result<Vec<u8>, EngineError> {
        let bytes = fs::read(&self.path).map_err(|_| EngineError::ExternalEditConflict)?;
        if store::hash(&bytes) != revision {
            return Err(EngineError::ExternalEditConflict);
        }
        Ok(bytes)
    }

    pub(crate) fn write_from(&self, source: &str, base: &str) -> Result<(), EngineError> {
        store::write_atomic(&self.path, source.as_bytes(), base).map_err(|error| match error {
            WriteError::Changed => EngineError::ExternalEditConflict,
            WriteError::Io(error) => EngineError::SaveFailed(error.to_string()),
        })
    }
}

struct State {
    launch: Launch,
    open: Option<Open>,
    reported: Option<String>,
}

impl State {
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
}

fn lock(state: &Mutex<State>) -> MutexGuard<'_, State> {
    state.lock().unwrap_or_else(PoisonError::into_inner)
}

fn watch(state: &Weak<Mutex<State>>, events: &Sender<EngineEvent>) {
    loop {
        thread::sleep(POLL);
        let Some(state) = state.upgrade() else { return };
        let change = lock(&state).outside_change();
        if let Some(change) = change
            && events
                .send(EngineEvent::BranchChangedOutside(change))
                .is_err()
        {
            return;
        }
    }
}

/// The engine: the author space on disk, the works and branches in it, and the way text is saved.
#[derive(Clone)]
pub struct Engine {
    state: Arc<Mutex<State>>,
    kit: Arc<Kit>,
}

impl Engine {
    /// Starts the engine. Events for the app go through `events`.
    ///
    /// # Errors
    /// When the kit data is unreadable or the watcher thread cannot start.
    pub fn start(events: Sender<EngineEvent>) -> Result<Engine, EngineError> {
        let state = Arc::new(Mutex::new(State {
            launch: Launch::None,
            open: None,
            reported: None,
        }));
        let weak = Arc::downgrade(&state);
        thread::Builder::new()
            .name("vivarium-watch".to_owned())
            .spawn(move || watch(&weak, &events))?;
        Ok(Engine {
            state,
            kit: Arc::new(default_kit()?),
        })
    }

    /// Points the engine at the folder the app was launched on. Nothing is written to it.
    pub fn open_space(&self, folder: &Path) {
        let mut state = lock(&self.state);
        state.launch = space::launch(folder);
        state.open = None;
    }

    /// What the app was launched on, with the works of the space.
    #[must_use]
    pub fn space_status(&self) -> SpaceStatus {
        match lock(&self.state).launch.clone() {
            Launch::None => SpaceStatus::None,
            Launch::NotASpace(folder) => SpaceStatus::NotASpace { folder },
            Launch::Space(root) => SpaceStatus::Space {
                folder: space::folder_name(&root),
                works: space::works(&root, &self.kit),
            },
        }
    }

    /// Opens a work: its title and its branches in tree order.
    ///
    /// A part that an interrupted save left under its aside name is put back first. What recovery
    /// cannot read or move is left as it is and never keeps the work from opening.
    ///
    /// # Errors
    /// When the app was not launched on a space, or the work is not there.
    pub fn open_work(&self, work_id: &str) -> Result<WorkView, EngineError> {
        // Hold the same lock as a save so recovery cannot pick up a file still being saved.
        let state = lock(&self.state);
        let work = state.work(work_id)?;
        store::restore_interrupted_saves(&work);
        let summary = space::works(state.root()?, &self.kit)
            .into_iter()
            .find(|work| work.id == work_id);
        let nodes = tree::scan(&work, &self.kit);
        Ok(WorkView {
            id: work_id.to_owned(),
            title: summary
                .as_ref()
                .map_or_else(|| work_id.to_owned(), |work| work.title.clone()),
            kit_name: summary.and_then(|work| work.kit_name),
            levels: self.kit.levels.iter().map(LevelInfo::from).collect(),
            nodes: nodes.iter().map(|node| branch_node(&nodes, node)).collect(),
        })
    }

    /// What opening a work offers to pick up: "Dónde estamos", and the branch whose file changed
    /// last. Nothing is written and nothing is opened.
    ///
    /// # Errors
    /// When the app was not launched on a space or the work is not there.
    pub fn resume(&self, work_id: &str) -> Result<Resume, EngineError> {
        let work = self.work(work_id)?;
        let nodes = tree::scan(&work, &self.kit);
        Ok(Resume {
            where_we_are: roots::where_we_are(&self.root()?, &work),
            follow: tree::last_changed(&work, &nodes).map(|(at, modified_at)| Follow {
                branch_id: nodes[at].id.clone(),
                level: LevelInfo::from(&nodes[at].level),
                label: nodes[at].label.clone(),
                modified_at,
            }),
        })
    }

    /// Closes the work: nothing stays open.
    pub fn close_work(&self) {
        let mut state = lock(&self.state);
        state.open = None;
        state.reported = None;
    }

    /// Opens a branch: reads its file, splits it into blocks and starts watching it.
    ///
    /// # Errors
    /// When the work or the branch is not there, or the file is not text.
    pub fn open_branch(&self, work_id: &str, branch_id: &str) -> Result<BranchView, EngineError> {
        let mut state = lock(&self.state);
        let (view, open) = self.read_branch(
            &state.work(work_id)?,
            work_id,
            branch_id,
            state.open.as_ref(),
        )?;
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
        Ok(self
            .read_branch(&self.work(work_id)?, work_id, branch_id, None)?
            .0)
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
    ) -> Result<SaveReceipt, EngineError> {
        let mut state = lock(&self.state);
        let open = state
            .open
            .as_mut()
            .filter(|open| open.work_id == work_id && open.branch_id == branch_id)
            .ok_or_else(|| EngineError::Invalid("the branch is not the open one".to_owned()))?;
        if !keep_mine && open.hash != base {
            return Err(EngineError::ExternalEditConflict);
        }
        let on_disk = open.read_revision(base)?;
        let composed = open
            .document
            .compose(&edits.into_iter().map(edit).collect::<Vec<_>>())?;
        if on_disk != composed.source().as_bytes() {
            open.write_from(composed.source(), base)?;
        }
        open.hash = store::hash(composed.source().as_bytes());
        open.stamp = Stamp::of(&open.path)?;
        open.document = composed;
        let revision = open.hash.clone();
        state.reported = None;
        Ok(SaveReceipt { revision })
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
        let work = self.work(work_id)?;
        let state = lock(&self.state);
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
        let copy = Document::parse(source).publishing_copy();
        write_clipboard(&copy.plain, &copy.html)?;
        drop(state);
        let recorded = decisions::append(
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
        })
    }

    /// Checks the open branch against the Spanish norm: the slips in the bytes as saved, with no
    /// model and no network. The branch is not written. The check adds one dated entry to the work's
    /// decision log with the count of slips it found, a clean result included; no consistency pass
    /// has run.
    ///
    /// # Errors
    /// When the branch is not the open one or its saved text cannot be read.
    pub fn check_norm(
        &self,
        work_id: &str,
        branch_id: &str,
        date: &str,
    ) -> Result<NormReport, EngineError> {
        let (work, report) = {
            let state = lock(&self.state);
            let open = state
                .open
                .as_ref()
                .filter(|open| open.work_id == work_id && open.branch_id == branch_id)
                .ok_or_else(|| EngineError::Invalid("the branch is not the open one".to_owned()))?;
            (state.work(work_id)?, saved_norm_report(open)?)
        };
        // The check matters more than its record, as a copy does. A decision log that cannot take the
        // entry leaves the check as it is: the author still sees the slips.
        drop(decisions::append(
            &work,
            &Decision {
                date,
                branch: branch_id,
                action: Action::Check {
                    norm_warnings: report.slips.len(),
                    consistency: false,
                },
            },
        ));
        Ok(report)
    }

    /// Fixes every norm slip of the open branch in one change, splicing only the slips' bytes, and
    /// only over the bytes the check read. Nothing is written when the file holds anything else.
    ///
    /// # Errors
    /// When the branch is not the open one, or the file changed since the check (nothing is written).
    pub fn fix_norm(
        &self,
        work_id: &str,
        branch_id: &str,
        base: &str,
    ) -> Result<SaveReceipt, EngineError> {
        let mut state = lock(&self.state);
        let open = state
            .open
            .as_mut()
            .filter(|open| open.work_id == work_id && open.branch_id == branch_id)
            .ok_or_else(|| EngineError::Invalid("the branch is not the open one".to_owned()))?;
        let on_disk = fs::read(&open.path).ok();
        if open.hash != base || on_disk.as_deref().map(store::hash).as_deref() != Some(base) {
            return Err(EngineError::ExternalEditConflict);
        }
        let slips = norm_check(&open.document);
        let source = splice_slips(open.document.source(), &slips);
        open.write_from(&source, base)?;
        // Keep the ids the editor holds: a fresh parse would renumber every block and the next save
        // or undo would name the wrong one.
        let document = open.document.resplice(source);
        open.document = document;
        open.hash = store::hash(open.document.source().as_bytes());
        open.stamp = Stamp::of(&open.path)?;
        let revision = open.hash.clone();
        state.reported = None;
        Ok(SaveReceipt { revision })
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
        let nodes = tree::scan(&self.work(work_id)?, &self.kit);
        Ok(tree::add_options(&nodes, around, &self.kit))
    }

    /// Adds an empty branch of `level_id` inside the container `parent_id`, or at the top of the
    /// work when there is none.
    ///
    /// # Errors
    /// When the work or the parent is not there, or the file cannot be created.
    pub fn add_branch(
        &self,
        work_id: &str,
        parent_id: Option<&str>,
        level_id: &str,
    ) -> Result<AddedBranch, EngineError> {
        let work = self.work(work_id)?;
        let nodes = tree::scan(&work, &self.kit);
        Ok(AddedBranch {
            id: tree::add_branch(&work, &nodes, parent_id, level_id, &self.kit)?,
        })
    }

    fn read_branch(
        &self,
        work: &Path,
        work_id: &str,
        branch_id: &str,
        previous: Option<&Open>,
    ) -> Result<(BranchView, Open), EngineError> {
        let nodes = tree::scan(work, &self.kit);
        let index = nodes
            .iter()
            .position(|node| node.id == branch_id)
            .ok_or_else(|| EngineError::NotFound(branch_id.to_owned()))?;
        let path = tree::resolve(work, branch_id)
            .ok_or_else(|| EngineError::NotFound(branch_id.to_owned()))?;
        let source = String::from_utf8(fs::read(&path)?)
            .map_err(|_| EngineError::Invalid("the file is not UTF-8 text".to_owned()))?;
        let stamp = Stamp::of(&path)?;
        let revision = store::hash(source.as_bytes());
        // A watcher reload of bytes the editor already has must keep the block ids from its saves.
        let document = previous
            .filter(|open| open.path == path && open.hash == revision)
            .map_or_else(|| Document::parse(source), |open| open.document.clone());
        let publishable = self.kit.publishable_level.as_ref() == Some(&nodes[index].level.id);
        let view = branch_view(&nodes, index, &document, revision, stamp, publishable);
        let open = Open {
            work_id: work_id.to_owned(),
            branch_id: branch_id.to_owned(),
            path,
            document,
            hash: view.revision.clone(),
            stamp,
            publishable,
        };
        Ok((view, open))
    }

    fn root(&self) -> Result<PathBuf, EngineError> {
        lock(&self.state).root().map(Path::to_path_buf)
    }

    fn work(&self, work_id: &str) -> Result<PathBuf, EngineError> {
        lock(&self.state).work(work_id)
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
        let minutes = Document::parse(source).publishing_copy().minutes;
        Ok(PublishInfo {
            open_comments: comments::open_comments(&work, &file),
            reading_minutes: u32::try_from(minutes).unwrap_or(u32::MAX),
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
    ) -> Result<PublishReceipt, EngineError> {
        let mut state = lock(&self.state);
        let open = state
            .open
            .as_mut()
            .filter(|open| open.work_id == work_id && open.branch_id == branch_id)
            .filter(|open| open.publishable)
            .ok_or_else(|| EngineError::Invalid("the branch is not the open one".to_owned()))?;
        let receipt = publish::publish(open, edits, base, date)?;
        state.reported = None;
        Ok(receipt)
    }
}

fn saved_norm_report(open: &Open) -> Result<NormReport, EngineError> {
    let source = fs::read_to_string(&open.path)?;
    let revision = store::hash(source.as_bytes());
    // Keep the editor's block ids when its document matches the file.
    let slips = if revision == open.hash {
        norm_check(&open.document)
    } else {
        norm_check(&Document::parse(source))
    };
    Ok(NormReport {
        revision,
        slips: slips.iter().map(norm_slip).collect(),
    })
}

fn branch_node(nodes: &[Node], node: &Node) -> BranchNode {
    BranchNode {
        id: node.id.clone(),
        parent_id: node.parent.map(|at| nodes[at].id.clone()),
        depth: node.depth,
        level: LevelInfo::from(&node.level),
        label: node.label.clone(),
        status: node.shown,
        container: node.dir.is_some(),
    }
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
    let status =
        field(split(document.source()).front, "status").and_then(|value| match value.as_str() {
            "draft" => Some(BranchStatus::Draft),
            "stable" => Some(BranchStatus::Published),
            _ => None,
        });
    BranchView {
        id: node.id.clone(),
        level: LevelInfo::from(&node.level),
        label: node.label.clone(),
        trail: tree::trail(nodes, index),
        status,
        publishable,
        blocks: blocks_of(document),
        revision,
        modified_at: stamp.seconds(),
    }
}

pub(crate) fn blocks_of(document: &Document) -> Vec<Block> {
    document
        .blocks()
        .iter()
        .map(|block| block_view(document, block))
        .collect()
}

fn block_view(document: &Document, block: &CoreBlock) -> Block {
    match block.kind {
        BlockKind::Paragraph => Block::Paragraph {
            id: block.id.clone(),
            runs: document.runs_of(block).into_iter().map(run).collect(),
        },
        BlockKind::Fixed { rule } => Block::Fixed {
            id: block.id.clone(),
            text: document.text_of(block).to_owned(),
            rule,
        },
    }
}

fn run(run: CoreRun) -> Run {
    Run {
        text: run.text,
        bold: run.bold,
        italic: run.italic,
    }
}

pub(crate) fn edit(edit: BlockEdit) -> Edit {
    match edit {
        BlockEdit::Paragraph { id, runs } => Edit::Paragraph {
            id: id.unwrap_or_default(),
            runs: runs
                .into_iter()
                .map(|run| CoreRun {
                    text: run.text,
                    bold: run.bold,
                    italic: run.italic,
                })
                .collect(),
        },
        BlockEdit::Fixed { id, text } => Edit::Fixed { id, text },
    }
}

fn norm_slip(slip: &CoreSlip) -> NormSlip {
    NormSlip {
        block_id: slip.block_id.clone(),
        kind: match slip.kind {
            vivarium_core::SlipKind::Dash => NormKind::Dash,
            vivarium_core::SlipKind::Quotes => NormKind::Quotes,
            vivarium_core::SlipKind::Dots => NormKind::Dots,
            vivarium_core::SlipKind::Space => NormKind::Space,
        },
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
    let mut pieces: Vec<&vivarium_core::Piece> =
        slips.iter().flat_map(|slip| &slip.pieces).collect();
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

    #[test]
    fn copy_flush_refuses_a_snapshot_older_than_the_reloaded_file()
    -> Result<(), Box<dyn std::error::Error>> {
        let (space, branches, backup) = space_with_a_part_moved_aside()?;
        let path = branches.join("part-2.md");
        fs::rename(backup, &path)?;
        let (events, _receiver) = std::sync::mpsc::channel();
        let engine = Engine::start(events)?;
        engine.open_space(space.path());
        let shown = engine.open_branch(WORK, BRANCH)?;
        let outside = format!("{ORIGINAL}\n\nNota del margen.");
        fs::write(&path, &outside)?;
        engine.open_branch(WORK, BRANCH)?;

        let save = engine.save_branch(WORK, BRANCH, Vec::new(), &shown.revision, false);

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
        let engine = Engine::start(events)?;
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
        let engine = Engine::start(events)?;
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
        let engine = Engine::start(events)?;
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
}

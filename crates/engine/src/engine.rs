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

use crate::error::EngineError;
use crate::kit::default_kit;
use crate::payload::{
    AddOption, AddedBranch, Block, BlockEdit, BranchNode, BranchStatus, BranchView, Follow,
    LevelInfo, NormKind, NormPiece, NormReport, NormSlip, OutsideChange, Resume, Run, SaveReceipt,
    SpaceStatus, WorkView,
};
use crate::roots;
use crate::space::{self, Launch};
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

struct Open {
    work_id: String,
    branch_id: String,
    path: PathBuf,
    document: Document,
    hash: String,
    stamp: Stamp,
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
        let (view, open) = self.read_branch(work_id, branch_id)?;
        let mut state = lock(&self.state);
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
        Ok(self.read_branch(work_id, branch_id)?.0)
    }

    /// Saves what the editor holds for the open branch.
    ///
    /// The text is written only over the bytes it was based on: the ones the branch was opened with
    /// or, when the author has chosen between two versions, `base`, the revision of the version the
    /// author was shown. Nothing is written when the file holds anything else.
    ///
    /// # Errors
    /// When the file changed outside (nothing is written), when the folder does not let the file be
    /// written (nothing is written), or when the branch is not the open one.
    pub fn save_branch(
        &self,
        work_id: &str,
        branch_id: &str,
        edits: Vec<BlockEdit>,
        base: Option<&str>,
    ) -> Result<SaveReceipt, EngineError> {
        let mut state = lock(&self.state);
        let open = state
            .open
            .as_mut()
            .filter(|open| open.work_id == work_id && open.branch_id == branch_id)
            .ok_or_else(|| EngineError::Invalid("the branch is not the open one".to_owned()))?;
        let composed = open
            .document
            .compose(&edits.into_iter().map(edit).collect::<Vec<_>>())?;
        let base = base.unwrap_or(open.hash.as_str()).to_owned();
        let on_disk = fs::read(&open.path).ok();
        if on_disk.as_deref().map(store::hash).as_deref() != Some(base.as_str()) {
            return Err(EngineError::ExternalEditConflict);
        }
        if on_disk.as_deref() != Some(composed.source().as_bytes()) {
            store::write_atomic(&open.path, composed.source().as_bytes(), &base).map_err(
                |error| match error {
                    WriteError::Changed => EngineError::ExternalEditConflict,
                    WriteError::Io(error) => EngineError::SaveFailed(error.to_string()),
                },
            )?;
        }
        open.hash = store::hash(composed.source().as_bytes());
        open.stamp = Stamp::of(&open.path)?;
        open.document = composed;
        let revision = open.hash.clone();
        state.reported = None;
        Ok(SaveReceipt { revision })
    }

    /// Checks the open branch against the Spanish norm: the slips in the bytes as saved, with no
    /// model and no network. Nothing is written.
    ///
    /// # Errors
    /// When the branch is not the open one.
    pub fn check_norm(&self, work_id: &str, branch_id: &str) -> Result<NormReport, EngineError> {
        let state = lock(&self.state);
        let open = state
            .open
            .as_ref()
            .filter(|open| open.work_id == work_id && open.branch_id == branch_id)
            .ok_or_else(|| EngineError::Invalid("the branch is not the open one".to_owned()))?;
        let slips = norm_check(&open.document);
        Ok(NormReport {
            revision: open.hash.clone(),
            slips: slips.iter().map(norm_slip).collect(),
        })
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
        store::write_atomic(&open.path, source.as_bytes(), base).map_err(|error| match error {
            WriteError::Changed => EngineError::ExternalEditConflict,
            WriteError::Io(error) => EngineError::SaveFailed(error.to_string()),
        })?;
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
        work_id: &str,
        branch_id: &str,
    ) -> Result<(BranchView, Open), EngineError> {
        let work = self.work(work_id)?;
        let nodes = tree::scan(&work, &self.kit);
        let index = nodes
            .iter()
            .position(|node| node.id == branch_id)
            .ok_or_else(|| EngineError::NotFound(branch_id.to_owned()))?;
        let path = tree::resolve(&work, branch_id)
            .ok_or_else(|| EngineError::NotFound(branch_id.to_owned()))?;
        let bytes = fs::read(&path)?;
        let stamp = Stamp::of(&path)?;
        let source = String::from_utf8(bytes.clone())
            .map_err(|_| EngineError::Invalid("the file is not UTF-8 text".to_owned()))?;
        let document = Document::parse(source);
        let view = branch_view(&nodes, index, &document, store::hash(&bytes), stamp);
        let open = Open {
            work_id: work_id.to_owned(),
            branch_id: branch_id.to_owned(),
            path,
            document,
            hash: view.revision.clone(),
            stamp,
        };
        Ok((view, open))
    }

    fn root(&self) -> Result<PathBuf, EngineError> {
        lock(&self.state).root().map(Path::to_path_buf)
    }

    fn work(&self, work_id: &str) -> Result<PathBuf, EngineError> {
        lock(&self.state).work(work_id)
    }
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
        blocks: document
            .blocks()
            .iter()
            .map(|block| block_view(document, block))
            .collect(),
        revision,
        modified_at: stamp.seconds(),
    }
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

fn edit(edit: BlockEdit) -> Edit {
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

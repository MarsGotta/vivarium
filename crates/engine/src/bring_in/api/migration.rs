//! Bringing in the author's existing folder, as the app asks for it.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, mpsc};
use std::thread;

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::base::trouble_log::{Level, Line, gave_up, note};
use crate::bring_in::event::BringInEvent;
use crate::bring_in::migration::before::{before_files_of, hidden_folders, save_version_before};
use crate::bring_in::migration::undoing::{
    check_undo, moved_from_beside, remove_the_ignore_it_made, restore, save_version_after_undo,
};
use crate::bring_in::migration::words::{
    ROOT_DETAILS, group_label, report_of, type_word, work_title_of,
};
use crate::bring_in::migration::{
    self, Applying, BibleKind, ConflictChoice, ConflictTexts, FileDecision, GroupDecision,
    GroupKind, Migration, MigrationOffer, MigrationProblem, PlanKind, Record,
};
use crate::engine::{Engine, State, lock_state};
use crate::kit::default_root_types;
use crate::kit::payload::RootType;
use crate::store::{self, version_names};
use crate::team::assistants::Task;
use crate::team::payload::ReviewStage;
use crate::team::proposals;
use crate::team::runs::{Ending, Errand, Launch};
use crate::writing::event::WritingEvent;

impl Engine {
    /// The folders of the space the author can bring in, and the ones whose bringing in was cut off.
    #[must_use]
    pub fn migration_offers(&self) -> Vec<MigrationOffer> {
        let Ok(space) = self.state().root().map(Path::to_path_buf) else {
            return Vec::new();
        };
        migration::offers(&space, &lock(&self.migrating))
    }

    /// What the interface draws of one folder: its inventory, its plan, the proposal and where the conversion stands.
    ///
    /// # Errors
    /// When the app was not launched on a space or the folder is not in it.
    pub fn migration(&self, folder: &str) -> Result<Migration, EngineError> {
        let space = self.state().root()?.to_path_buf();
        let mut view = migration::view(&space, folder, &self.kit, &lock(&self.migrating))?;
        name_in_kit_words(&mut view);
        Ok(view)
    }

    /// Asks Claude Code for the proposal through Vivarium's tools and waits for the run to end.
    ///
    /// # Errors
    /// If the folder is not there, another editorial run is active or a worker cannot start.
    pub fn run_migration_proposal(&self, folder: &str) -> Result<ReviewStage, EngineError> {
        let receive = self.begin_proposal(folder)?;
        let stage = receive.recv().map_err(io::Error::other)?;
        if stage == ReviewStage::Done {
            let mut state = self.state();
            let space = state.root()?.to_path_buf();
            migration::finish_proposal(&mut state.store, &space, folder)?;
        }
        Ok(stage)
    }

    /// Starts the run that proposes, and gives the receiver of how it ends.
    fn begin_proposal(&self, folder: &str) -> Result<mpsc::Receiver<ReviewStage>, EngineError> {
        let mut server = self.room_for_a_run()?;
        let model = self.model_for(Task::Migration)?;
        let mut state = self.state();
        let space = state.root()?.to_path_buf();
        let assistant = self.noted_in_space(model, &space, "migration")?;
        let dir = migration::folder_dir(&space, folder)?;
        let files = migration::start_proposal(&mut state.store, &space, folder, &self.kit)?;
        let directory = store::Directory::open(&dir)?;
        let audit = state.store.review_integrity(directory.clone());
        drop(state);
        let vivarium = self.tools_apart(directory)?;
        let errand = Errand::Migration(proposals::MigrationScope {
            folder: folder.to_owned(),
            files,
            write: self.migration_writer(space, folder.to_owned()),
        });
        let launch = Launch {
            errand,
            audit,
            ending: Ending::Nothing,
        };
        server.runs.start(vivarium, assistant, launch)
    }

    fn migration_writer(&self, space: PathBuf, folder: String) -> proposals::MigrationWriter {
        let weak = Arc::downgrade(&self.state);
        let kit = self.kit.clone();
        Box::new(move |proposal| {
            let state = weak
                .upgrade()
                .ok_or_else(|| EngineError::Invalid("the engine is closing".to_owned()))?;
            let mut state = lock_state(&state);
            migration::propose(&mut state.store, &space, &folder, &kit, proposal)
        })
    }

    /// Accepts or discards a group of the proposal.
    ///
    /// # Errors
    /// If there is no proposal to decide.
    pub fn decide_migration_group(
        &self,
        folder: &str,
        kind: GroupKind,
        decision: GroupDecision,
    ) -> Result<(), EngineError> {
        let mut state = self.state();
        let space = state.root()?.to_path_buf();
        migration::decide(&mut state.store, &space, folder, kind, decision)
    }

    /// Corrects the name of an item of the proposal, and the label of a relationship.
    ///
    /// # Errors
    /// If the item is not in the proposal.
    pub fn correct_migration_item(
        &self,
        folder: &str,
        id: &str,
        name: &str,
        label: Option<String>,
    ) -> Result<(), EngineError> {
        let mut state = self.state();
        let space = state.root()?.to_path_buf();
        migration::correct(&mut state.store, &space, folder, &self.kit, id, name, label)
    }

    /// Says what happens to a file that cannot be read: archived as it is, or left where it is. `None`
    /// takes the decision back.
    ///
    /// # Errors
    /// If the file is not one that cannot be read, or the conversion already started.
    pub fn decide_migration_file(
        &self,
        folder: &str,
        path: &str,
        decision: Option<FileDecision>,
    ) -> Result<(), EngineError> {
        let mut state = self.state();
        let space = state.root()?.to_path_buf();
        migration::decide_file(&mut state.store, &space, folder, &self.kit, path, decision)
    }

    /// Says what happens to a file that is already in the tree and that the conversion would make
    /// otherwise: keep the one that is there, or make the bible's after archiving it. `None` takes
    /// the decision back.
    ///
    /// # Errors
    /// If no such file is in the way, or the conversion already started.
    pub fn decide_migration_conflict(
        &self,
        folder: &str,
        path: &str,
        choice: Option<ConflictChoice>,
    ) -> Result<(), EngineError> {
        let mut state = self.state();
        let space = state.root()?.to_path_buf();
        migration::decide_conflict(&mut state.store, &space, folder, &self.kit, path, choice)
    }

    /// The file that is in the way and what the conversion would make in its place. Nothing is written.
    ///
    /// # Errors
    /// If no such file is in the way.
    pub fn migration_conflict_texts(
        &self,
        folder: &str,
        path: &str,
    ) -> Result<ConflictTexts, EngineError> {
        let space = self.state().root()?.to_path_buf();
        migration::conflict_texts(&space, folder, &self.kit, path)
    }

    /// Says what a file of the bible, a section of a cast or a type of graph notes becomes.
    ///
    /// # Errors
    /// If there is nothing with that id to choose that for, or the conversion already started.
    pub fn set_migration_kind(
        &self,
        folder: &str,
        id: &str,
        kind: BibleKind,
    ) -> Result<(), EngineError> {
        let mut state = self.state();
        let space = state.root()?.to_path_buf();
        migration::set_kind(&mut state.store, &space, folder, &self.kit, id, kind)
    }

    /// Says the day a branch was published; an empty day says it is a draft, and `None` takes the word back.
    ///
    /// # Errors
    /// If the branch is not in the folder or the day is not a date.
    pub fn set_migration_published(
        &self,
        folder: &str,
        id: &str,
        day: Option<String>,
    ) -> Result<(), EngineError> {
        let mut state = self.state();
        let space = state.root()?.to_path_buf();
        migration::set_published(&mut state.store, &space, folder, &self.kit, id, day)
    }

    /// Names the work. An empty name takes the choice back.
    ///
    /// # Errors
    /// If the conversion already started or the name is not a title.
    pub fn set_migration_title(&self, folder: &str, title: &str) -> Result<(), EngineError> {
        let mut state = self.state();
        let space = state.root()?.to_path_buf();
        migration::set_title(&mut state.store, &space, folder, title)
    }

    /// Starts the conversion, or takes it up where it stopped. The version from before is saved first. The
    /// conversion goes on in the background and tells the app as each file is done.
    ///
    /// # Errors
    /// If the proposal is not decided in every group.
    pub fn apply_migration(&self, folder: &str) -> Result<Option<MigrationProblem>, EngineError> {
        if lock(&self.migrating).contains(folder) {
            return Ok(None);
        }
        {
            let _recording = lock(&self.recording);
            let mut state = self.state();
            let space = state.root()?.to_path_buf();
            if let Some(problem) = self.prepare_migration(&mut state, &space, folder)? {
                return Ok(Some(problem));
            }
        }
        note(
            Level::Info,
            Line::new("conversion", "start").id("folder", folder),
        );
        lock(&self.migrating).insert(folder.to_owned());
        let engine = self.clone();
        let folder = folder.to_owned();
        thread::Builder::new()
            .name("vivarium-migration".to_owned())
            .spawn(move || {
                engine.convert(&folder);
                lock(&engine.migrating).remove(&folder);
                engine.tell(BringInEvent::Migration(folder));
            })?;
        Ok(None)
    }

    fn prepare_migration(
        &self,
        state: &mut State,
        space: &Path,
        folder: &str,
    ) -> Result<Option<MigrationProblem>, EngineError> {
        let mut record = migration::load(space, folder)?;
        if record.applying.is_some() {
            return continue_applying(state, space, folder, &mut record);
        }
        let (built, title) = self.built_when_decided(space, folder, &record)?;
        if migration::conflicts(space, &built.units) {
            return Ok(Some(MigrationProblem::Conflict));
        }
        if !store::keeps(space) {
            return Ok(Some(MigrationProblem::NoVersions));
        }
        let started_at = (self.now)();
        let Some(version) = save_version_before(
            space,
            folder,
            None,
            &title,
            &started_at,
            &hidden_folders(&self.kit.bring_in.retired.files),
        ) else {
            return Ok(Some(MigrationProblem::Failed));
        };
        let before_files = before_files_of(space, folder, None, &built.units);
        record.applying = Some(Applying {
            started_at,
            title,
            version: Some(version),
            before_files,
            report: Some(report_of(folder, &built)),
            units: built.units,
            ..Applying::default()
        });
        migration::save(&mut state.store, space, folder, &record)?;
        Ok(None)
    }

    /// The conversion as planned, once the author decided every group, every file that cannot be read
    /// and every file that is already in the tree.
    fn built_when_decided(
        &self,
        space: &Path,
        folder: &str,
        record: &Record,
    ) -> Result<(migration::Built, String), EngineError> {
        let needs = |what: &str| EngineError::Invalid(format!("{what} needs a decision"));
        let dir = migration::folder_dir(space, folder)?;
        let scan = migration::scan(&dir, &self.kit)?;
        let groups = migration::required_groups(&scan, &self.kit);
        if !migration::decided(record, &groups) {
            return Err(needs("every group of the proposal"));
        }
        if !migration::files_decided(&scan, record) {
            return Err(needs("every file that cannot be read"));
        }
        let built = migration::build(space, folder, &scan, record, &self.kit);
        if built
            .conflicts
            .iter()
            .any(|found| found.conflict.choice.is_none())
        {
            return Err(needs("every file that is already there"));
        }
        let title = migration::title_of(&scan, record, folder);
        Ok((built, title))
    }

    /// Does the units that are left, one by one, keeping the journal after each.
    fn convert(&self, folder: &str) {
        loop {
            let done = {
                let mut state = self.state();
                match convert_next(&mut state, folder) {
                    Ok(Some(done)) => done,
                    Ok(None) => break,
                    Err(problem) => {
                        let Ok(space) = state.root().map(Path::to_path_buf) else {
                            return;
                        };
                        stop_with(&mut state, &space, folder, problem);
                        return;
                    }
                }
            };
            self.tell(BringInEvent::Migration(folder.to_owned()));
            hold_for_checks(done);
        }
        self.finish_migration(folder);
    }

    fn finish_migration(&self, folder: &str) {
        let _recording = lock(&self.recording);
        let mut state = self.state();
        let Ok(space) = state.root().map(Path::to_path_buf) else {
            return;
        };
        let Ok(mut record) = migration::load(&space, folder) else {
            return;
        };
        let Some(applying) = &mut record.applying else {
            return;
        };
        let title = work_title_of(applying, folder);
        let mut scope =
            migration::after_scope(folder, applying.source.as_deref(), &applying.created);
        if migration::refresh_map(&mut state.store, &space) {
            scope.push(migration::MAP_PATH.to_owned());
        }
        // What was moved from beside the folder is gone from where it was, and what was rewritten has its links.
        scope.extend(moved_from_beside(folder, applying));
        let files = migration::files_of(&space, &scope);
        let scope: Vec<&str> = scope.iter().map(String::as_str).collect();
        let after = store::record_snapshot(
            &space,
            &format!("«{title}»{}", version_names::BROUGHT_IN),
            &format!("after:{folder}:{}", applying.started_at),
            &(self.now)(),
            &scope,
            &files,
        );
        let made: Vec<PathBuf> = applying.created.iter().map(PathBuf::from).collect();
        let made: Vec<&Path> = made.iter().map(PathBuf::as_path).collect();
        if after.is_some() {
            state.store.versioned_paths(&space, &made);
        }
        if after.is_none() {
            gave_up("conversion", "version-after-not-recorded", folder);
        }
        note(
            Level::Info,
            Line::new("conversion", "done").id("folder", folder),
        );
        applying.after = after;
        applying.finished = true;
        applying.current = None;
        if migration::save(&mut state.store, &space, folder, &record).is_ok() {
            self.tell(WritingEvent::VersionsChanged);
        }
    }

    /// The journal of a conversion that may be undone now.
    fn undoable(&self, space: &Path, folder: &str) -> Result<Applying, EngineError> {
        if lock(&self.migrating).contains(folder) {
            return Err(EngineError::Busy);
        }
        migration::folder_dir(space, folder)?;
        let applying = migration::load(space, folder)?
            .applying
            .ok_or_else(|| EngineError::Invalid("there is nothing to undo".to_owned()))?;
        check_undo(space, folder, &applying)?;
        Ok(applying)
    }

    /// Goes back to the version from before: every file of the folder as it was, and nothing the
    /// conversion made.
    ///
    /// Gives the files that stayed as the author left them, because they were edited after the conversion.
    ///
    /// # Errors
    /// If the version cannot be read or a file cannot be put back.
    pub fn undo_migration(&self, folder: &str) -> Result<Vec<String>, EngineError> {
        let _recording = lock(&self.recording);
        let mut state = self.state();
        let space = state.root()?.to_path_buf();
        let applying = self.undoable(&space, folder)?;
        let mut kept = Vec::new();
        if let Some(version) = &applying.version {
            kept = restore(&mut state.store, &space, folder, version, &applying)?;
        }
        migration::forget(&mut state.store, &space, folder)?;
        note(
            Level::Info,
            Line::new("conversion", "undone").id("folder", folder),
        );
        let ignore_gone = remove_the_ignore_it_made(&mut state.store, &space);
        migration::refresh_map(&mut state.store, &space);
        if applying.after.is_some() || ignore_gone {
            let key = format!("undo:{folder}:{}", applying.started_at);
            let title = work_title_of(&applying, folder);
            let mut scope =
                migration::after_scope(folder, applying.source.as_deref(), &applying.created);
            scope.extend(moved_from_beside(folder, &applying));
            scope.extend(ignore_gone.then(|| ".gitignore".to_owned()));
            scope.push(migration::MAP_PATH.to_owned());
            save_version_after_undo(&space, &title, &key, &(self.now)(), &scope);
        }
        self.tell(WritingEvent::VersionsChanged);
        self.tell(BringInEvent::Migration(folder.to_owned()));
        Ok(kept)
    }
}

/// Debug builds only: `VIVARIUM_DEBUG_MIGRATION_HOLD=<n>` holds the conversion after `n` files are converted,
/// so the checks can see it applying and stop the app in the middle of it.
#[cfg(debug_assertions)]
fn hold_for_checks(done: u32) {
    let hold = std::env::var("VIVARIUM_DEBUG_MIGRATION_HOLD")
        .ok()
        .and_then(|value| value.parse::<u32>().ok());
    if hold == Some(done) {
        loop {
            thread::park();
        }
    }
}

#[cfg(not(debug_assertions))]
fn hold_for_checks(_done: u32) {}

/// What a row of the plan becomes when it is not a root.
const DOCUMENT_DETAILS: [(PlanKind, &str); 12] = [
    (PlanKind::Branches, "Ramas"),
    (PlanKind::Document, "Documento del árbol"),
    (PlanKind::Skill, "Skill de autoría · manda sobre la especie"),
    (PlanKind::Archived, "Se archiva tal cual"),
    (PlanKind::Seed, "Documento · Semilla"),
    (PlanKind::Outline, "Documento · Escaleta"),
    (PlanKind::State, "Documento · Dónde estamos"),
    (PlanKind::Voice, "Tu voz · se guarda en el espacio"),
    (
        PlanKind::Practice,
        "Tu guía de práctica · se guarda en el espacio",
    ),
    (PlanKind::Graph, "Una raíz por nota"),
    (PlanKind::Guide, "Guía del manuscrito · se archiva tal cual"),
    (
        PlanKind::Decisions,
        "Decisiones de la trama · lo anterior que ya no se cuenta",
    ),
];

/// What a row of the plan becomes, in the words of the kit.
fn plan_detail(kind: PlanKind, types: &[RootType]) -> String {
    if let Some((_, root, words)) = ROOT_DETAILS.iter().find(|(known, _, _)| *known == kind) {
        return words.replace("{}", &type_word(types, root, false));
    }
    DOCUMENT_DETAILS
        .iter()
        .find(|(known, _)| *known == kind)
        .map_or_else(String::new, |(_, words)| (*words).to_owned())
}

/// A conversion that started: it is taken up again unless it ended or its journal was refused.
fn continue_applying(
    state: &mut State,
    space: &Path,
    folder: &str,
    record: &mut Record,
) -> Result<Option<MigrationProblem>, EngineError> {
    let Some(applying) = &mut record.applying else {
        return Ok(None);
    };
    if applying.finished {
        return Ok(None);
    }
    if applying.refused {
        return Ok(Some(MigrationProblem::Failed));
    }
    applying.problem = None;
    migration::save(&mut state.store, space, folder, record)?;
    Ok(None)
}

/// Does the next unit. `Some` holds how many files are converted, `None` that nothing is left.
fn convert_next(state: &mut State, folder: &str) -> Result<Option<u32>, MigrationProblem> {
    let failed = |_: EngineError| MigrationProblem::Failed;
    let space = state.root().map_err(failed)?.to_path_buf();
    let mut record = migration::load(&space, folder).map_err(failed)?;
    let applying = record.applying.as_mut().ok_or(MigrationProblem::Failed)?;
    let units = applying.units.clone();
    let Some(unit) = units.get(applying.next).cloned() else {
        return Ok(None);
    };
    let did = migration::run(&mut state.store, &space, folder, &units, &unit)?;
    applying.created.extend(did.created);
    applying.archived.extend(did.archived);
    applying.written.extend(did.written);
    applying.next += 1;
    applying.current = Some(unit.label);
    let counted = applying.units[..applying.next]
        .iter()
        .filter(|unit| unit.counted())
        .count();
    migration::save(&mut state.store, &space, folder, &record).map_err(failed)?;
    Ok(Some(u32::try_from(counted).unwrap_or(u32::MAX)))
}

fn stop_with(state: &mut State, space: &Path, folder: &str, problem: MigrationProblem) {
    let line = Line::new("conversion", "stopped").id("folder", folder);
    note(Level::Error, line.code(&format!("{problem:?}")));
    if let Ok(mut record) = migration::load(space, folder)
        && let Some(applying) = &mut record.applying
    {
        applying.problem = Some(problem);
        if migration::save(&mut state.store, space, folder, &record).is_err() {
            gave_up("conversion", "journal-not-saved", folder);
        }
    }
}

/// Fills what the plan and the groups call things with the words of the kit.
fn name_in_kit_words(view: &mut Migration) {
    let types = default_root_types();
    for row in &mut view.plan {
        row.detail = plan_detail(row.kind, types);
    }
    for group in &mut view.groups {
        group.label = group_label(group.kind, types);
    }
}

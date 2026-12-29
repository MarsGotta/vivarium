//! Bringing in the author's existing folder, as the app asks for it.

use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, mpsc};
use std::thread;

use super::{Engine, EngineEvent, State, lock};
use crate::ai;
use crate::error::EngineError;
use crate::migration::nfc;
use crate::migration::{
    self, Applying, BibleKind, ConflictChoice, ConflictTexts, FileDecision, GroupDecision,
    GroupKind, Migration, MigrationOffer, MigrationProblem, MigrationReport, PlanKind, Record,
};
use crate::payload::{ReviewStage, RootType};
use crate::store::{self, WriteError};
use crate::trouble_log::{Level, Line, gave_up, note};

impl Engine {
    /// The folders of the space the author can bring in, and the ones whose bringing in was cut off.
    #[must_use]
    pub fn migration_offers(&self) -> Vec<MigrationOffer> {
        let Ok(space) = lock(&self.state).root().map(Path::to_path_buf) else {
            return Vec::new();
        };
        migration::offers(&space, &lock(&self.migrating))
    }

    /// What the interface draws of one folder: its inventory, its plan, the proposal and where the conversion stands.
    ///
    /// # Errors
    /// When the app was not launched on a space or the folder is not in it.
    pub fn migration(&self, folder: &str) -> Result<Migration, EngineError> {
        let space = lock(&self.state).root()?.to_path_buf();
        let mut view = migration::view(&space, folder, &self.kit, &lock(&self.migrating))?;
        self.name_in_kit_words(&mut view);
        Ok(view)
    }

    /// Fills what the plan and the groups call things with the words of the kit.
    fn name_in_kit_words(&self, view: &mut Migration) {
        let types = self.default_root_types();
        for row in &mut view.plan {
            row.detail = plan_detail(row.kind, types);
        }
        for group in &mut view.groups {
            group.label = group_label(group.kind, types);
        }
    }

    /// Asks Claude Code for the proposal through Vivarium's tools and waits for the run to end.
    ///
    /// # Errors
    /// If the folder is not there, another editorial run is active or a worker cannot start.
    pub fn run_migration_proposal(&self, folder: &str) -> Result<ReviewStage, EngineError> {
        let receive = self.begin_proposal(folder)?;
        let stage = receive.recv().map_err(io::Error::other)?;
        if stage == ReviewStage::Done {
            let mut state = lock(&self.state);
            let space = state.root()?.to_path_buf();
            migration::finish_proposal(&mut state.store, &space, folder)?;
        }
        Ok(stage)
    }

    /// Starts the run that proposes, and gives the receiver of how it ends.
    fn begin_proposal(&self, folder: &str) -> Result<mpsc::Receiver<ReviewStage>, EngineError> {
        let mut server = lock(&self.server);
        // What she starts comes first: a preference run in progress steps aside and waits for it.
        server.yield_lessons();
        self.free_to_propose(&server)?;
        let model = self.model_for(crate::settings::Task::Migration)?;
        let mut state = lock(&self.state);
        let space = state.root()?.to_path_buf();
        let agent = self.noted_in_space(model, &space, "migration")?;
        let dir = migration::folder_dir(&space, folder)?;
        let files = migration::start_proposal(&mut state.store, &space, folder, &self.kit)?;
        let directory = store::Directory::open(&dir)?;
        let audit = state.store.review_integrity(directory.clone());
        drop(state);
        let vivarium = self.migration_tools(folder, directory)?;
        let write = self.migration_writer(space, folder.to_owned());
        let (send, receive) = mpsc::channel();
        server.migration = Some(ai::migration::start(
            vivarium,
            agent,
            ai::migration::Run {
                folder: folder.to_owned(),
                files,
                write,
                audit,
                result: send,
            },
        )?);
        Ok(receive)
    }

    /// Only one editorial run at a time.
    fn free_to_propose(&self, server: &super::WorkServer) -> Result<(), EngineError> {
        if self.claude.stopping() || server.agent_active() {
            return Err(EngineError::Invalid(
                "an editorial run is already active".to_owned(),
            ));
        }
        Ok(())
    }

    /// Vivarium's tools for a run that proposes no comments.
    fn migration_tools(
        &self,
        folder: &str,
        directory: store::Directory,
    ) -> Result<ai::Vivarium, EngineError> {
        let refuse: ai::CommentWriter = Arc::new(|_, _, _, _| {
            Err(EngineError::Invalid(
                "a migration proposes no comments".to_owned(),
            ))
        });
        ai::Vivarium::new(
            folder.to_owned(),
            directory,
            self.kit.clone(),
            self.events.clone(),
            self.now.clone(),
            refuse,
        )
        .ok_or_else(|| EngineError::Invalid("the tools could not be made".to_owned()))
    }

    fn migration_writer(&self, space: PathBuf, folder: String) -> ai::migration::Writer {
        let weak = Arc::downgrade(&self.state);
        let kit = self.kit.clone();
        Box::new(move |proposal| {
            let state = weak
                .upgrade()
                .ok_or_else(|| EngineError::Invalid("the engine is closing".to_owned()))?;
            let mut state = lock(&state);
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
        let mut state = lock(&self.state);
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
        let mut state = lock(&self.state);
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
        let mut state = lock(&self.state);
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
        let mut state = lock(&self.state);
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
        let space = lock(&self.state).root()?.to_path_buf();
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
        let mut state = lock(&self.state);
        let space = state.root()?.to_path_buf();
        migration::set_kind(&mut state.store, &space, folder, &self.kit, id, kind)
    }

    /// Says the day a branch was published, or that it is a draft (`Some(None)`). `None` takes the word back.
    ///
    /// # Errors
    /// If the branch is not in the folder or the day is not a date.
    pub fn set_migration_published(
        &self,
        folder: &str,
        id: &str,
        day: Option<Option<String>>,
    ) -> Result<(), EngineError> {
        let mut state = lock(&self.state);
        let space = state.root()?.to_path_buf();
        migration::set_published(&mut state.store, &space, folder, &self.kit, id, day)
    }

    /// Names the work. An empty name takes the choice back.
    ///
    /// # Errors
    /// If the conversion already started or the name is not a title.
    pub fn set_migration_title(&self, folder: &str, title: &str) -> Result<(), EngineError> {
        let mut state = lock(&self.state);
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
            let mut state = lock(&self.state);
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
                let _ = engine.events.send(EngineEvent::MigrationChanged(folder));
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
            return Self::continue_applying(state, space, folder, &mut record);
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

    /// Does the units that are left, one by one, keeping the journal after each.
    fn convert(&self, folder: &str) {
        loop {
            let done = {
                let mut state = lock(&self.state);
                match self.convert_next(&mut state, folder) {
                    Ok(Some(done)) => done,
                    Ok(None) => break,
                    Err(problem) => {
                        let Ok(space) = state.root().map(Path::to_path_buf) else {
                            return;
                        };
                        self.stop_with(&mut state, &space, folder, problem);
                        return;
                    }
                }
            };
            let _ = self
                .events
                .send(EngineEvent::MigrationChanged(folder.to_owned()));
            hold_for_checks(done);
        }
        self.finish_migration(folder);
    }

    /// Does the next unit. `Some` holds how many files are converted, `None` that nothing is left.
    fn convert_next(
        &self,
        state: &mut State,
        folder: &str,
    ) -> Result<Option<u32>, MigrationProblem> {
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

    fn stop_with(&self, state: &mut State, space: &Path, folder: &str, problem: MigrationProblem) {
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

    fn finish_migration(&self, folder: &str) {
        let _recording = lock(&self.recording);
        let mut state = lock(&self.state);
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
            &format!("«{title}»{}", store::BROUGHT_IN),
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
            let _ = self.events.send(EngineEvent::VersionsChanged);
        }
    }

    /// The journal of a conversion that may be undone now.
    fn undoable(&self, space: &Path, folder: &str) -> Result<Applying, EngineError> {
        if lock(&self.migrating).contains(folder) {
            return Err(EngineError::Invalid(
                "the conversion is still running".to_owned(),
            ));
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
        let mut state = lock(&self.state);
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
        let _ = self.events.send(EngineEvent::VersionsChanged);
        let _ = self
            .events
            .send(EngineEvent::MigrationChanged(folder.to_owned()));
        Ok(kept)
    }
}

/// Whether a conversion may be undone: its journal is whole and its version from before is Vivarium's own.
fn check_undo(space: &Path, folder: &str, applying: &Applying) -> Result<(), EngineError> {
    if applying.refused {
        return Err(EngineError::Invalid(
            "the journal of this migration was altered, so nothing is put back".to_owned(),
        ));
    }
    let key = format!("before:{folder}:{}", applying.started_at);
    match &applying.version {
        Some(version) if !store::is_snapshot(space, &key, version) => Err(EngineError::Invalid(
            "the version from before is not one Vivarium made for this migration".to_owned(),
        )),
        _ => Ok(()),
    }
}

/// Saves a named version once the folder is back as it was, over the folders in `scope`.
fn save_version_after_undo(space: &Path, title: &str, key: &str, now: &str, scope: &[String]) {
    let files = migration::files_of(space, scope);
    let scope: Vec<&str> = scope.iter().map(String::as_str).collect();
    store::record_snapshot(
        space,
        &format!("«{title}»{}", store::GONE_BACK),
        key,
        now,
        &scope,
        &files,
    );
}

/// Puts every file back with the bytes the version from before holds, then removes what the conversion made.
/// A file the author edited since is left as it is and given back in the result.
fn restore(
    store: &mut store::Store,
    space: &Path,
    folder: &str,
    version: &str,
    applying: &Applying,
) -> Result<Vec<String>, EngineError> {
    let mut kept = Vec::new();
    for rel in &applying.before_files {
        if !put_back(store, space, version, applying, rel)? {
            kept.push(rel.clone());
        }
    }
    removals(store, space, folder, version, applying, &mut kept)?;
    Ok(kept)
}

/// Removes what the conversion made, but never a file whose bytes are not the ones the conversion wrote, and
/// never the archived original of a file that could not be put back: both stay, and are given back in `kept`.
fn removals(
    store: &mut store::Store,
    space: &Path,
    folder: &str,
    version: &str,
    applying: &Applying,
    kept: &mut Vec<String>,
) -> Result<(), EngineError> {
    let before: BTreeSet<String> = applying.before_files.iter().map(|rel| nfc(rel)).collect();
    let mut made: Vec<(String, Option<String>)> = Vec::new();
    for unit in &applying.units {
        made.extend(unit.writes.iter().map(|write| (write.target.clone(), None)));
        made.extend(unit.moves.iter().map(|from| {
            (
                migration::destination(&applying.units, folder, from),
                Some(from.clone()),
            )
        }));
    }
    made.sort();
    made.dedup();
    for (rel, from) in made
        .iter()
        .filter(|(rel, _)| !before.contains(rel.as_str()))
    {
        let safe = match from {
            Some(from) => archived_original_is_back(space, version, from, rel, kept),
            None => written_as_made(space, applying, rel),
        };
        if safe {
            remove_made(store, &space.join(rel))?;
        } else if space.join(rel).exists() {
            kept.push(rel.clone());
        }
    }
    for (rel, _) in &made {
        remove_empty_parents(space, rel)?;
    }
    Ok(())
}

/// Whether a file of the conversion is still exactly as the conversion wrote it.
fn written_as_made(space: &Path, applying: &Applying, rel: &str) -> bool {
    fs::read(space.join(rel)).map_or(true, |held| {
        applying.written.get(rel) == Some(&store::hash(&held))
    })
}

/// Whether the original an archived file came from is back in its place with its bytes, so that the archived
/// copy is only a copy.
fn archived_original_is_back(
    space: &Path,
    version: &str,
    from: &str,
    archived: &str,
    kept: &[String],
) -> bool {
    if kept.iter().any(|path| path == from) {
        return false;
    }
    let (Some(bytes), Ok(held)) = (
        store::bytes_of(space, version, &space.join(from)),
        fs::read(space.join(archived)),
    ) else {
        return false;
    };
    held == bytes && fs::read(space.join(from)).is_ok_and(|now| now == bytes)
}

/// One file of the version from before, with the bytes it had. False when the author edited it after the
/// conversion and it was left as it is.
fn put_back(
    store: &mut store::Store,
    space: &Path,
    version: &str,
    applying: &Applying,
    rel: &str,
) -> Result<bool, EngineError> {
    let bytes = store::bytes_of(space, version, &space.join(rel))
        .ok_or_else(|| EngineError::SaveFailed(format!("the version from before has no {rel}")))?;
    let path = space.join(rel);
    match fs::read(&path) {
        Ok(held) if held == bytes => Ok(true),
        Ok(held) if applying.written.get(rel) == Some(&store::hash(&held)) => {
            store.write(&path, &bytes, &store::hash(&held))?;
            Ok(true)
        }
        Ok(_) => Ok(false),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            bring_back(store, &path, &bytes).map(|()| true)
        }
        Err(error) => Err(error.into()),
    }
}

/// A file that is gone, made again with the bytes it had.
fn bring_back(store: &mut store::Store, path: &Path, bytes: &[u8]) -> Result<(), EngineError> {
    if let Some(parent) = path.parent() {
        store::create_dir(parent)?;
    }
    Ok(store.create(path, bytes)?)
}

/// A file the conversion made, removed when it is still as it was made.
fn remove_made(store: &mut store::Store, path: &Path) -> Result<(), EngineError> {
    let Ok(held) = fs::read(path) else {
        return Ok(());
    };
    match store.remove(path, &store::hash(&held)) {
        Ok(()) | Err(WriteError::Changed) => Ok(()),
        Err(WriteError::Io(error)) => Err(error.into()),
    }
}

/// The folders a removed file leaves empty, up to the space.
fn remove_empty_parents(space: &Path, rel: &str) -> Result<(), EngineError> {
    let mut dir = space.join(rel).parent().map(Path::to_path_buf);
    while let Some(folder) = dir.filter(|folder| folder != space && folder.starts_with(space)) {
        if !store::remove_empty_dir(&folder)? {
            break;
        }
        dir = folder.parent().map(Path::to_path_buf);
    }
    Ok(())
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

/// A word of a root type of the kit: its label, or its plural.
fn type_word(types: &[RootType], id: &str, plural: bool) -> String {
    types
        .iter()
        .find(|kind| kind.id == id)
        .map_or_else(String::new, |kind| {
            if plural {
                kind.plural.clone()
            } else {
                kind.label.clone()
            }
        })
}

/// What a row of the plan becomes when it is a root, in the words of the kit: the type of the root and
/// whether the file makes one root or one for each pair or section.
const ROOT_DETAILS: [(PlanKind, &str, &str); 7] = [
    (PlanKind::Character, "Character", "Raíz · {}"),
    (
        PlanKind::Relationships,
        "Relationship",
        "Una raíz {} por pareja",
    ),
    (PlanKind::Secrets, "Secret", "Raíz · {}"),
    (PlanKind::Place, "Place", "Raíz · {}"),
    (PlanKind::Object, "Object", "Raíz · {}"),
    (PlanKind::Reference, "Reference", "Raíz · {}"),
    (PlanKind::Cast, "Character", "Una raíz {} por sección"),
];

/// What a row of the plan becomes when it is not a root.
const DOCUMENT_DETAILS: [(PlanKind, &str); 12] = [
    (PlanKind::Branches, "Ramas"),
    (PlanKind::Document, "Documento del árbol"),
    (
        PlanKind::Skill,
        "Skill de la autora · manda sobre la especie",
    ),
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

/// What the kit calls a group of the proposal.
fn group_label(kind: GroupKind, types: &[RootType]) -> String {
    match kind {
        GroupKind::Characters => type_word(types, "Character", true),
        GroupKind::Relationships => type_word(types, "Relationship", true),
        GroupKind::Secrets => type_word(types, "Secret", true),
        GroupKind::Branches => "Ramas".to_owned(),
        GroupKind::Bible => "Biblia".to_owned(),
        GroupKind::Graph => "Notas del grafo".to_owned(),
        GroupKind::Documents => "Documentos".to_owned(),
    }
}

/// Saves the named version of the folder as it is, before anything is converted.
/// The title the work had when the conversion started, as the names of its versions say.
fn work_title_of(applying: &Applying, folder: &str) -> String {
    if applying.title.is_empty() {
        vivarium_core::work_title(folder)
    } else {
        applying.title.clone()
    }
}

/// What git never needs to hold of an author's space: the finder's litter, lock files and the caches
/// Vivarium rebuilds (its index). What else lives under `.vivarium/` is hers and is versioned.
const IGNORED: &str =
    ".DS_Store\n*.sqlite\n*.sqlite-journal\n*.sqlite-wal\n*.sqlite-shm\nlock\n*.lock\n";

/// The first version of a space that is brought in holds every file of the author, with a `.gitignore`
/// for what is not hers to keep. Taken once: a later call finds it already made.
fn track_the_space(space: &Path, started_at: &str, kept_hidden: &[String]) -> Option<String> {
    store::create_if_absent(&space.join(".gitignore"), IGNORED.as_bytes()).ok()?;
    let listed: Vec<String> = store::tracked_files(space, &[])?
        .into_iter()
        .filter(|rel| tracked_by_the_first_version(rel, kept_hidden))
        .collect();
    let files: Vec<store::SavedFile> = listed
        .iter()
        .filter_map(|rel| {
            let path = space.join(rel);
            let meta = std::fs::symlink_metadata(&path).ok()?;
            let bytes = if meta.is_file() {
                std::fs::read(&path).ok()?
            } else {
                return None;
            };
            Some(store::SavedFile::new(&path, bytes))
        })
        .collect();
    let scope: std::collections::BTreeSet<String> = listed
        .iter()
        .map(|rel| match rel.split_once('/') {
            Some((top, _)) => format!("{top}/"),
            None => rel.clone(),
        })
        .collect();
    let scope: Vec<&str> = scope.iter().map(String::as_str).collect();
    store::record_snapshot(
        space,
        "Antes de traer el espacio",
        "before:space",
        started_at,
        &scope,
        &files,
    )
}

/// The hidden folders the kit says the author keeps her lists in, each ending in `/`: they are hers, and
/// go into the first version whole (what is ignored, such as a lock file, stays out).
pub(super) fn hidden_folders(files: &[String]) -> Vec<String> {
    files
        .iter()
        .filter_map(|file| file.rsplit_once('/'))
        .filter(|(dir, _)| dir.split('/').any(|part| part.starts_with('.')))
        .map(|(dir, _)| format!("{dir}/"))
        .collect()
}

/// The `.gitignore` the first conversion made goes with the last one that is undone, when it is still as it
/// was made and no other conversion is left: the space is as it was. Whether it was removed.
fn remove_the_ignore_it_made(store: &mut store::Store, space: &Path) -> bool {
    let path = space.join(".gitignore");
    let others = space.join(".vivarium/migration").exists();
    let Ok(held) = fs::read(&path) else {
        return false;
    };
    held == IGNORED.as_bytes() && !others && store.remove(&path, &store::hash(&held)).is_ok()
}

/// Whether a file of the space goes into its first version: nothing hidden (a key, an editor's settings)
/// except the files the kit says the author keeps in a hidden folder, and at the top of the space only the
/// Markdown and the space's own settings, never a stray file.
fn tracked_by_the_first_version(rel: &str, kept_hidden: &[String]) -> bool {
    let hidden = rel.split('/').any(|part| part.starts_with('.'));
    if hidden {
        return rel == ".gitignore"
            || kept_hidden
                .iter()
                .any(|kept| rel.contains(&format!("/{kept}")));
    }
    rel.contains('/') || rel.ends_with(".md") || rel.ends_with(".yml")
}

pub(super) fn save_version_before(
    space: &Path,
    folder: &str,
    source: Option<&str>,
    title: &str,
    started_at: &str,
    kept_hidden: &[String],
) -> Option<String> {
    track_the_space(space, started_at, kept_hidden)?;
    let scope = migration::scope_of(folder, source);
    let scope: Vec<&str> = scope.iter().map(String::as_str).collect();
    store::record_snapshot(
        space,
        &format!("{}«{title}»", store::BEFORE_BRING_IN),
        &format!("before:{folder}:{started_at}"),
        started_at,
        &scope,
        &migration::files_of(space, &migration::scope_of(folder, source)),
    )
}

/// What the conversion moved from beside its folder (the voice, the guide, a README): it is gone from where
/// it was, and back there when the conversion is undone.
fn moved_from_beside(folder: &str, applying: &Applying) -> Vec<String> {
    let rewritten = applying
        .units
        .iter()
        .flat_map(|unit| &unit.writes)
        .filter(|write| matches!(write.make, migration::Make::Rewrite { .. }))
        .map(|write| &write.target);
    applying
        .archived
        .iter()
        .chain(rewritten)
        .filter(|rel| !rel.starts_with(&format!("{folder}/")))
        .filter(|rel| {
            !applying
                .source
                .as_deref()
                .is_some_and(|source| rel.starts_with(source))
        })
        .flat_map(|rel| {
            // Where it went, in the archive of the whole space, is a file the version after holds.
            [
                rel.clone(),
                migration::destination(&applying.units, folder, rel),
            ]
        })
        .collect()
}

/// Every file the conversion may move: the ones in the folder it converts, and the originals it moves from
/// beside it (the author's voice and guide, a README), which are put back too when it is undone.
pub(super) fn before_files_of(
    space: &Path,
    folder: &str,
    source: Option<&str>,
    units: &[migration::Unit],
) -> Vec<String> {
    let mut files: Vec<String> = migration::files_of(space, &migration::scope_of(folder, source))
        .iter()
        .filter_map(|file| migration::relative_to(space, file))
        .collect();
    let inside = |rel: &str| {
        rel.starts_with(&format!("{folder}/"))
            || source.is_some_and(|source| rel.starts_with(source))
    };
    let rewritten = units
        .iter()
        .flat_map(|unit| &unit.writes)
        .filter(|write| matches!(write.make, migration::Make::Rewrite { .. }))
        .map(|write| &write.target);
    for rel in units.iter().flat_map(|unit| &unit.moves).chain(rewritten) {
        if !inside(rel) && space.join(rel).is_file() && !files.contains(rel) {
            files.push(rel.clone());
        }
    }
    files
}

/// What the final report will say, counted from what the conversion is going to make.
fn report_of(folder: &str, built: &migration::Built) -> MigrationReport {
    let under = |prefix: &str| {
        let prefix = format!("{folder}/{prefix}/");
        let count = built
            .units
            .iter()
            .flat_map(|unit| &unit.writes)
            .filter(|write| {
                write.target.starts_with(&prefix) && !write.target.ends_with("/notes.md")
            })
            .count();
        u32::try_from(count).unwrap_or(u32::MAX)
    };
    MigrationReport {
        roots: under("roots"),
        branches: under("branches"),
        drafts: built.drafts,
        by_hand: built.by_hand.clone(),
        unresolved_links: built.unresolved.clone(),
    }
}

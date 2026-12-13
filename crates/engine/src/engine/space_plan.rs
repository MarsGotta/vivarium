//! Bringing in the whole author space: the plan that says which works the folder holds, with the kit and
//! the name each one gets and the name of the space, what the author decides in it, and the conversion
//! of the works made of texts, which goes through the same journal as any other.

use std::io;
use std::path::Path;

use super::{Engine, State, lock};
use crate::error::EngineError;
use crate::migration::{
    self, Applying, MigrationProblem, MigrationReport, Resolved, SpacePlan, SpaceRecord, WorkHow,
};
use crate::store::{self, WriteError};

fn invalid(why: &str) -> EngineError {
    EngineError::Invalid(why.to_owned())
}

/// A name of a space or a work as the author writes it: one line of at most `most` characters.
fn clean(name: &str, most: usize) -> Result<String, EngineError> {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.is_empty() || name.chars().count() > most || name.chars().any(char::is_control) {
        return Err(invalid("that is not a name"));
    }
    Ok(name)
}

impl Engine {
    /// What the whole space holds that can be brought in, and what is asked of the author before it is.
    /// Nothing is written.
    ///
    /// # Errors
    /// When the app was not launched on a space.
    pub fn space_plan(&self) -> Result<SpacePlan, EngineError> {
        let space = lock(&self.state).root()?.to_path_buf();
        Ok(self.planned(&space)?.0)
    }

    fn planned(
        &self,
        space: &Path,
    ) -> Result<(SpacePlan, Vec<Resolved>, SpaceRecord), EngineError> {
        let record = migration::load_space(space)?;
        let (mut plan, resolved) = migration::resolve_space(space, &record, |folder| {
            migration::novel_title(space, folder)
        });
        let running = lock(&self.migrating).clone();
        for work in &mut plan.works {
            if let Ok(held) = migration::load(space, &work.id)
                && held.applying.is_some()
            {
                work.stage = migration::view(space, &work.id, &self.kit, &running)
                    .ok()
                    .map(|view| view.stage);
            }
        }
        Ok((plan, resolved, record))
    }

    fn decide_in_plan(
        &self,
        decide: impl FnOnce(&SpacePlan, &mut SpaceRecord) -> Result<(), EngineError>,
    ) -> Result<(), EngineError> {
        let mut state = lock(&self.state);
        let space = state.root()?.to_path_buf();
        let (plan, _, mut record) = self.planned(&space)?;
        if record.applied && plan.works.iter().all(|work| !work.included) {
            return Err(invalid("the plan was applied"));
        }
        decide(&plan, &mut record)?;
        migration::save_space(&mut state.store, &space, &record)
    }

    /// Names the space. An empty name takes the choice back.
    ///
    /// # Errors
    /// If the name is not one line of at most sixty characters.
    pub fn set_space_name(&self, name: &str) -> Result<(), EngineError> {
        let name = if name.trim().is_empty() {
            None
        } else {
            Some(clean(name, 60)?)
        };
        self.decide_in_plan(|_, record| {
            record.name = name;
            Ok(())
        })
    }

    /// Chooses the kit of a work of the plan. `None` takes the choice back.
    ///
    /// # Errors
    /// If there is no such work in the plan or no such kit.
    pub fn set_work_kit(&self, source: &str, kit: Option<String>) -> Result<(), EngineError> {
        self.decide_in_plan(|plan, record| {
            if plan
                .works
                .iter()
                .all(|work| work.source != source || work.how == WorkHow::Novel)
            {
                return Err(EngineError::NotFound(source.to_owned()));
            }
            if kit
                .as_deref()
                .is_some_and(|id| crate::kit::kit_data(id).is_none())
            {
                return Err(invalid("there is no such kit"));
            }
            record.choose_kit(source, kit);
            Ok(())
        })
    }

    /// Names a work of the plan. An empty name takes the choice back.
    ///
    /// # Errors
    /// If there is no such work in the plan or the name is not one line of at most two hundred characters.
    pub fn set_work_title(&self, source: &str, title: &str) -> Result<(), EngineError> {
        let title = if title.trim().is_empty() {
            None
        } else {
            Some(clean(title, 200)?)
        };
        self.decide_in_plan(|plan, record| {
            if plan.works.iter().all(|work| work.source != source) {
                return Err(EngineError::NotFound(source.to_owned()));
            }
            record.choose_title(source, title);
            Ok(())
        })
    }

    /// Brings a work of the plan in, or leaves it out. `None` takes the choice back.
    ///
    /// # Errors
    /// If there is no such work in the plan, or it is the folder in the author's own format.
    pub fn set_work_included(
        &self,
        source: &str,
        included: Option<bool>,
    ) -> Result<(), EngineError> {
        self.decide_in_plan(|plan, record| {
            if plan
                .works
                .iter()
                .all(|work| work.source != source || work.how == WorkHow::Novel)
            {
                return Err(EngineError::NotFound(source.to_owned()));
            }
            record.include(source, included);
            Ok(())
        })
    }

    /// Says what happens to two files that may be the same text: the one left out, or `both` to bring
    /// them both in. `None` takes the decision back.
    ///
    /// # Errors
    /// If the two files are not a pair of the plan, or the decision names neither of them.
    pub fn decide_duplicate(
        &self,
        first: &str,
        second: &str,
        decision: Option<String>,
    ) -> Result<(), EngineError> {
        self.decide_in_plan(|plan, record| {
            if plan
                .duplicates
                .iter()
                .all(|pair| pair.first != first || pair.second != second)
            {
                return Err(EngineError::NotFound(format!("{first}|{second}")));
            }
            if decision
                .as_deref()
                .is_some_and(|said| said != first && said != second && said != "both")
            {
                return Err(invalid("that decision names neither file"));
            }
            record.decide_duplicate(&format!("{first}|{second}"), decision);
            Ok(())
        })
    }

    /// Applies the plan: names the space and starts the conversion of every work made of texts, each one
    /// with the version from before it and its own way back. The folder in the author's own format goes
    /// through its own proposal afterwards.
    ///
    /// # Errors
    /// If the plan still asks something of the author.
    pub fn bring_in_space(&self) -> Result<Option<MigrationProblem>, EngineError> {
        let ids = match self.prepare_space()? {
            Ok(ids) => ids,
            Err(problem) => return Ok(Some(problem)),
        };
        for id in &ids {
            if let Some(problem) = self.apply_migration(id)? {
                return Ok(Some(problem));
            }
        }
        let _ = self.events.send(super::EngineEvent::SpaceChanged);
        Ok(None)
    }

    /// Everything that is written before the conversions run: the name of the space and the journal of
    /// each work. Nothing is written when a work cannot be made.
    fn prepare_space(&self) -> Result<Result<Vec<String>, MigrationProblem>, EngineError> {
        let _recording = lock(&self.recording);
        let mut state = lock(&self.state);
        let space = state.root()?.to_path_buf();
        let (plan, resolved, mut record) = self.planned(&space)?;
        if !plan.ready {
            return Err(invalid("the plan still asks something of the author"));
        }
        let mut works: Vec<(&Resolved, Vec<migration::Unit>)> = resolved
            .iter()
            .filter(|made| made.work.included && made.work.how != WorkHow::Novel)
            .map(|made| (made, migration::short_units(made)))
            .collect();
        archive_the_readmes(&space, &mut works);
        let novels: Vec<&str> = resolved
            .iter()
            .filter(|made| made.work.how == WorkHow::Novel)
            .map(|made| made.work.source.as_str())
            .collect();
        relink_the_space(&space, &novels, &mut works);
        if let Some(problem) = cannot_be_made(&space, &works) {
            return Ok(Err(problem));
        }
        self.begin(&mut state, &space, &plan, works, &mut record)
    }

    /// Names the space and makes the journal of each work, and keeps that the plan was applied.
    fn begin(
        &self,
        state: &mut State,
        space: &Path,
        plan: &SpacePlan,
        works: Vec<(&Resolved, Vec<migration::Unit>)>,
        record: &mut SpaceRecord,
    ) -> Result<Result<Vec<String>, MigrationProblem>, EngineError> {
        if plan.name.source != migration::NameSource::Existing {
            write_name(state, space, &plan.name.value)?;
        }
        let ids = self.prepare_works(state, space, works)?;
        if ids.is_ok() {
            record.applied = true;
            migration::save_space(&mut state.store, space, record)?;
        }
        Ok(ids)
    }

    /// The journal of each work, in turn, and the ids of the works that will be converted.
    fn prepare_works(
        &self,
        state: &mut State,
        space: &Path,
        works: Vec<(&Resolved, Vec<migration::Unit>)>,
    ) -> Result<Result<Vec<String>, MigrationProblem>, EngineError> {
        let mut ids = Vec::new();
        for (made, units) in works {
            if let Some(problem) = self.prepare_short(state, space, made, units)? {
                return Ok(Err(problem));
            }
            ids.push(made.work.id.clone());
        }
        Ok(Ok(ids))
    }

    /// The journal of a work made of texts: the version from before it, then the units.
    fn prepare_short(
        &self,
        state: &mut State,
        space: &Path,
        made: &Resolved,
        units: Vec<migration::Unit>,
    ) -> Result<Option<MigrationProblem>, EngineError> {
        let id = made.work.id.as_str();
        let source = made.source();
        let started_at = (self.now)();
        let Some(version) = super::migration::save_version_before(
            space,
            id,
            source.as_deref(),
            &made.work.title,
            &started_at,
            &super::migration::hidden_folders(&self.kit.bring_in.retired.files),
        ) else {
            return Ok(Some(MigrationProblem::Failed));
        };
        let before_files = super::migration::before_files_of(space, id, source.as_deref(), &units);
        let under = |prefix: &str| {
            let prefix = format!("{id}/{prefix}/");
            let count = units
                .iter()
                .flat_map(|unit| &unit.writes)
                .filter(|write| write.target.starts_with(&prefix))
                .count();
            u32::try_from(count).unwrap_or(u32::MAX)
        };
        let report = MigrationReport {
            roots: 0,
            branches: under("branches"),
            drafts: 0,
            by_hand: Vec::new(),
            unresolved_links: Vec::new(),
        };
        store::create_dir(&space.join(id)).map_err(|error: io::Error| EngineError::from(error))?;
        let mut held = migration::load(space, id)?;
        held.applying = Some(Applying {
            started_at,
            title: made.work.title.clone(),
            version: Some(version),
            source,
            before_files,
            report: Some(report),
            units,
            ..Applying::default()
        });
        migration::save(&mut state.store, space, id, &held)?;
        Ok(None)
    }
}

/// The README of a folder the works came out of describes a place that is not there any more: it goes to the
/// archive of the first work that came out of that folder.
fn archive_the_readmes(space: &Path, works: &mut [(&Resolved, Vec<migration::Unit>)]) {
    let mut done: Vec<String> = Vec::new();
    for (made, units) in works.iter_mut() {
        let Some((dir, _)) = made.work.source.rsplit_once('/') else {
            continue;
        };
        let readme = format!("{dir}/README.md");
        if done.contains(&readme) || !space.join(&readme).is_file() {
            continue;
        }
        done.push(readme.clone());
        units.insert(
            0,
            migration::Unit {
                label: format!("Archivado · {readme}"),
                to: vec![format!(
                    "{}/archive/{}-readme.md",
                    made.work.id,
                    slug_of(dir)
                )],
                moves: vec![readme],
                writes: Vec::new(),
            },
        );
    }
}

/// The files of hers that stay and point at something these works move follow it: their links are made once
/// every work is known, and go in the journal of the first one.
fn relink_the_space(
    space: &Path,
    novels: &[&str],
    works: &mut [(&Resolved, Vec<migration::Unit>)],
) {
    let all: Vec<migration::Unit> = works.iter().flat_map(|(_, units)| units.clone()).collect();
    let mut files = Vec::new();
    migration::collect_markdown(space, "", "", &mut files);
    // A folder that is brought in on its own keeps its originals as they are until it is.
    files.retain(|file| {
        !novels
            .iter()
            .any(|novel| file.starts_with(&format!("{novel}/")))
    });
    let made = migration::relinks(space, "", &files, &all);
    if let Some((_, units)) = works.first_mut() {
        units.extend(made);
    }
}

/// A folder name as a file name: its last part.
fn slug_of(dir: &str) -> String {
    dir.rsplit('/').next().unwrap_or(dir).to_owned()
}

/// Why the works cannot be made: a path that is not a plain path inside the space, a file in the way, or a
/// space that keeps no versions to go back to.
fn cannot_be_made(
    space: &Path,
    works: &[(&Resolved, Vec<migration::Unit>)],
) -> Option<MigrationProblem> {
    let plain = |made: &Resolved| {
        migration::inside(space, &made.work.id)
            && made
                .moves()
                .iter()
                .all(|from| migration::inside(space, from))
    };
    if works
        .iter()
        .any(|(made, units)| !plain(made) || migration::conflicts(space, units))
    {
        return Some(MigrationProblem::Conflict);
    }
    (!works.is_empty() && !store::keeps(space)).then_some(MigrationProblem::NoVersions)
}

/// Writes the name of the space in its `vivarium.yml`, keeping every other line as it was.
fn write_name(state: &mut State, space: &Path, name: &str) -> Result<(), EngineError> {
    let path = space.join("vivarium.yml");
    match std::fs::read(&path) {
        Ok(held) => {
            let source = String::from_utf8(held.clone())
                .map_err(|_| invalid("the space's marker is not text"))?;
            let made = crate::space::with_name(&source, name);
            if made != source {
                state
                    .store
                    .write(&path, made.as_bytes(), &store::hash(&held))
                    .map_err(|error| match error {
                        WriteError::Changed => EngineError::ExternalEditConflict,
                        WriteError::Io(error) => error.into(),
                    })?;
            }
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            let made = crate::space::with_name("", name);
            state.store.create(&path, made.as_bytes())?;
        }
        Err(error) => return Err(error.into()),
    }
    Ok(())
}

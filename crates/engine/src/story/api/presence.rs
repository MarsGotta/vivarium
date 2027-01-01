//! Who is present in a scene, as the author asks the fast model to check it and decides what it
//! proposes: what a check would read, the check itself (stoppable, on demand only), the proposals
//! waiting for the author, and accepting or setting one aside.

use std::path::Path;
use std::sync::{Arc, mpsc};

use vivarium_core::Document;

use crate::base::error::EngineError;
use crate::engine::{Engine, State, lock_state};
use crate::kit;
use crate::kit::templates::root_types_of;
use crate::roots;
use crate::store::{self, Directory};
use crate::story::index::{Mentions, Relation};
use crate::story::presence::{
    self, Accepted, Character, Held, Place, Plan, PresenceChoice, PresencePreview,
    PresenceProposal, PresenceScope, Reading, Verdict, character, characters, hash, rewrite_closed,
    scene_text, scene_with, write_closed,
};
use crate::team::api::room::Lane;
use crate::team::assistants::Task;
use crate::team::payload::ReviewStage;
use crate::team::proposals;
use crate::team::runs::{Ending, Errand, Launch};
use crate::text::scenes;
use crate::tree::opened::OpenedWork;
use crate::writing::api::scenes as engine_scenes;
use crate::writing::open_part::Open;

impl Engine {
    /// What a check of `scope` would read: how many scenes of how many parts. Nothing is asked of the
    /// AI and nothing is written.
    ///
    /// # Errors
    /// If the work, the part or the relationship is not there.
    pub fn presence_preview(
        &self,
        work_id: &str,
        scope: &PresenceScope,
    ) -> Result<PresencePreview, EngineError> {
        let plan = self.presence_plan(work_id, scope)?;
        Ok(PresencePreview {
            scenes: u32::try_from(plan.scenes.len()).unwrap_or(u32::MAX),
            parts: u32::try_from(plan.parts().len()).unwrap_or(u32::MAX),
            characters: u32::try_from(plan.characters.len()).unwrap_or(u32::MAX),
        })
    }

    pub(crate) fn presence_plan(
        &self,
        work_id: &str,
        scope: &PresenceScope,
    ) -> Result<Plan, EngineError> {
        let (space, work) = {
            let state = self.state();
            (state.root()?.to_owned(), state.work(work_id)?)
        };
        self.refresh_mentions(&work, work_id);
        let directory = Directory::open(&work)?;
        let kit = self.work_kit(&work);
        let opened = OpenedWork::with_kit(directory.clone(), &kit);
        let catalogue = roots::catalogue(&work, opened.root_types())?;
        let parts = scenes::read_parts(&opened);
        let reading = Reading {
            space,
            mentions: Mentions::read(&work, self.root_names(&work)?)?,
            aside: presence::SetAside::read(&directory),
            labels: parts
                .iter()
                .map(|part| (part.branch_id.clone(), part.label.clone()))
                .collect(),
            work: opened,
            parts,
        };
        // A character the author keeps from the team is not looked for: the check would name it.
        let goes = |found: &Character| !roots::kept_from_team(&directory, &found.id);
        match scope {
            PresenceScope::Part { branch } => {
                let mut characters = characters(&catalogue);
                characters.retain(goes);
                reading.part(characters, branch)
            }
            PresenceScope::Relation { root } => {
                let members = self.relation_members(&work, &directory, root)?;
                let both: Vec<Character> = members
                    .iter()
                    .filter_map(|member| catalogue.roots.iter().find(|root| root.id == *member))
                    .map(character)
                    .collect();
                if !both.iter().all(goes) {
                    return Ok(reading.plan(Vec::new()));
                }
                Ok(reading.relation(both, &members))
            }
        }
    }

    /// The two members of a relationship.
    fn relation_members(
        &self,
        work: &Path,
        directory: &Directory,
        root_id: &str,
    ) -> Result<Vec<String>, EngineError> {
        roots::live_id(directory, root_id)
            .zip(kit::preparation(self.kit_for(work)))
            .and_then(|(id, config)| {
                roots::relation_pairs(directory, &root_types_of(work), &config)
                    .into_iter()
                    .find(|(found, _)| *found == id)
            })
            .and_then(|(id, members)| Relation::new(&id, &members))
            .map(|relation| relation.members)
            .ok_or_else(|| EngineError::NotFound(root_id.to_owned()))
    }

    /// Asks the fast model who is present in the scenes of `scope`, through Vivarium's tools, and waits
    /// for the run to end. What it proposes waits for the author in `presence_proposals`.
    ///
    /// # Errors
    /// If the scope is not there, another editorial run is active or a worker cannot start.
    pub fn check_presence(
        &self,
        work_id: &str,
        scope: &PresenceScope,
    ) -> Result<ReviewStage, EngineError> {
        let Some(receive) = self.start_presence(work_id, scope)? else {
            return Ok(ReviewStage::Done);
        };
        Ok(receive.recv().map_err(std::io::Error::other)?)
    }

    /// Stops the check that is running, if any.
    pub fn stop_presence(&self) {
        self.stop_run(|server| server.runs.of(&Lane::Presence));
    }

    fn start_presence(
        &self,
        work_id: &str,
        scope: &PresenceScope,
    ) -> Result<Option<mpsc::Receiver<ReviewStage>>, EngineError> {
        let mut server = self.room_for_a_run()?;
        let vivarium = server.tools(work_id)?.clone();
        let plan = self.presence_plan(work_id, scope)?;
        if plan.scenes.is_empty() {
            return Ok(None);
        }
        let work = vivarium.directory().clone();
        let model = self.model_for_work(Task::Presence, &work)?;
        let audit = self.state().store.review_integrity(work.clone());
        let focus = match scope {
            PresenceScope::Relation { .. } => {
                plan.characters.iter().map(|c| c.id.clone()).collect()
            }
            PresenceScope::Part { .. } => Vec::new(),
        };
        let assistant = self
            .assistant_for(model, &work)
            .noting(self.task_note(&work, "presence", ""));
        let errand = Errand::Presence(proposals::PresenceScope {
            prompt: plan.prompt(&focus),
            branches: plan.parts().into_iter().map(str::to_owned).collect(),
            write: self.presence_writer(&work, plan),
        });
        let launch = Launch {
            errand,
            audit,
            ending: Ending::Nothing,
        };
        server.runs.start(vivarium, assistant, launch).map(Some)
    }

    /// Judges and keeps what the model proposes: only what the scenes' saved text and the work's
    /// characters support.
    pub(crate) fn presence_writer(
        &self,
        work: &Directory,
        plan: Plan,
    ) -> proposals::PresenceWriter {
        let weak = Arc::downgrade(&self.state);
        let work = work.clone();
        Box::new(move |asked| propose(&weak, &work, &plan, asked))
    }

    /// What the AI proposed that the author has not decided, for a relationship, a part or the whole
    /// work. A proposal about a scene whose text changed since is not shown.
    ///
    /// # Errors
    /// If the work is not there.
    pub fn presence_proposals(
        &self,
        work_id: &str,
        scope: Option<&PresenceScope>,
    ) -> Result<Vec<PresenceProposal>, EngineError> {
        let work = self.work(work_id)?;
        let directory = Directory::open(&work)?;
        let kit = self.work_kit(&work);
        let catalogue = roots::catalogue(&work, &root_types_of(&work))?;
        let members = match scope {
            Some(PresenceScope::Relation { root }) => {
                Some(self.relation_members(&work, &directory, root)?)
            }
            _ => None,
        };
        let parts = scenes::read_parts(&OpenedWork::with_kit(directory.clone(), &kit));
        let mut shown = Vec::new();
        for found in presence::held(&directory) {
            let wanted = match scope {
                Some(PresenceScope::Part { branch }) => found.branch == *branch,
                Some(PresenceScope::Relation { .. }) => members
                    .as_ref()
                    .is_some_and(|members| members.contains(&found.root)),
                None => true,
            };
            let part = parts.iter().find(|part| part.branch_id == found.branch);
            let scene = part.and_then(|part| scene_with(part, &found.scene));
            let name = catalogue.roots.iter().find(|root| root.id == found.root);
            if let (true, Some(part), Some(scene), Some(name)) = (wanted, part, scene, name) {
                shown.push(PresenceProposal {
                    branch_id: found.branch,
                    part: part.label.clone(),
                    scene: scene.info.index,
                    scene_hash: found.scene,
                    root: found.root,
                    name: name.name.clone(),
                    evidence: found.evidence,
                });
            }
        }
        Ok(shown)
    }

    /// The author accepts a proposal: the character is written in the scene's marker as present
    /// because the AI said so and she agreed, and from then on the relationships count the scene.
    ///
    /// # Errors
    /// If the proposal or its scene is gone, the part's text is locked, or it cannot be written.
    pub fn accept_presence(
        &self,
        work_id: &str,
        choice: &PresenceChoice,
    ) -> Result<(), EngineError> {
        let mut hold = self.hold(work_id)?;
        let (state, directory) = hold.parts();
        let found = accepted_scene(directory.path(), directory, choice, &mut state.store)?;
        match state.editing(work_id, &choice.branch_id) {
            Ok((open, store)) => write_open(store, open, directory.path(), &found)?,
            Err(_) => write_closed(&mut state.store, directory, choice, &found)?,
        }
        presence::settle(&mut state.store, directory, choice, false)
    }

    /// The author says whether a character is in a scene, over what the names show: it goes in the
    /// scene's marker, beside the list she wrote and what she accepted from the AI, and the
    /// relationships count the scene (or leave it out) from then on. With `None` the names decide again.
    ///
    /// # Errors
    /// If the part or the scene is gone, the part is locked, or it cannot be written.
    pub fn set_scene_presence(
        &self,
        work_id: &str,
        branch_id: &str,
        scene: u32,
        root: &str,
        said: Option<bool>,
    ) -> Result<(), EngineError> {
        if !Path::new(branch_id).starts_with("branches") {
            return Err(EngineError::NotFound(branch_id.to_owned()));
        }
        let mut hold = self.hold(work_id)?;
        let (state, directory) = hold.parts();
        let name = character_name(directory.path(), root)?;
        let said = said.map(|there| {
            if there {
                vivarium_core::Said::There
            } else {
                vivarium_core::Said::NotThere
            }
        });
        let change = |document: &Document| scenes::set_said(document, scene as usize, &name, said);
        let part = (work_id, branch_id);
        rewrite_branch(state, (directory.path(), directory), part, change)?;
        let directory = directory.clone();
        drop(hold);
        self.refresh_mentions(directory.path(), work_id);
        Ok(())
    }

    /// The author sets a proposal aside: it is not offered again for the same text of the scene.
    ///
    /// # Errors
    /// If the work is not there or nothing can be written.
    pub fn dismiss_presence(
        &self,
        work_id: &str,
        choice: &PresenceChoice,
    ) -> Result<(), EngineError> {
        let mut hold = self.hold(work_id)?;
        let (state, directory) = hold.parts();
        presence::settle(&mut state.store, directory, choice, true)
    }
}

/// One proposal of the model: refused with its reason, dropped, or kept for the author.
fn propose(
    state: &std::sync::Weak<std::sync::Mutex<State>>,
    work: &Directory,
    plan: &Plan,
    asked: proposals::Presence,
) -> Result<proposals::PresenceOutcome, EngineError> {
    let at = usize::try_from(asked.scene).unwrap_or(usize::MAX);
    if !plan.scenes.contains(&(asked.branch.clone(), at)) {
        return Err(EngineError::Invalid(
            "that scene is not one of the scenes you were asked to check".to_owned(),
        ));
    }
    let (text, scene_hash) = scene_text(work, &asked.branch, at)?;
    let place = Place {
        text: &text,
        covered: plan
            .covered
            .contains(&(asked.branch.clone(), at, asked.root.clone())),
        dismissed: presence::SetAside::read(work).has(&asked.branch, &scene_hash, &asked.root),
    };
    match presence::judge(&asked.root, &asked.evidence, &plan.characters, &place)? {
        Verdict::Covered => Ok(proposals::PresenceOutcome::Covered),
        Verdict::Dismissed => Ok(proposals::PresenceOutcome::Dismissed),
        Verdict::Keep => {
            let state = state
                .upgrade()
                .ok_or_else(|| EngineError::Invalid("the engine is closing".to_owned()))?;
            let mut state = lock_state(&state);
            let _files = store::review::lock_at(work)?;
            let held = Held {
                branch: asked.branch,
                scene: scene_hash,
                root: asked.root,
                evidence: asked
                    .evidence
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" "),
            };
            presence::keep(&mut state.store, work, held)?;
            Ok(proposals::PresenceOutcome::Queued)
        }
    }
}

/// Writes the accepted name into the part in the editor, as one more change of the editor's own text.
fn write_open(
    store: &mut store::Store,
    open: &mut Open,
    work: &Path,
    found: &Accepted,
) -> Result<(), EngineError> {
    rewrite_open(store, open, work, |document| {
        scenes::accept_present(document, found.at, &found.name)
    })
}

/// Changes a part with the text `change` gives: in the editor when it is the open one, on disk when not.
pub(crate) fn rewrite_branch(
    state: &mut State,
    (work, directory): (&Path, &Directory),
    (work_id, branch_id): (&str, &str),
    change: impl FnOnce(&Document) -> Result<String, EngineError>,
) -> Result<(), EngineError> {
    if let Ok((open, store)) = state.editing(work_id, branch_id) {
        return rewrite_open(store, open, work, change);
    }
    let bytes = directory
        .read(Path::new(branch_id))
        .map_err(|_| EngineError::NotFound(branch_id.to_owned()))?;
    rewrite_closed(&mut state.store, directory, (branch_id, &bytes), change)
}

/// Changes the part in the editor with the text `change` gives, as one more change of the editor's text.
fn rewrite_open(
    store: &mut store::Store,
    open: &mut Open,
    work: &Path,
    change: impl FnOnce(&Document) -> Result<String, EngineError>,
) -> Result<(), EngineError> {
    let base = open.hash().to_owned();
    open.read_revision(&base)?;
    let text = change(open.document())?;
    engine_scenes::commit(store, open, work, &base, text, None)?;
    Ok(())
}

/// What accepting a proposal is about: the character's name and the scene, found by its text.
fn accepted_scene(
    work: &Path,
    directory: &Directory,
    choice: &PresenceChoice,
    store: &mut store::Store,
) -> Result<Accepted, EngineError> {
    let held = presence::held(directory).into_iter().any(|found| {
        found.branch == choice.branch_id
            && found.scene == choice.scene_hash
            && found.root == choice.root
    });
    let catalogue = roots::catalogue(work, &root_types_of(work))?;
    let name = catalogue
        .roots
        .iter()
        .find(|root| held && root.id == choice.root)
        .map(|root| root.name.clone())
        .ok_or_else(|| EngineError::NotFound(choice.root.clone()))?;
    let bytes = directory
        .read(Path::new(&choice.branch_id))
        .map_err(|_| EngineError::NotFound(choice.branch_id.clone()))?;
    let source = String::from_utf8(bytes.clone())
        .map_err(|_| EngineError::Invalid("the part is not UTF-8 text".to_owned()))?;
    let document = Document::parse(source);
    let Some(at) = document
        .scenes()
        .iter()
        .position(|scene| hash(document.scene_text(scene)) == choice.scene_hash)
    else {
        // The scene's text moved on: what was proposed no longer applies.
        presence::settle(store, directory, choice, false)?;
        return Err(EngineError::StaleComment);
    };
    Ok(Accepted { name, at, bytes })
}

/// The name the scenes know a live root by.
fn character_name(work: &Path, root: &str) -> Result<String, EngineError> {
    let catalogue = roots::catalogue(work, &root_types_of(work))?;
    catalogue
        .roots
        .iter()
        .find(|found| found.id == root && !found.deprecated)
        .map(|found| found.name.clone())
        .ok_or_else(|| EngineError::NotFound(root.to_owned()))
}

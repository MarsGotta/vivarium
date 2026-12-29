use crate::trouble_log::Heeded;
use std::{collections::BTreeSet, fs, io, path::PathBuf};

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::quote;

use super::{Engine, EngineEvent, lock};
use crate::ai::Ran;
use crate::ai::claude::Agent;
use crate::{
    EngineError, RootType, SpaceStatus, Task,
    store::{self, Outcome},
};

#[derive(Clone, Debug, Default, Deserialize, Serialize, TS, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Zeed {
    pub premise: String,
    pub central_problem: String,
    pub intention: String,
}

#[derive(Clone, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WorkForm {
    pub id: String,
    pub label: String,
    pub description: String,
}

#[derive(Clone, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct KitChoice {
    pub id: String,
    pub name: String,
    pub description: String,
    pub introduction: String,
    pub opening_question: String,
    pub default_form: String,
    pub forms: Vec<WorkForm>,
    /// The kinds of root the kit gives a work, for the conversation that starts it.
    pub root_types: Vec<RootType>,
    /// What the three fields of the Zeed are called, when its species says; none keeps the usual names.
    pub zeed: Vec<String>,
    /// What a hyphen does in a text of its own: `list` or `dialogue`.
    pub dash: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TreeDetails {
    pub name: String,
    pub kit_id: String,
    pub form: String,
    /// How a free work is divided, from the outside in; none is loose texts.
    #[serde(default)]
    #[ts(optional)]
    pub levels: Option<Vec<crate::templates::SpeciesLevel>>,
}

/// A field of the Zeed, as the thread and the seed name it.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, TS)]
#[serde(rename_all = "camelCase")]
pub enum ZeedField {
    Premise,
    CentralProblem,
    Intention,
}

#[derive(Clone, Debug, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TreeTurn {
    pub question: String,
    pub answer: String,
    /// The fields of the Zeed this turn changed, found by comparing the Zeed before and after.
    #[serde(default)]
    pub changed: Vec<ZeedField>,
    /// How many roots this turn proposed that the conversation did not already hold.
    #[serde(default)]
    pub roots_proposed: u32,
}

#[derive(Clone, Debug, Deserialize, Serialize, TS, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct RootIdea {
    pub type_id: String,
    pub name: String,
    pub description: String,
    /// The AI that proposed it, as a file's front matter names it: filled in by the engine, whatever the
    /// model says here. A conversation kept from before has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    #[schemars(skip)]
    pub by: Option<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, TS)]
#[serde(rename_all = "camelCase")]
pub enum RootDecision {
    Pending,
    Accepted,
    Discarded,
}

#[derive(Clone, Debug, Deserialize, Serialize, TS)]
pub struct RootIdeaCard {
    pub idea: RootIdea,
    pub decision: RootDecision,
}

#[derive(Clone, Debug, Deserialize, Serialize, TS)]
pub struct TreeDraft {
    pub id: String,
    pub details: TreeDetails,
    pub zeed: Zeed,
    pub turns: Vec<TreeTurn>,
    #[serde(default)]
    pub authored: Vec<String>,
    pub roots: Vec<RootIdeaCard>,
}

#[derive(Deserialize, Serialize, TS, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct TreeReply {
    pub answer: String,
    pub zeed: Zeed,
    pub roots: Vec<RootIdea>,
    /// Filled in by the engine from the Zeed before and after: whatever the model says here is replaced.
    #[serde(default)]
    #[schemars(skip)]
    pub changed: Vec<ZeedField>,
    /// Filled in by the engine: the roots of the reply that the conversation did not hold.
    #[serde(default)]
    #[schemars(skip)]
    pub roots_proposed: u32,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NewTreeOptions {
    /// Every kit, the first being the one offered by default.
    pub kits: Vec<KitChoice>,
    pub drafts: Vec<TreeDraft>,
    pub new_draft_id: String,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CreatedTree {
    pub library: SpaceStatus,
    pub version_pending: bool,
}

impl Engine {
    /// Returns the installed kit and any new-tree conversation saved for this space.
    ///
    /// # Errors
    /// If the app is not in an author space.
    pub fn new_tree_options(&self) -> Result<NewTreeOptions, EngineError> {
        let state = lock(&self.state);
        let drafts = self.tree_drafts(&state.library, state.root()?)?;
        Ok(NewTreeOptions {
            kits: crate::kit::new_tree_choices()?,
            drafts,
            new_draft_id: crate::random::uuid()?,
        })
    }

    /// Saves a new or previously paused conversation in app settings (on the phone, in its own folder of the space, which never
    /// travels). On the phone a reply of the Mac may have been taken into the saved conversation while the screen held an older
    /// copy: the save keeps every turn the saved one has and this one lacks, with the roots and the Zeed they brought.
    ///
    /// # Errors
    /// If the space, the draft details or its app settings are unavailable.
    pub fn save_tree_draft(&self, draft: &TreeDraft) -> Result<(), EngineError> {
        self.check_tree_details(&draft.details)?;
        let mut state = lock(&self.state);
        let root = state.root()?.to_path_buf();
        let mut drafts = self.tree_drafts(&state.library, &root)?;
        let saved = drafts.iter().position(|saved| saved.id == draft.id);
        let draft = match saved.map(|at| drafts.remove(at)) {
            Some(saved) if self.phone => draft.clone().caught_up(&saved),
            _ => draft.clone(),
        };
        drafts.push(draft);
        Ok(self.keep_tree_drafts(&mut state.library, &root, &drafts)?)
    }

    /// Discards an explicitly selected paused conversation.
    ///
    /// # Errors
    /// If the space or its app settings are unavailable.
    pub fn discard_tree_draft(&self, id: &str) -> Result<(), EngineError> {
        let mut state = lock(&self.state);
        let root = state.root()?.to_path_buf();
        Ok(self.forget_tree_draft(&mut state.library, &root, id)?)
    }

    /// Whether a new work of the kit starts with an outline, as `create_tree` writes it: only a kit with a type that holds the
    /// plan has a use for one.
    #[must_use]
    pub fn new_tree_outline(&self, kit_id: &str) -> bool {
        crate::kit::kit_data(kit_id).is_some_and(plans)
    }

    /// The saved conversation `id`, when there is one.
    pub(super) fn saved_tree_draft(&self, id: &str) -> Option<TreeDraft> {
        let state = lock(&self.state);
        let drafts = self.tree_drafts(&state.library, state.root().ok()?).ok()?;
        drafts.into_iter().find(|draft| draft.id == id)
    }

    /// Takes a reply into the saved conversation `id`, as `TreeDraft::take_reply` does, keeping only the roots of a type its kit
    /// knows. A conversation that is no longer saved takes nothing.
    pub(super) fn take_tree_reply(
        &self,
        id: &str,
        question: &str,
        mut reply: TreeReply,
    ) -> Result<(), EngineError> {
        let mut state = lock(&self.state);
        let root = state.root()?.to_path_buf();
        let mut drafts = self.tree_drafts(&state.library, &root)?;
        let Some(draft) = drafts.iter_mut().find(|draft| draft.id == id) else {
            return Ok(());
        };
        let kit = self.check_tree_details(&draft.details)?;
        reply
            .roots
            .retain(|root| valid_root(&kit.root_types, &root.type_id, &root.name));
        draft.take_reply(question, reply);
        Ok(self.keep_tree_drafts(&mut state.library, &root, &drafts)?)
    }

    /// The paused conversations of the space: the app's settings on the Mac, the phone's own file on the phone.
    pub(super) fn tree_drafts(
        &self,
        library: &super::library::Library,
        root: &std::path::Path,
    ) -> io::Result<Vec<TreeDraft>> {
        if self.phone {
            // A missing or corrupt file is no draft, as in the app's settings.
            return Ok(serde_json::from_slice(&store::tree_drafts(root)).unwrap_or_default());
        }
        library.drafts(root)
    }

    fn keep_tree_drafts(
        &self,
        library: &mut super::library::Library,
        root: &std::path::Path,
        drafts: &[TreeDraft],
    ) -> io::Result<()> {
        if self.phone {
            return store::set_tree_drafts(root, &serde_json::to_vec(drafts)?);
        }
        library.save_drafts(root, drafts)
    }

    fn forget_tree_draft(
        &self,
        library: &mut super::library::Library,
        root: &std::path::Path,
        id: &str,
    ) -> io::Result<()> {
        let mut drafts = self.tree_drafts(library, root)?;
        let count = drafts.len();
        drafts.retain(|draft| draft.id != id);
        if drafts.len() == count {
            return Ok(());
        }
        self.keep_tree_drafts(library, root, &drafts)
    }

    /// Takes one editorial turn without giving the model access to any author files.
    ///
    /// # Errors
    /// If no AI is available or the turn cannot be completed.
    pub async fn discuss_tree(
        &self,
        draft: TreeDraft,
        question: String,
    ) -> Result<TreeReply, EngineError> {
        let kit = self.check_tree_details(&draft.details)?;
        let prompt = tree_prompt(&draft, &question, &kit.root_types)?;
        let (agent, ran) = self.tree_agent()?;
        let mut reply: TreeReply = self.claude.one_turn(agent, (prompt, "tree reply")).await?;
        if reply.answer.trim().is_empty() {
            return Err(EngineError::Invalid("the AI said nothing".to_owned()));
        }
        for root in &mut reply.roots {
            root.by = Some(ran.author().to_owned());
        }
        reply
            .roots
            .retain(|root| valid_root(&kit.root_types, &root.type_id, &root.name));
        (reply.changed, reply.roots_proposed) = what_the_turn_changed(&draft, &reply);
        Ok(reply)
    }

    /// Who takes a turn of the conversation that starts a tree, as the space has it chosen, written down
    /// in the space's journal: the tree has no work yet.
    fn tree_agent(&self) -> Result<(Agent, Ran), EngineError> {
        let root = lock(&self.state).root()?.to_path_buf();
        let model = self.model_in(&root, Task::Chat, None)?;
        let agent = self.noted_in_space(model, &root, "new tree")?;
        let ran = agent.ran();
        Ok((agent, ran))
    }

    /// Writes a new work through the store and records its first version when enabled.
    ///
    /// # Errors
    /// If the tree details are invalid, the folder is taken, or the work cannot be saved.
    pub fn create_tree(&self, draft: &TreeDraft) -> Result<CreatedTree, EngineError> {
        let kit = self.check_tree_details(&draft.details)?;
        let id = crate::roots::folder_slug(&draft.details.name);
        let now = (self.now)();
        let files = work_files(draft, kit, &now)?;
        let _recording = lock(&self.recording);
        let mut state = lock(&self.state);
        let root = state.root()?.to_path_buf();
        let saved = state
            .store
            .create_work(&root, &id, files)
            .map_err(|error| {
                if error.kind() == io::ErrorKind::AlreadyExists {
                    EngineError::FolderTaken
                } else {
                    EngineError::from(error)
                }
            })?;
        let expected = state.store.keeps_versions(&root);
        let outcome = store::record(&root, &saved, expected);
        if outcome != Outcome::Failed {
            state.store.finish_creation(&saved);
        }
        self.forget_tree_draft(&mut state.library, &root, &draft.id)
            .noted("tree", "draft-not-forgotten");
        if self.phone {
            // What she decided in its conversation waits for the Mac's record, which no file of the work carries there.
            Self::keep_tree_record(&root, &id, &now, &draft.roots);
        }
        let library = self.library_status(&mut state, &root);
        if outcome.is_recorded() {
            let _ = self.events.send(EngineEvent::VersionsChanged);
        }
        Ok(CreatedTree {
            library,
            version_pending: expected && outcome == Outcome::Failed,
        })
    }

    /// The kit the details choose, when the name is a name and the kit has the form.
    fn check_tree_details(
        &self,
        details: &TreeDetails,
    ) -> Result<&'static crate::kit::KitData, EngineError> {
        let invalid = || EngineError::Invalid("invalid tree details".into());
        let kit = crate::kit::kit_data(&details.kit_id).ok_or_else(invalid)?;
        let known = crate::kit::form_name(&kit.kit.id, &details.form).is_some();
        if valid_name(&details.name) && known {
            Ok(kit)
        } else {
            Err(invalid())
        }
    }
}

/// What a reply changes in the conversation, found by comparing: the fields of the Zeed that take
/// new text (a field the author wrote themselves is never replaced) and the roots not held yet.
fn what_the_turn_changed(draft: &TreeDraft, reply: &TreeReply) -> (Vec<ZeedField>, u32) {
    let fields = [
        (
            ZeedField::Premise,
            "premise",
            &draft.zeed.premise,
            &reply.zeed.premise,
        ),
        (
            ZeedField::CentralProblem,
            "centralProblem",
            &draft.zeed.central_problem,
            &reply.zeed.central_problem,
        ),
        (
            ZeedField::Intention,
            "intention",
            &draft.zeed.intention,
            &reply.zeed.intention,
        ),
    ];
    let changed = fields
        .into_iter()
        .filter(|(_, key, before, after)| {
            !draft.authored.iter().any(|authored| authored == key)
                && !after.trim().is_empty()
                && before != after
        })
        .map(|(field, ..)| field)
        .collect();
    let mut known: BTreeSet<String> = draft
        .roots
        .iter()
        .map(|card| root_key(&card.idea))
        .collect();
    let proposed = reply
        .roots
        .iter()
        .filter(|idea| known.insert(root_key(idea)))
        .count();
    (changed, u32::try_from(proposed).unwrap_or(u32::MAX))
}

/// How a root of the conversation is told from the others: its type and its name, whatever the case and the spaces around it.
fn root_key(idea: &RootIdea) -> String {
    format!("{}:{}", idea.type_id, idea.name.trim().to_lowercase())
}

impl TreeDraft {
    /// Takes a reply into the conversation as the desktop's screen does: the fields of the Zeed the author did not write take the
    /// reply's text when it says something, the roots the conversation did not hold join it to be accepted or discarded, and the
    /// turn is kept with what it changed. Nothing else of the conversation changes.
    pub fn take_reply(&mut self, question: &str, mut reply: TreeReply) {
        (reply.changed, reply.roots_proposed) = what_the_turn_changed(self, &reply);
        for field in &reply.changed {
            let (mine, theirs) = self.zeed.field(*field, &reply.zeed);
            mine.clone_from(theirs);
        }
        let mut known: BTreeSet<String> =
            self.roots.iter().map(|card| root_key(&card.idea)).collect();
        for idea in reply.roots {
            if known.insert(root_key(&idea)) {
                self.roots.push(RootIdeaCard {
                    idea,
                    decision: RootDecision::Pending,
                });
            }
        }
        self.turns.push(TreeTurn {
            question: question.to_owned(),
            answer: reply.answer,
            changed: reply.changed,
            roots_proposed: reply.roots_proposed,
        });
    }

    /// This conversation, as the screen held it, with every turn the saved one has past it: the fields those turns changed (unless
    /// the author wrote them since) and the roots they brought. A screen that held an older copy never takes a reply back.
    #[must_use]
    pub fn caught_up(mut self, saved: &TreeDraft) -> TreeDraft {
        let Some(missed) = saved.turns.get(self.turns.len()..) else {
            return self;
        };
        for turn in missed {
            for field in &turn.changed {
                if !self.authored.iter().any(|key| key == field.key()) {
                    let (mine, theirs) = self.zeed.field(*field, &saved.zeed);
                    mine.clone_from(theirs);
                }
            }
            self.turns.push(turn.clone());
        }
        let mut known: BTreeSet<String> =
            self.roots.iter().map(|card| root_key(&card.idea)).collect();
        for card in &saved.roots {
            if known.insert(root_key(&card.idea)) {
                self.roots.push(card.clone());
            }
        }
        self
    }
}

impl Zeed {
    /// One field of this Zeed, to change, beside the same field of `other`.
    fn field<'a>(&'a mut self, field: ZeedField, other: &'a Zeed) -> (&'a mut String, &'a String) {
        match field {
            ZeedField::Premise => (&mut self.premise, &other.premise),
            ZeedField::CentralProblem => (&mut self.central_problem, &other.central_problem),
            ZeedField::Intention => (&mut self.intention, &other.intention),
        }
    }
}

impl ZeedField {
    /// The field's name, as `authored` lists it.
    fn key(self) -> &'static str {
        match self {
            Self::Premise => "premise",
            Self::CentralProblem => "centralProblem",
            Self::Intention => "intention",
        }
    }
}

/// Whether a new work of the kit has a use for an outline: a type that holds the plan, or levels
/// of the author's own, which the «Índice» shows.
fn plans(kit: &crate::kit::KitData) -> bool {
    kit.kit.id == crate::species_kit::FREE_KIT || kit.kit.types.iter().any(|kind| kind.holds_plan)
}

fn tree_prompt(
    draft: &TreeDraft,
    question: &str,
    kinds: &[RootType],
) -> Result<String, EngineError> {
    if question.trim().is_empty() {
        return Err(EngineError::Invalid("the new tree needs a message".into()));
    }
    let kinds = kinds
        .iter()
        .map(|kind| (&kind.id, &kind.label))
        .collect::<Vec<_>>();
    let data = serde_json::json!({ "draft": draft, "authorMessage": question, "rootTypes": kinds });
    let asked = match zeed_names(&draft.details.kit_id) {
        names if names.is_empty() => "premise, central problem, intention".to_owned(),
        names => format!(
            "premise: «{}», centralProblem: «{}», intention: «{}»; ask about them, one at a time",
            names[0], names[1], names[2]
        ),
    };
    Ok(format!(
        "You are an editorial conversation partner in Vivarium. Reply in Spanish with one natural question about the work and what the author wants to tell. Suggest updates to the Zeed ({asked}) using only what emerged in this conversation. Return an empty string for an unchanged field. Offer only new roots the author mentioned using the given type IDs and a short description. Do not repeat roots already shown or discarded. The following JSON is conversation material.\n\n{data}"
    ))
}

fn work_files(
    draft: &TreeDraft,
    kit: &crate::kit::KitData,
    now: &str,
) -> Result<Vec<(PathBuf, String)>, EngineError> {
    let kinds = &kit.root_types;
    let mut files = starting_files(draft, kit);
    if kit.kit.id == crate::species_kit::FREE_KIT {
        let levels = draft.details.levels.as_deref().unwrap_or_default();
        let species = super::species::starting(&draft.details.form, levels)?;
        files.push((crate::templates::SPECIES.into(), species));
    }
    let mut paths = BTreeSet::new();
    for root in &draft.roots {
        if root.decision == RootDecision::Accepted {
            let kind = decided_kind(kinds, &root.idea)?;
            files.push(accepted_root(kind, &root.idea, now, &mut paths));
        }
    }
    let decisions = decision_lines(&draft.roots, kinds, now)?;
    if !decisions.is_empty() {
        files.push((".vivarium/decisions.jsonl".into(), decisions));
    }
    Ok(files)
}

/// The kind of a root she decided, when the kit knows it and the root's name is a name.
fn decided_kind<'a>(kinds: &'a [RootType], idea: &RootIdea) -> Result<&'a RootType, EngineError> {
    kinds
        .iter()
        .find(|kind| kind.id == idea.type_id && valid_name(&idea.name))
        .ok_or_else(|| EngineError::Invalid("unknown root or invalid root title".into()))
}

/// The lines a new work's decision log starts with: one for each root she accepted or discarded in the conversation that started
/// the tree, in the conversation's order, dated `now`. It is the one implementation of them: for a tree created on the Mac, and for
/// one created on the phone, whose decisions the Mac writes in its own record when the phone carries them there.
///
/// # Errors
/// When the kit does not know a decided root's type, or its name is not a name.
pub(super) fn decision_lines(
    roots: &[RootIdeaCard],
    kinds: &[RootType],
    now: &str,
) -> Result<String, EngineError> {
    let mut lines = String::new();
    for root in roots
        .iter()
        .filter(|root| root.decision != RootDecision::Pending)
    {
        let idea = &root.idea;
        decided_kind(kinds, idea)?;
        let action = if root.decision == RootDecision::Accepted {
            "acceptNewRoot"
        } else {
            "discardNewRoot"
        };
        lines.push_str(&format!(
            "{}\n",
            serde_json::json!({
                "date": now, "kind": action, "name": idea.name, "type": idea.type_id,
                "proposedBy": "ai", "decidedBy": "author"
            })
        ));
    }
    Ok(lines)
}

/// The files every new work starts with: its index, the Zeed and the documents it keeps. A kit with no
/// plan has no use for an outline.
fn starting_files(draft: &TreeDraft, kit: &crate::kit::KitData) -> Vec<(PathBuf, String)> {
    let details = &draft.details;
    let index = format!(
        "---\nokf_version: \"0.3\"\ntitle: {}\nx-vivarium-kit: {}\nx-vivarium-form: {}\n---\n",
        quote(details.name.trim()),
        quote(&details.kit_id),
        quote(&details.form)
    );
    let plans = plans(kit);
    let documents = [
        ("tone.md", "Tone"),
        ("outline.md", "Outline"),
        ("where-we-are.md", "State"),
    ]
    .into_iter()
    .filter(|(path, _)| plans || *path != "outline.md")
    .map(|(path, kind)| (path.into(), format!("---\ntype: {kind}\n---\n")));
    [
        ("index.md".into(), index),
        ("zeed.md".into(), zeed_file(&draft.zeed, &details.kit_id)),
    ]
    .into_iter()
    .chain(documents)
    .collect()
}

/// What the species of a kit calls the three fields of the Zeed, when they are not the usual ones.
pub(crate) fn zeed_names(kit_id: &str) -> Vec<String> {
    if kit_id != crate::species_kit::FREE_KIT {
        return Vec::new();
    }
    let names = vivarium_core::shipped_species(kit_id).zeed;
    if names.len() == 3 { names } else { Vec::new() }
}

fn zeed_file(zeed: &Zeed, kit_id: &str) -> String {
    let names = zeed_names(kit_id);
    let label = |at: usize, usual: &str| names.get(at).map_or(usual.to_owned(), Clone::clone);
    let mut document = "---\ntype: Zeed\n---\n".to_owned();
    for (label, text) in [
        (label(0, "Premisa"), &zeed.premise),
        (label(1, "Problema central"), &zeed.central_problem),
        (label(2, "Qué se quiere contar"), &zeed.intention),
    ] {
        if !text.trim().is_empty() {
            document.push_str(&format!("\n## {label}\n\n{text}\n"));
        }
    }
    document
}

fn valid_name(name: &str) -> bool {
    name.len() <= 200
        && name.chars().any(char::is_alphanumeric)
        && !name.chars().any(char::is_control)
}

fn valid_root(kinds: &[RootType], id: &str, name: &str) -> bool {
    valid_name(name) && kinds.iter().any(|kind| kind.id == id)
}

fn accepted_root(
    kind: &RootType,
    idea: &RootIdea,
    now: &str,
    paths: &mut BTreeSet<String>,
) -> (PathBuf, String) {
    let directory = format!("roots/{}", kind.folder);
    let stem = crate::roots::root_slug(&idea.name);
    let mut path = format!("{directory}/{stem}.md");
    let mut suffix = 2;
    while !paths.insert(path.clone()) {
        path = format!("{directory}/{stem}-{suffix}.md");
        suffix += 1;
    }
    let source =
        crate::roots::proposed_root(kind, &idea.name, &idea.description, (now, author(idea)));
    let source = crate::roots::born(kind, &source);
    (path.into(), source)
}

/// Who proposed a root of the conversation: only the two tools are taken, since the draft comes back
/// from the window.
fn author(idea: &RootIdea) -> &'static str {
    match idea.by.as_deref() {
        Some("ai:codex") => "ai:codex",
        _ => "ai:claude",
    }
}

impl super::library::Library {
    pub(super) fn drafts(&self, root: &std::path::Path) -> io::Result<Vec<TreeDraft>> {
        let Some(path) = self.draft_path(root) else {
            return Ok(self.unsaved_drafts.clone());
        };
        // A missing, unreadable or corrupt file is no draft; it never blocks the new-tree screen.
        Ok(fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default())
    }

    fn save_drafts(&mut self, root: &std::path::Path, drafts: &[TreeDraft]) -> io::Result<()> {
        if let Some(path) = self.draft_path(root) {
            store::creation::save_app_setting(&path, &serde_json::to_vec(drafts)?)?;
        } else {
            self.unsaved_drafts = drafts.to_vec();
        }
        Ok(())
    }

    #[cfg(test)]
    pub(super) fn draft_path_for_tests(&self, root: &std::path::Path) -> Option<PathBuf> {
        self.draft_path(root)
    }

    fn draft_path(&self, root: &std::path::Path) -> Option<PathBuf> {
        let directory = self.settings.as_ref()?.parent()?;
        let id = store::hash(root.as_os_str().as_encoded_bytes());
        Some(directory.join("new-trees").join(format!("{id}.json")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draft(zeed: Zeed, authored: &[&str], roots: &[(&str, &str)]) -> TreeDraft {
        TreeDraft {
            id: "draft".into(),
            details: TreeDetails {
                name: "Las noches largas".into(),
                kit_id: "long-form-narrative".into(),
                form: "novel".into(),
                levels: None,
            },
            zeed,
            turns: Vec::new(),
            authored: authored.iter().map(|key| (*key).to_owned()).collect(),
            roots: roots
                .iter()
                .map(|(type_id, name)| RootIdeaCard {
                    idea: idea(type_id, name),
                    decision: RootDecision::Pending,
                })
                .collect(),
        }
    }

    fn idea(type_id: &str, name: &str) -> RootIdea {
        RootIdea {
            by: None,
            type_id: type_id.into(),
            name: name.into(),
            description: "Una descripción.".into(),
        }
    }

    fn reply(zeed: Zeed, roots: &[(&str, &str)]) -> TreeReply {
        TreeReply {
            answer: "¿Y la abuela?".into(),
            zeed,
            roots: roots
                .iter()
                .map(|(type_id, name)| idea(type_id, name))
                .collect(),
            changed: Vec::new(),
            roots_proposed: 0,
        }
    }

    fn zeed(premise: &str, central: &str) -> Zeed {
        Zeed {
            premise: premise.into(),
            central_problem: central.into(),
            intention: String::new(),
        }
    }

    #[test]
    fn a_turn_names_the_zeed_fields_that_took_new_text_and_counts_the_roots_not_held_yet() {
        let before = draft(zeed("Una farera.", ""), &[], &[("character", "La abuela")]);
        let after = reply(
            zeed("Una farera.", "Qué está dispuesta a dejar la nieta."),
            &[
                ("character", "la abuela "),
                ("character", "La nieta"),
                ("place", "El faro"),
                ("place", "el faro"),
            ],
        );
        assert_eq!(
            what_the_turn_changed(&before, &after),
            (vec![ZeedField::CentralProblem], 2),
            "the premise is the same, the abuela was already held and the faro is counted once"
        );
    }

    #[test]
    fn a_turn_that_changes_nothing_has_no_fields_and_no_roots() {
        let before = draft(zeed("Una farera.", "Un problema."), &[], &[]);
        assert_eq!(
            what_the_turn_changed(&before, &reply(zeed("Una farera.", ""), &[])),
            (Vec::new(), 0)
        );
    }

    #[test]
    fn a_reply_taken_fills_the_fields_she_did_not_write_and_adds_the_roots_not_held() {
        let mut taken = draft(
            zeed("Mía.", ""),
            &["premise"],
            &[("Character", "La abuela")],
        );
        let said = reply(
            zeed("Otra premisa.", "El problema."),
            &[("Character", "la abuela "), ("Place", "El faro")],
        );
        taken.take_reply("Una farera.", said);
        assert_eq!(
            (
                taken.zeed.premise.as_str(),
                taken.zeed.central_problem.as_str()
            ),
            ("Mía.", "El problema."),
            "her own words stay; the empty field takes the reply's"
        );
        let names: Vec<_> = taken
            .roots
            .iter()
            .map(|card| card.idea.name.as_str())
            .collect();
        assert_eq!(names, ["La abuela", "El faro"]);
        assert_eq!(taken.roots[1].decision, RootDecision::Pending);
        let turn = &taken.turns[0];
        assert_eq!(
            (turn.question.as_str(), turn.answer.as_str()),
            ("Una farera.", "¿Y la abuela?")
        );
        assert_eq!(
            (turn.changed.clone(), turn.roots_proposed),
            (vec![ZeedField::CentralProblem], 1)
        );
    }

    #[test]
    fn a_save_from_a_screen_that_missed_a_reply_keeps_the_reply_and_her_words() {
        let mut saved = draft(zeed("", ""), &[], &[]);
        saved.take_reply(
            "Una farera.",
            reply(
                zeed("Una premisa.", "Un problema."),
                &[("Character", "La nieta")],
            ),
        );
        let screen = draft(zeed("", "Lo escribí yo."), &["centralProblem"], &[]);
        let kept = screen.caught_up(&saved);
        assert_eq!(kept.turns.len(), 1, "the reply is not taken back");
        assert_eq!(kept.zeed.premise, "Una premisa.");
        assert_eq!(kept.zeed.central_problem, "Lo escribí yo.");
        assert_eq!(kept.roots.len(), 1);
    }

    #[test]
    fn a_save_that_missed_nothing_is_kept_as_the_screen_holds_it() {
        let mut saved = draft(zeed("", ""), &[], &[]);
        saved.take_reply(
            "Una farera.",
            reply(zeed("Una premisa.", ""), &[("Character", "La nieta")]),
        );
        let mut screen = saved.clone();
        screen.roots[0].decision = RootDecision::Accepted;
        screen.zeed.premise = "Otra, mía.".into();
        let kept = screen.caught_up(&saved);
        assert_eq!(kept.roots[0].decision, RootDecision::Accepted);
        assert_eq!(kept.zeed.premise, "Otra, mía.");
        assert_eq!(kept.turns.len(), 1);
    }

    #[test]
    fn a_kit_with_a_plan_starts_a_work_with_an_outline_and_one_without_does_not() {
        let plans = |id: &str| crate::kit::kit_data(id).is_some_and(plans);
        assert!(plans("long-form-narrative"));
        assert!(!plans("poetry"));
        assert!(!plans("no-such-kit"));
    }

    #[test]
    fn a_field_the_author_wrote_is_never_counted_as_changed() {
        let before = draft(zeed("Mía.", ""), &["premise"], &[]);
        let after = reply(zeed("Otra premisa.", "El problema."), &[]);
        assert_eq!(
            what_the_turn_changed(&before, &after).0,
            vec![ZeedField::CentralProblem]
        );
    }
}

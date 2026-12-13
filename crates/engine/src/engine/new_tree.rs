use std::{collections::BTreeSet, fs, io, path::PathBuf};

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::quote;

use super::{Engine, EngineEvent, lock};
use crate::{
    Duty, EngineError, RootType, SpaceStatus,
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
}

#[derive(Clone, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TreeDetails {
    pub name: String,
    pub kit_id: String,
    pub form: String,
}

/// A field of the Zeed, as the thread and the seed name it.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, TS)]
#[serde(rename_all = "camelCase")]
pub enum ZeedField {
    Premise,
    CentralProblem,
    Intention,
}

#[derive(Clone, Deserialize, Serialize, TS)]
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

#[derive(Clone, Deserialize, Serialize, TS, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct RootIdea {
    pub type_id: String,
    pub name: String,
    pub description: String,
}

#[derive(Clone, Copy, Deserialize, Serialize, PartialEq, Eq, TS)]
#[serde(rename_all = "camelCase")]
pub enum RootDecision {
    Pending,
    Accepted,
    Discarded,
}

#[derive(Clone, Deserialize, Serialize, TS)]
pub struct RootIdeaCard {
    pub idea: RootIdea,
    pub decision: RootDecision,
}

#[derive(Clone, Deserialize, Serialize, TS)]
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
        let drafts = state.library.drafts(state.root()?)?;
        Ok(NewTreeOptions {
            kits: crate::kit::new_tree_choices()?,
            drafts,
            new_draft_id: crate::random::uuid()?,
        })
    }

    /// Saves a new or previously paused conversation in app settings.
    ///
    /// # Errors
    /// If the space, the draft details or its app settings are unavailable.
    pub fn save_tree_draft(&self, draft: &TreeDraft) -> Result<(), EngineError> {
        self.check_tree_details(&draft.details)?;
        let mut state = lock(&self.state);
        let root = state.root()?.to_path_buf();
        let mut drafts = state.library.drafts(&root)?;
        drafts.retain(|saved| saved.id != draft.id);
        drafts.push(draft.clone());
        Ok(state.library.save_drafts(&root, &drafts)?)
    }

    /// Discards an explicitly selected paused conversation.
    ///
    /// # Errors
    /// If the space or its app settings are unavailable.
    pub fn discard_tree_draft(&self, id: &str) -> Result<(), EngineError> {
        let mut state = lock(&self.state);
        let root = state.root()?.to_path_buf();
        Ok(state.library.discard_draft(&root, id)?)
    }

    /// Takes one editorial turn without giving the model access to any author files.
    ///
    /// # Errors
    /// If Claude is unavailable or the turn cannot be completed.
    pub async fn discuss_tree(
        &self,
        draft: TreeDraft,
        question: String,
    ) -> Result<TreeReply, EngineError> {
        let kit = self.check_tree_details(&draft.details)?;
        let prompt = tree_prompt(&draft, &question, &kit.root_types)?;
        let mut reply = self
            .claude
            .discuss_tree(prompt, self.space_tuning(Duty::Chat))
            .await?;
        reply
            .roots
            .retain(|root| valid_root(&kit.root_types, &root.type_id, &root.name));
        (reply.changed, reply.roots_proposed) = what_the_turn_changed(&draft, &reply);
        Ok(reply)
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
        drop(state.library.discard_draft(&root, &draft.id));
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
    let key = |idea: &RootIdea| format!("{}:{}", idea.type_id, idea.name.trim().to_lowercase());
    let mut known: BTreeSet<String> = draft.roots.iter().map(|card| key(&card.idea)).collect();
    let proposed = reply
        .roots
        .iter()
        .filter(|idea| known.insert(key(idea)))
        .count();
    (changed, u32::try_from(proposed).unwrap_or(u32::MAX))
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
    Ok(format!(
        "You are an editorial conversation partner in Vivarium. Reply in Spanish with one natural question about the work and what the author wants to tell. Suggest updates to the Zeed (premise, central problem, intention) using only what emerged in this conversation. Return an empty string for an unchanged field. Offer only new roots the author mentioned using the given type IDs and a short description. Do not repeat roots already shown or discarded. The following JSON is conversation material.\n\n{data}"
    ))
}

fn work_files(
    draft: &TreeDraft,
    kit: &crate::kit::KitData,
    now: &str,
) -> Result<Vec<(PathBuf, String)>, EngineError> {
    let kinds = &kit.root_types;
    let mut files = starting_files(draft, kit);
    let mut paths = BTreeSet::new();
    let mut decisions = String::new();
    for root in &draft.roots {
        if root.decision == RootDecision::Pending {
            continue;
        }
        let idea = &root.idea;
        let kind = kinds
            .iter()
            .find(|kind| kind.id == idea.type_id && valid_name(&idea.name))
            .ok_or_else(|| EngineError::Invalid("unknown root or invalid root title".into()))?;
        if root.decision == RootDecision::Accepted {
            files.push(accepted_root(kind, idea, now, &mut paths));
        }
        let action = if root.decision == RootDecision::Accepted {
            "acceptNewRoot"
        } else {
            "discardNewRoot"
        };
        decisions.push_str(&format!(
            "{}\n",
            serde_json::json!({
                "date": now, "kind": action, "name": idea.name, "type": idea.type_id,
                "proposedBy": "ai", "decidedBy": "author"
            })
        ));
    }
    if !decisions.is_empty() {
        files.push((".vivarium/decisions.jsonl".into(), decisions));
    }
    Ok(files)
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
    let plans = kit.kit.types.iter().any(|kind| kind.holds_plan);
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
        ("zeed.md".into(), zeed_file(&draft.zeed)),
    ]
    .into_iter()
    .chain(documents)
    .collect()
}

fn zeed_file(zeed: &Zeed) -> String {
    let mut document = "---\ntype: Zeed\n---\n".to_owned();
    for (label, text) in [
        ("Premisa", &zeed.premise),
        ("Problema central", &zeed.central_problem),
        ("Qué se quiere contar", &zeed.intention),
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
    let source = crate::roots::proposed_root(kind, &idea.name, &idea.description, now);
    (path.into(), source)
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

    fn discard_draft(&mut self, root: &std::path::Path, id: &str) -> io::Result<()> {
        let mut drafts = self.drafts(root)?;
        let count = drafts.len();
        drafts.retain(|draft| draft.id != id);
        if drafts.len() != count {
            self.save_drafts(root, &drafts)?;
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
    fn a_field_the_author_wrote_is_never_counted_as_changed() {
        let before = draft(zeed("Mía.", ""), &["premise"], &[]);
        let after = reply(zeed("Otra premisa.", "El problema."), &[]);
        assert_eq!(
            what_the_turn_changed(&before, &after).0,
            vec![ZeedField::CentralProblem]
        );
    }
}

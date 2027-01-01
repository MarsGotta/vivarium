//! What the domain knows of its new tree.

use std::collections::BTreeSet;
use std::io;
use std::path::PathBuf;

use serde::Serialize;
use ts_rs::TS;
use vivarium_core::quote;

use crate::base::error::EngineError;
use crate::base::names;
use crate::kit::choice::{KitChoice, zeed_names};
use crate::kit::payload::RootType;
use crate::kit::{self, KitData};
use crate::library::payload::SpaceStatus;
use crate::roots;
use crate::store::layout;
use crate::tree::draft::{RootDecision, RootIdea, RootIdeaCard, TreeDraft, Zeed};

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

/// Whether a new work of the kit has a use for an outline: a type that holds the plan, or levels
/// of the author's own, which the «Índice» shows.
pub(crate) fn plans(kit: &KitData) -> bool {
    kit::traits(&kit.kit.id).own_levels || kit.kit.types.iter().any(|kind| kind.holds_plan)
}

pub(crate) fn tree_prompt(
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

/// The kind of a root she decided, when the kit knows it and the root's name is a name.
pub(crate) fn decided_kind<'a>(
    kinds: &'a [RootType],
    idea: &RootIdea,
) -> Result<&'a RootType, EngineError> {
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
pub(crate) fn decision_lines(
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
pub(crate) fn starting_files(draft: &TreeDraft, kit: &KitData) -> Vec<(PathBuf, String)> {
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

pub(crate) fn zeed_file(zeed: &Zeed, kit_id: &str) -> String {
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

/// The folder a tree of this name takes. What is in some folders of a space stays outside Vivarium: a tree there would be on this
/// device alone.
pub(crate) fn folder_of(name: &str) -> Result<String, EngineError> {
    let id = names::folder_slug(name);
    if layout::is_the_authors_own(&id) {
        return Err(EngineError::FolderTaken);
    }
    Ok(id)
}

pub(crate) fn not_created(error: io::Error) -> EngineError {
    if error.kind() == io::ErrorKind::AlreadyExists {
        EngineError::FolderTaken
    } else {
        EngineError::from(error)
    }
}

pub(crate) fn valid_name(name: &str) -> bool {
    name.len() <= 200
        && name.chars().any(char::is_alphanumeric)
        && !name.chars().any(char::is_control)
}

pub(crate) fn valid_root(kinds: &[RootType], id: &str, name: &str) -> bool {
    valid_name(name) && kinds.iter().any(|kind| kind.id == id)
}

pub(crate) fn accepted_root(
    kind: &RootType,
    idea: &RootIdea,
    now: &str,
    paths: &mut BTreeSet<String>,
) -> (PathBuf, String) {
    let directory = format!("roots/{}", kind.folder);
    let stem = roots::root_slug(&idea.name);
    let mut path = format!("{directory}/{stem}.md");
    let mut suffix = 2;
    while !paths.insert(path.clone()) {
        path = format!("{directory}/{stem}-{suffix}.md");
        suffix += 1;
    }
    let source = roots::proposed_root(kind, &idea.name, &idea.description, (now, author(idea)));
    let source = roots::born(kind, &source);
    (path.into(), source)
}

/// Who proposed a root of the conversation: only the two tools are taken, since the draft comes back
/// from the window.
pub(crate) fn author(idea: &RootIdea) -> &'static str {
    match idea.by.as_deref() {
        Some("ai:codex") => "ai:codex",
        _ => "ai:claude",
    }
}

#[cfg(test)]
mod tests {
    use crate::kit;
    use crate::library::new_tree::plans;
    use crate::tree::draft::what_the_turn_changed;
    use crate::tree::draft::{RootDecision, ZeedField};
    use crate::tree::draft::{RootIdea, RootIdeaCard, TreeDetails, TreeDraft, TreeReply, Zeed};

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
            saved: None,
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
        let plans = |id: &str| kit::kit_data(id).is_some_and(plans);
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

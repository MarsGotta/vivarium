//! A tree that is being started, before anything of it is written.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::kit::species::SpeciesLevel;

#[derive(Clone, Debug, Default, Deserialize, Serialize, TS, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Zeed {
    pub premise: String,
    pub central_problem: String,
    pub intention: String,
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
    pub levels: Option<Vec<SpeciesLevel>>,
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
    /// The day it was last left for later, as `YYYY-MM-DD`; none in one kept before the day was written.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub saved: Option<String>,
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

/// What a reply changes in the conversation, found by comparing: the fields of the Zeed that take
/// new text (a field the author wrote themselves is never replaced) and the roots not held yet.
pub(crate) fn what_the_turn_changed(draft: &TreeDraft, reply: &TreeReply) -> (Vec<ZeedField>, u32) {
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
pub(crate) fn root_key(idea: &RootIdea) -> String {
    format!("{}:{}", idea.type_id, idea.name.trim().to_lowercase())
}

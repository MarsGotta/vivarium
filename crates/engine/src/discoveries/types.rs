//! What the views are given and what they ask to change.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// One first level of the work, the column it gives the Recorrido.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveryGroup {
    /// Its number, or its name when it has none.
    pub label: String,
    /// Its title, when it has one.
    pub title: Option<String>,
    /// As the list of branches says it: «Episodio 3».
    pub name: String,
}

/// A part of the work, in reading order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveryPart {
    pub id: String,
    /// «8 (III)».
    pub label: String,
    /// The position of its first level in `groups`.
    pub group: u32,
    /// Published or approved.
    pub published: bool,
}

/// Someone some root's «Quién lo sabe» names. Who reads is not one: it is always there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveryPerson {
    /// Their root, or `reader`.
    pub id: String,
    pub name: String,
}

/// How much someone finds out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Stands {
    Suspects,
    Knows,
}

/// What is to come for someone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveryAhead {
    pub know: Stands,
    /// The position of the part; none while undecided.
    pub at: Option<u32>,
}

/// One value of «Quién lo sabe», placed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveryClaim {
    pub who: String,
    pub know: Option<Stands>,
    /// The position of the part it holds from; none when since always or not yet.
    pub since: Option<u32>,
    /// Whether it holds since before the work.
    pub always: bool,
    pub planned: Option<DiscoveryAhead>,
    pub believes: Option<String>,
    /// The sentence kept of how it happened.
    pub sentence: Option<String>,
}

/// A clue already dropped, of the property that keeps them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveryClue {
    pub part: Option<u32>,
    pub text: String,
}

/// A root that says who knows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DiscoverySecret {
    pub id: String,
    pub name: String,
    /// «En una línea».
    pub line: Option<String>,
    /// What it breaks when it is known.
    pub consequence: Option<String>,
    pub clues: Vec<DiscoveryClue>,
    pub claims: Vec<DiscoveryClaim>,
    /// The part that last named it, when a whole first level has gone by since.
    pub unnamed: Option<u32>,
    /// The first part that names it.
    pub named: Option<u32>,
    /// In a work of who reads alone: where it is named, explained and used, in that order.
    pub trail: Vec<DiscoveryTrace>,
    /// Whether something is still to come.
    pub open: bool,
}

/// What a part does with a thing a reader has to learn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum TraceKind {
    Named,
    Explained,
    Used,
}

/// One part that names, explains or uses it, with the sentence that does.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveryTrace {
    pub kind: TraceKind,
    pub at: u32,
    pub sentence: String,
}

/// What the work calls what its parts are: «tema», and whether it is said in the feminine.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveryUnit {
    pub noun: String,
    pub feminine: bool,
}

/// Where a moment goes in the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum MomentWhen {
    Past,
    Now,
    Coming,
    Undecided,
}

/// Someone who finds something out in a part.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveryMoment {
    /// The position in `secrets`.
    pub secret: u32,
    pub who: Vec<String>,
    pub know: Stands,
    pub at: Option<u32>,
    pub pending: bool,
    pub when: MomentWhen,
    /// How the part it was in was called, after she deleted it.
    pub was: Option<String>,
}

/// What does not add up.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum LookKind {
    KnowsFirst,
    NamedFirst,
    Published,
}

/// One line of «Para mirar».
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveryLook {
    pub kind: LookKind,
    pub secret: u32,
    pub who: Option<String>,
    pub know: Stands,
    /// The part it is about: where they know, where it is named, or the published one.
    pub at: u32,
    /// The other part: where they suspect, or where it is explained.
    pub other: Option<u32>,
    /// What «Está bien así» keeps: the question and the fact it was about.
    pub key: String,
    pub fact: String,
}

/// Everything the views draw.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Discoveries {
    /// The work speaks only of who reads: what is learnt and what is named before it is explained.
    pub reader_only: bool,
    /// What the work calls its first level.
    pub level: String,
    pub groups: Vec<DiscoveryGroup>,
    pub parts: Vec<DiscoveryPart>,
    /// The part being written.
    pub here: Option<u32>,
    pub people: Vec<DiscoveryPerson>,
    pub secrets: Vec<DiscoverySecret>,
    pub moments: Vec<DiscoveryMoment>,
    pub looks: Vec<DiscoveryLook>,
    pub unit: DiscoveryUnit,
}

/// One change a view makes to the «Quién lo sabe» of a root. `who` is a person's id.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum DiscoveryChange {
    /// Decides or changes where it is to happen; none for «Todavía no lo sé». A part already
    /// written takes it as happened.
    Place {
        who: String,
        know: Stands,
        part: Option<String>,
    },
    /// Turns «se entera» into «empieza a sospecharlo», or back.
    Stage {
        who: String,
        from: Stands,
        to: Stands,
    },
    /// Takes someone out of what is to come.
    Remove { who: String },
    /// What they think until then.
    Believes { who: String, words: String },
    /// Someone new with something to find out. `property` is the name given when the root has none.
    Add { who: String, property: String },
    /// What someone holds at the end of a part, said by hand; none when they do not know it.
    Stand {
        who: String,
        state: Option<Stands>,
        part: String,
    },
    /// It happens in that part, with the sentence that shows it when she points at one.
    Reached {
        who: String,
        know: Stands,
        part: String,
        quote: Option<String>,
        property: String,
    },
}

/// What a change did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveryReceipt {
    /// What takes it back.
    pub undo: String,
    /// Whether it went to a part already written, so it happened and waits for its sentence.
    pub written: bool,
    /// What was planned before it happened, to say that it moved.
    pub was_planned: Option<String>,
}

pub(crate) fn declarations(config: &ts_rs::Config) -> [String; 18] {
    [
        DiscoveryGroup::decl(config),
        DiscoveryPart::decl(config),
        DiscoveryPerson::decl(config),
        Stands::decl(config),
        DiscoveryAhead::decl(config),
        DiscoveryClaim::decl(config),
        DiscoveryClue::decl(config),
        TraceKind::decl(config),
        DiscoveryTrace::decl(config),
        DiscoveryUnit::decl(config),
        DiscoverySecret::decl(config),
        MomentWhen::decl(config),
        DiscoveryMoment::decl(config),
        LookKind::decl(config),
        DiscoveryLook::decl(config),
        Discoveries::decl(config),
        DiscoveryChange::decl(config),
        DiscoveryReceipt::decl(config),
    ]
}

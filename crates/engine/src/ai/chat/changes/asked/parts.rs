//! Changes to the tree and to the outline, as a model says them.

use serde::Deserialize;

use super::{Named, needed};
use crate::ai::named::Kind;
use crate::payload::BranchMove;
use crate::proposed_changes::{PartEdit, ProposedChange};
use crate::{OutlineChange, SchemeStation, ThreadAt};

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum PartAction {
    New,
    Rename,
    Move,
    Type,
    Date,
    PointOfView,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::ai::chat::changes) struct PartAsked {
    action: PartAction,
    part: Option<String>,
    parent: Option<String>,
    #[serde(rename = "type")]
    level: Option<String>,
    name: Option<String>,
    how: Option<String>,
    target: Option<String>,
    day: Option<String>,
    root: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum OutlineAction {
    Summary,
    Narrator,
    StoryDay,
    AddUnit,
    AddGroup,
    Group,
    Duplicate,
    Thread,
    Scheme,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MarkAsked {
    part: String,
    strength: u8,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::ai::chat::changes) struct OutlineAsked {
    action: OutlineAction,
    part: Option<String>,
    parent: Option<String>,
    before: Option<String>,
    name: Option<String>,
    text: Option<String>,
    day: Option<String>,
    marks: Option<Vec<MarkAsked>>,
    stations: Option<Vec<SchemeStation>>,
}

/// The id of the branch the model names.
fn branch(named: &Named<'_>, given: Option<String>, what: &str) -> Result<String, String> {
    named.id(&needed(given, what)?, Kind::Part)
}

fn optional(named: &Named<'_>, given: Option<String>) -> Result<Option<String>, String> {
    given.map(|given| named.id(&given, Kind::Part)).transpose()
}

pub(in crate::ai::chat::changes) fn part(
    named: &Named<'_>,
    one: PartAsked,
) -> Result<ProposedChange, String> {
    let (part, edit) = match one.action {
        PartAction::New => (
            None,
            PartEdit::New {
                parent: optional(named, one.parent)?,
                level: one.level,
                name: one.name,
            },
        ),
        _ => (
            Some(branch(named, one.part.clone(), "part")?),
            edit(named, one)?,
        ),
    };
    Ok(ProposedChange::Part {
        part,
        edit: Box::new(edit),
    })
}

fn edit(named: &Named<'_>, one: PartAsked) -> Result<PartEdit, String> {
    Ok(match one.action {
        PartAction::New | PartAction::Rename => PartEdit::Rename {
            name: needed(one.name, "name")?,
        },
        PartAction::Move => PartEdit::Move {
            to: place(named, needed(one.how, "how")?, one.target)?,
        },
        PartAction::Type => PartEdit::Type { level: one.level },
        PartAction::Date => PartEdit::Planned { day: one.day },
        PartAction::PointOfView => PartEdit::PointOfView {
            root: one.root.map(|root| named.root(&root)).transpose()?,
        },
    })
}

fn place(named: &Named<'_>, how: String, target: Option<String>) -> Result<BranchMove, String> {
    let target = || branch(named, target, "target");
    Ok(match how.as_str() {
        "up" => BranchMove::Up,
        "down" => BranchMove::Down,
        "before" => BranchMove::Before { target: target()? },
        "after" => BranchMove::After { target: target()? },
        "into" => BranchMove::Into { target: target()? },
        _ => return Err("how is up, down, before, after or into".to_owned()),
    })
}

pub(in crate::ai::chat::changes) fn outline(
    named: &Named<'_>,
    one: OutlineAsked,
) -> Result<ProposedChange, String> {
    let change = match one.action {
        OutlineAction::Summary | OutlineAction::Narrator | OutlineAction::StoryDay => {
            line(named, one)?
        }
        OutlineAction::AddUnit => OutlineChange::AddUnit {
            parent: branch(named, one.parent, "parent")?,
            before: optional(named, one.before)?,
        },
        OutlineAction::AddGroup => OutlineChange::AddStation,
        _ => whole(named, one)?,
    };
    Ok(ProposedChange::Outline {
        change: Box::new(change),
    })
}

/// What a unit's line says.
fn line(named: &Named<'_>, one: OutlineAsked) -> Result<OutlineChange, String> {
    let branch = branch(named, one.part, "part")?;
    Ok(match one.action {
        OutlineAction::Summary => OutlineChange::Summary {
            branch,
            text: needed(one.text, "text")?,
        },
        OutlineAction::Narrator => OutlineChange::Narrator {
            branch,
            name: needed(one.name, "name")?,
        },
        _ => OutlineChange::Day {
            branch,
            day: needed(one.day, "day")?,
            after: None,
        },
    })
}

/// A change to a group, a thread or a whole scheme.
fn whole(named: &Named<'_>, one: OutlineAsked) -> Result<OutlineChange, String> {
    Ok(match one.action {
        OutlineAction::Thread => OutlineChange::Thread {
            name: needed(one.name, "name")?,
            marks: marks(named, needed(one.marks, "marks")?)?,
        },
        OutlineAction::Scheme => OutlineChange::Scheme {
            stations: needed(one.stations, "stations")?,
        },
        OutlineAction::Duplicate => OutlineChange::Duplicate {
            station: branch(named, one.part, "part")?,
        },
        _ => OutlineChange::Station {
            station: branch(named, one.part, "part")?,
            name: one.name,
            summary: one.text,
            day: one.day,
        },
    })
}

fn marks(named: &Named<'_>, asked: Vec<MarkAsked>) -> Result<Vec<ThreadAt>, String> {
    let marked = |mark: MarkAsked| {
        let station = named.id(&mark.part, Kind::Part)?;
        Ok(ThreadAt {
            station,
            strength: mark.strength,
        })
    };
    asked.into_iter().map(marked).collect()
}

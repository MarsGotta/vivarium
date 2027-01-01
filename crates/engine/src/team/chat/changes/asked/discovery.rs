//! Who finds out what, as a model says it.

use serde::Deserialize;

use crate::story::discoveries::{DiscoveryChange, Stands};
use crate::team::chat::changes::asked::{Named, needed};
use crate::team::proposals::ProposedChange;
use crate::team::tools::Kind;

#[derive(Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
enum DiscoveryAction {
    Place,
    Stage,
    Remove,
    Believes,
    Add,
    Stand,
    Reached,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Knowing {
    Knows,
    Suspects,
    NotYet,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct DiscoveryAsked {
    action: DiscoveryAction,
    /// What is found out: the root, by id or name.
    root: String,
    /// Who finds out: a root's id or name, or reader.
    who: String,
    /// knows or suspects; for stand also not_yet.
    know: Option<Knowing>,
    /// The part, by id, name or number. For place without it, not decided yet.
    part: Option<String>,
    /// For believes: what they think until then.
    words: Option<String>,
    /// For reached: the sentence of the part that shows it, as written.
    quote: Option<String>,
    /// For add and reached, when the root keeps nobody yet: the name of the property to make.
    property: Option<String>,
}

pub(crate) fn discovery(named: &Named<'_>, one: DiscoveryAsked) -> Result<ProposedChange, String> {
    let root = named.root(&one.root)?;
    let change = Box::new(change(named, one)?);
    Ok(ProposedChange::Discovery { root, change })
}

fn stands(know: Option<Knowing>) -> Result<Stands, String> {
    match needed(know, "know")? {
        Knowing::Knows => Ok(Stands::Knows),
        Knowing::Suspects => Ok(Stands::Suspects),
        Knowing::NotYet => Err("that change takes knows or suspects".to_owned()),
    }
}

fn change(named: &Named<'_>, one: DiscoveryAsked) -> Result<DiscoveryChange, String> {
    let who = match one.who.as_str() {
        vivarium_core::READER => one.who.clone(),
        other => named.root(other)?,
    };
    match one.action {
        DiscoveryAction::Place | DiscoveryAction::Stand | DiscoveryAction::Reached => {
            placed(named, who, one)
        }
        DiscoveryAction::Stage => {
            let to = stands(one.know)?;
            let from = match to {
                Stands::Knows => Stands::Suspects,
                Stands::Suspects => Stands::Knows,
            };
            Ok(DiscoveryChange::Stage { who, from, to })
        }
        DiscoveryAction::Remove => Ok(DiscoveryChange::Remove { who }),
        DiscoveryAction::Believes => Ok(DiscoveryChange::Believes {
            who,
            words: needed(one.words, "words")?,
        }),
        DiscoveryAction::Add => Ok(DiscoveryChange::Add {
            who,
            property: one.property.unwrap_or_default(),
        }),
    }
}

/// A change that says in which part.
fn placed(named: &Named<'_>, who: String, one: DiscoveryAsked) -> Result<DiscoveryChange, String> {
    let part = one
        .part
        .as_deref()
        .map(|part| named.id(part, Kind::Part))
        .transpose()?;
    if one.action == DiscoveryAction::Place {
        let know = stands(one.know)?;
        return Ok(DiscoveryChange::Place { who, know, part });
    }
    happens(who, needed(part, "part")?, one)
}

/// A change about a part that is there: what someone holds at its end, or that it happens in it.
fn happens(who: String, part: String, one: DiscoveryAsked) -> Result<DiscoveryChange, String> {
    if one.action == DiscoveryAction::Stand {
        let state = match needed(one.know, "know")? {
            Knowing::NotYet => None,
            know => Some(stands(Some(know))?),
        };
        return Ok(DiscoveryChange::Stand { who, state, part });
    }
    Ok(DiscoveryChange::Reached {
        who,
        know: stands(one.know)?,
        part,
        quote: one.quote,
        property: one.property.unwrap_or_default(),
    })
}

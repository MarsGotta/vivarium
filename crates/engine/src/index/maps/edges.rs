//! What one line of the map is made of: the relationship roots, the labelled links, the links in the
//! text and the suggestion that draw it, and how many scenes the two ends share.

use std::path::Path;
use std::sync::Arc;

use serde::Serialize;
use ts_rs::TS;
use vivarium_core::{Kit, split};

use super::Root;
use super::declared::{Declared, SUGGESTION_SCENES, read_declared};
use crate::index::Mentions;
use crate::{
    EngineError, RootSummary, RootType,
    kit::matches_kit,
    roots::RootNames,
    store::{Directory, index::Cache},
};

/// Where a line comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum EdgeOriginKind {
    /// A relationship root between the two.
    Relationship,
    /// A labelled link the author drew, kept in the root it starts from.
    Labelled,
    /// A link written in the text of a root.
    Text,
    /// A field of a root names the other (who knows a secret, for one).
    Field,
    /// The scenes suggest it and the author has not accepted it.
    Suggestion,
}

/// One reason a line is drawn.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct EdgeOrigin {
    /// What kind of reason.
    pub kind: EdgeOriginKind,
    /// The root that holds it: the relationship, the root that starts the link, the root whose text
    /// holds it, or the root the suggestion starts from.
    pub root_id: String,
    /// Its name.
    pub root_name: String,
    /// The words on it, when it has some.
    pub label: Option<String>,
    /// The root at the other end, for the links that start at `root_id`.
    pub to: Option<String>,
}

/// One end of a line.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct EdgeEnd {
    /// The root.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its type.
    pub type_id: String,
    /// Whether it is a character, so that a relationship can join it.
    pub person: bool,
}

/// The two ends of a line, where it comes from and how many scenes they share.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MapEdgeDetail {
    /// One end.
    pub first: EdgeEnd,
    /// The other.
    pub second: EdgeEnd,
    /// Every reason the line is drawn, in a fixed order.
    pub origins: Vec<EdgeOrigin>,
    /// How many scenes the two share, when it is known: for a character, being present; for any other
    /// root, being named in it.
    pub scenes: Option<u32>,
}

pub(crate) fn declarations(config: &ts_rs::Config) -> [String; 4] {
    [
        EdgeOriginKind::decl(config),
        EdgeOrigin::decl(config),
        EdgeEnd::decl(config),
        MapEdgeDetail::decl(config),
    ]
}

/// Reads what the line between two roots is made of.
pub(crate) fn read_edge(
    space: &Path,
    work: &Path,
    (kit, types): (&Kit, &[RootType]),
    (first, second): (&str, &str),
) -> Result<MapEdgeDetail, EngineError> {
    let directory = Directory::open(work)?;
    let kit = directory
        .read(Path::new("index.md"))
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .is_some_and(|source| matches_kit(split(&source).front, kit))
        .then_some(kit);
    let cache = Cache::open(space, &directory);
    let declared = read_declared(&directory, cache.as_ref());
    let end = |id: &str| {
        let root = declared
            .root(id)
            .ok_or_else(|| EngineError::NotFound(id.to_owned()))?;
        Ok::<_, EngineError>(EdgeEnd {
            id: root.summary.id.clone(),
            name: root.summary.name.clone(),
            type_id: root.summary.type_id.clone(),
            person: is_person(types, &root.summary),
        })
    };
    let (first, second) = (end(first)?, end(second)?);
    let mut origins = declared.origins(&first.id, &second.id);
    let scenes = kit.and_then(|kit| {
        let names = declared
            .roots
            .iter()
            .map(|root| root.summary.clone())
            .collect();
        let mentions =
            Mentions::read_at(directory.clone(), Arc::new(RootNames::from_roots(names))).ok()?;
        let count = mentions.shared_scenes(space, kit, (&first, &second))?;
        if origins.is_empty() && count >= SUGGESTION_SCENES {
            origins.extend(declared.suggestion(&first, &second));
        }
        u32::try_from(count).ok()
    });
    Ok(MapEdgeDetail {
        first,
        second,
        origins,
        scenes,
    })
}

fn is_person(types: &[RootType], root: &RootSummary) -> bool {
    types
        .iter()
        .any(|kind| kind.relation_member && kind.id == root.type_id)
}

impl Declared {
    fn root(&self, id: &str) -> Option<&Root> {
        self.roots.iter().find(|root| root.summary.id == id)
    }

    /// The reasons the map draws a line between the two roots, from what the roots say.
    fn origins(&self, first: &str, second: &str) -> Vec<EdgeOrigin> {
        let pair = [first, second];
        let mut found = Vec::new();
        for root in &self.roots {
            let id = root.summary.id.as_str();
            let other = |target: &String| {
                pair.contains(&id) && pair.contains(&target.as_str()) && target != id
            };
            if root
                .members
                .iter()
                .filter(|member| pair.contains(&member.as_str()))
                .count()
                == 2
            {
                found.push(origin(
                    EdgeOriginKind::Relationship,
                    root,
                    Some(root.label.clone()),
                    None,
                ));
            }
            for link in root.labelled.iter().filter(|link| other(&link.to)) {
                found.push(origin(
                    EdgeOriginKind::Labelled,
                    root,
                    link.label.clone(),
                    Some(&link.to),
                ));
            }
            for to in root.text_links.iter().filter(|to| other(to)) {
                found.push(origin(EdgeOriginKind::Text, root, None, Some(to)));
            }
            for to in root.links.iter().filter(|to| other(to)) {
                found.push(origin(EdgeOriginKind::Field, root, None, Some(to)));
            }
            let who = pair.iter().find(|who| **who != id);
            if let Some(who) =
                who.filter(|who| pair.contains(&id) && root.mentions_in_knowledge(who))
            {
                found.push(origin(
                    EdgeOriginKind::Field,
                    root,
                    None,
                    Some(&(*who).to_owned()),
                ));
            }
        }
        found
    }

    /// The suggestion between a root and a character, from the root.
    fn suggestion(&self, first: &EdgeEnd, second: &EdgeEnd) -> Option<EdgeOrigin> {
        let (other, person) = match (first.person, second.person) {
            (false, true) => (first, second),
            (true, false) => (second, first),
            _ => return None,
        };
        let root = self.root(&other.id)?;
        (!root.dismissed.contains(&person.id))
            .then(|| origin(EdgeOriginKind::Suggestion, root, None, Some(&person.id)))
    }
}

fn origin(
    kind: EdgeOriginKind,
    root: &Root,
    label: Option<String>,
    to: Option<&String>,
) -> EdgeOrigin {
    EdgeOrigin {
        kind,
        root_id: root.summary.id.clone(),
        root_name: root.summary.name.clone(),
        label: label.filter(|label| !label.trim().is_empty()),
        to: to.cloned(),
    }
}

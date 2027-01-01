//! The text of a root after one change from a view: only the lines of that person in «Quién lo
//! sabe» change, and the sentence she points at goes under the property's heading.

use std::path::Path;

use vivarium_core::{
    Document, Holds, Know, NewFact, PropertyValue, READER, Stage, add_fact, add_pending,
    add_property, believes, forget, happened, place, read_properties, remove_pending, split, stage,
    stands,
};

use super::read::{known, label};
use super::types::DiscoveryChange;
use crate::base::error::EngineError;
use crate::roots;
use crate::roots::additions::href;
use crate::roots::templates::rewrite;
use crate::store::{Change, Directory};
use crate::tree::{Locations, Node};

/// What a change needs of the work.
pub(crate) struct Request<'a> {
    pub(crate) root: &'a str,
    /// The root's text as saved.
    pub(crate) source: &'a str,
    pub(crate) nodes: &'a [Node],
    pub(crate) parts: &'a [usize],
    pub(crate) locations: &'a Locations,
    pub(crate) here: Option<usize>,
    /// What the footnote of a pointed sentence says after the link, when its part is a draft.
    pub(crate) draft_note: &'a str,
}

/// The new text and what the change did.
pub(crate) struct Applied {
    pub(crate) text: String,
    pub(crate) written: bool,
    pub(crate) was_planned: Option<String>,
}

fn refused() -> EngineError {
    EngineError::Invalid("the root's header cannot take this".to_owned())
}

/// What a secret that keeps nobody yet calls who knows it.
const KNOWS: &str = "Quién lo sabe";

/// The property the change is made in: the one that holds values of the person, or the first that
/// holds who knows, or a new one of that name.
fn property_of(
    front: &str,
    who: &str,
    root: &str,
    name: &str,
) -> Result<(String, String), EngineError> {
    let knowing: Vec<_> = read_properties(front)
        .into_iter()
        .filter(|one| one.holds == Holds::WhoKnows)
        .collect();
    let theirs = |value: &&PropertyValue| {
        value
            .who
            .as_deref()
            .and_then(|written| person(root, written))
            .as_deref()
            == Some(who)
    };
    if let Some(found) = knowing
        .iter()
        .find(|one| one.values.iter().any(|v| theirs(&v)))
    {
        return Ok((front.to_owned(), found.name.clone()));
    }
    if let Some(found) = knowing.first() {
        return Ok((front.to_owned(), found.name.clone()));
    }
    let name = if name.is_empty() { KNOWS } else { name };
    let next = add_property(front, name, &Holds::WhoKnows).ok_or_else(refused)?;
    Ok((next, name.to_owned()))
}

fn person(root: &str, written: &str) -> Option<String> {
    super::read::Study::person(root, written)
}

/// How the root's header writes the person: as it already does, else a link from the root.
fn written_as(front: &str, root: &str, who: &str) -> String {
    if who == READER {
        return READER.to_owned();
    }
    read_properties(front)
        .iter()
        .filter(|one| one.holds == Holds::WhoKnows)
        .flat_map(|one| &one.values)
        .filter_map(|value| value.who.as_deref())
        .find(|written| person(root, written).as_deref() == Some(who))
        .map_or_else(|| href(root, who), str::to_owned)
}

impl Request<'_> {
    fn part(&self, id: &str) -> Result<usize, EngineError> {
        self.parts
            .iter()
            .position(|&node| self.nodes[node].id == id)
            .ok_or_else(|| EngineError::NotFound(id.to_owned()))
    }

    /// Whether the part is behind where she writes, so that it has already happened there.
    fn behind(&self, part: usize) -> bool {
        self.here
            .and_then(|node| self.parts.iter().position(|&one| one == node))
            .is_some_and(|here| part < here)
    }

    /// Where the header says a moment of the person is planned, by the label of its part.
    fn planned_at(&self, front: &str, who: &str, know: Know) -> Option<String> {
        let written = read_properties(front)
            .into_iter()
            .filter(|one| one.holds == Holds::WhoKnows)
            .flat_map(|one| one.values)
            .filter(|value| {
                value
                    .who
                    .as_deref()
                    .and_then(|w| person(self.root, w))
                    .as_deref()
                    == Some(who)
            })
            .filter_map(|value| value.planned)
            .find(|planned| Know::read(&planned.value) == Some(know))?
            .within?;
        let path = roots::reference_path(self.root, &written)?;
        let id = self.locations.current(path.to_str()?);
        let node = self.nodes.iter().position(|node| node.id == id)?;
        Some(label(self.nodes, node))
    }

    /// It happened in the part `id`: the value, and the sentence under the property's heading.
    fn reached(
        &self,
        front: &str,
        name: &str,
        (who, know, id): (&str, Know, &str),
        quote: Option<&str>,
    ) -> Result<Applied, EngineError> {
        let part = self.part(id)?;
        let was_planned = self.planned_at(front, who, know);
        let since = href(self.root, id);
        let next = happened(
            front,
            name,
            &written_as(front, self.root, who),
            know,
            &since,
        )
        .ok_or_else(refused)?;
        let body = split(self.source).body;
        let mut text = Document::parse(self.source.to_owned())
            .with_front(&next)
            .source()
            .to_owned();
        let said = |quote: &&str| !quote.is_empty() && !body.contains(*quote);
        if let Some(quote) = quote.map(str::trim).filter(said) {
            text = self.quoted(&text, name, (part, id), quote);
        }
        Ok(Applied {
            text,
            written: true,
            was_planned,
        })
    }

    /// Whether what the root writes as since `written` already holds at the end of the part.
    fn by_then(&self, written: Option<&str>, part: usize) -> bool {
        let Some(written) = written.filter(|one| *one != "always") else {
            return true;
        };
        let path = roots::reference_path(self.root, written.split('#').next().unwrap_or_default());
        let id = path
            .as_deref()
            .and_then(Path::to_str)
            .map(|path| self.locations.current(path));
        let node = id.and_then(|id| self.nodes.iter().position(|node| node.id == id));
        node.is_some_and(|node| node <= self.parts[part])
    }

    fn stood(
        &self,
        front: &str,
        name: &str,
        (who, know): (&str, Option<Know>),
        id: &str,
    ) -> Result<Applied, EngineError> {
        let part = self.part(id)?;
        let since = href(self.root, id);
        let next = stands(
            front,
            name,
            &written_as(front, self.root, who),
            (know, &since),
            &|written| self.by_then(written, part),
        )
        .ok_or_else(refused)?;
        Ok(if next == front {
            self.unchanged()
        } else {
            self.kept(&next)
        })
    }

    fn unchanged(&self) -> Applied {
        Applied {
            text: self.source.to_owned(),
            written: false,
            was_planned: None,
        }
    }

    fn quoted(&self, text: &str, heading: &str, (part, id): (usize, &str), quote: &str) -> String {
        let node = self.parts[part];
        let label = label(self.nodes, node);
        let mut note = format!("[{label}]({})", href(self.root, id));
        if !self.nodes[node].firm {
            note = format!("{note}, {}", self.draft_note);
        }
        add_fact(
            text,
            &NewFact {
                heading,
                text: quote,
                whole: false,
                quoted: true,
                note: &note,
            },
        )
    }

    fn placed(
        &self,
        front: &str,
        name: &str,
        (who, know): (&str, Know),
        part: Option<&str>,
    ) -> Result<Applied, EngineError> {
        if let Some(id) = part
            && self.behind(self.part(id)?)
        {
            return self.reached(front, name, (who, know, id), None);
        }
        let within = part.map(|id| href(self.root, id));
        let next = place(
            front,
            name,
            &written_as(front, self.root, who),
            know,
            within.as_deref(),
        )
        .ok_or_else(refused)?;
        Ok(self.kept(&next))
    }

    fn kept(&self, front: &str) -> Applied {
        Applied {
            text: Document::parse(self.source.to_owned())
                .with_front(front)
                .source()
                .to_owned(),
            written: false,
            was_planned: None,
        }
    }

    fn edited(
        &self,
        front: &str,
        name: &str,
        change: &DiscoveryChange,
    ) -> Result<Applied, EngineError> {
        let written = |who: &str| written_as(front, self.root, who);
        let next = match change {
            DiscoveryChange::Stage { who, from, to } => stage(
                front,
                name,
                &written(who),
                Stage {
                    from: known(*from),
                    to: known(*to),
                },
            ),
            DiscoveryChange::Remove { who } => remove_pending(front, name, &written(who)),
            DiscoveryChange::Believes { who, words } => believes(front, name, &written(who), words),
            DiscoveryChange::Add { who, .. } => add_pending(front, name, &written(who)),
            DiscoveryChange::Place { .. }
            | DiscoveryChange::Stand { .. }
            | DiscoveryChange::Reached { .. } => None,
        };
        Ok(self.kept(&next.ok_or_else(refused)?))
    }
}

/// Who a change is about, and the name of the property a root that has none is given.
fn subject(change: &DiscoveryChange) -> (&str, &str) {
    match change {
        DiscoveryChange::Add { who, property } | DiscoveryChange::Reached { who, property, .. } => {
            (who, property)
        }
        DiscoveryChange::Place { who, .. }
        | DiscoveryChange::Stage { who, .. }
        | DiscoveryChange::Stand { who, .. }
        | DiscoveryChange::Remove { who }
        | DiscoveryChange::Believes { who, .. } => (who, ""),
    }
}

/// The root's new text. `front` is the header already in the new format.
pub(crate) fn apply(
    request: &Request<'_>,
    change: &DiscoveryChange,
) -> Result<Applied, EngineError> {
    let (who, fallback) = subject(change);
    let parts = split(request.source);
    let (front, name) = property_of(parts.front, who, request.root, fallback)?;
    match change {
        DiscoveryChange::Place { know, part, .. } => {
            request.placed(&front, &name, (who, known(*know)), part.as_deref())
        }
        DiscoveryChange::Reached {
            know, part, quote, ..
        } => request.reached(&front, &name, (who, known(*know), part), quote.as_deref()),
        DiscoveryChange::Stand { state, part, .. } => {
            request.stood(&front, &name, (who, state.map(known)), part)
        }
        other => request.edited(&front, &name, other),
    }
}

/// The branches whose files `changes` take away, with how each is called in `nodes`, the tree while they were there.
pub(crate) fn called(nodes: &[Node], changes: &[Change]) -> Vec<(String, String)> {
    let taken = |node: &Node| {
        let own = |change: &Change| change.after.is_none() && change.path == Path::new(&node.id);
        changes.iter().any(own)
    };
    let gone = nodes.iter().enumerate().filter(|(_, node)| taken(node));
    gone.map(|(at, node)| (node.id.clone(), label(nodes, at)))
        .collect()
}

/// What the roots of a work are written with once the branches in `gone` went.
pub(crate) fn forgotten_in(
    work: &Directory,
    gone: &[(String, String)],
) -> Result<Vec<Change>, EngineError> {
    let locations = Locations::read(work)?;
    let changes = roots::root_sources(work).into_iter().filter_map(|root| {
        let next = forgotten(&root.id, &root.source, &locations, gone)?;
        Some(rewrite(root.id.into(), Some(root.source), Some(next)))
    });
    Ok(changes.collect())
}

/// The text of a root after the branches in `gone` (their ids, with how each was called) went: what
/// was planned or had happened there is undecided again and says where. None when it says nothing
/// of them.
fn forgotten(
    root: &str,
    source: &str,
    locations: &Locations,
    gone: &[(String, String)],
) -> Option<String> {
    let parts = split(source);
    let label = |written: &str| {
        let path = roots::reference_path(root, written.split('#').next()?)?;
        let id = locations.current(path.to_str()?);
        gone.iter()
            .find(|(one, _)| Path::new(one) == Path::new(id))
            .map(|(_, label)| label.clone())
    };
    let mut front = parts.front.to_owned();
    for property in read_properties(parts.front) {
        if property.holds == Holds::WhoKnows {
            front = forget(&front, &property.name, label)?;
        }
    }
    (front != parts.front).then(|| {
        Document::parse(source.to_owned())
            .with_front(&front)
            .source()
            .to_owned()
    })
}

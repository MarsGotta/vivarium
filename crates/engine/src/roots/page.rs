//! A root as its page shows it, in words, for the assistants: its properties by their name and kind
//! in the page's order, its connections, who knows it and its text, as they stand at one branch or
//! with all their history. Never a key of the file.

use std::path::Path;

use serde::Serialize;
use ts_rs::TS;
use vivarium_core::{
    Data, Dated, Holds, Kit, Labelled, Property, PropertyValue, READER, Template, holding,
    properties_of, read_connections, read_front, read_label, read_properties, same_property, split,
    unread_properties,
};

use super::{RootSource, Telling, kept_from_team, reference_path, root_sources, turned, withheld};
use crate::kit::templates;
use crate::roots::property_views::{ConnectionView, PropertyValueView, RootProperties};
use crate::roots::{self, property_views as views};
use crate::store::Directory;
use crate::tree::{self, Locations, Node};

/// What the pages of a work's roots are told with.
pub(crate) struct Pages<'a> {
    work: &'a Directory,
    nodes: Vec<Node>,
    locations: Option<Locations>,
    templates: Vec<Template>,
    sources: Vec<RootSource>,
    /// The branch the run stands on, whole-work runs having none.
    branch: Option<String>,
}

/// One root's header as it is being told.
struct Told<'a> {
    pages: &'a Pages<'a>,
    telling: Option<&'a Telling<'a>>,
    id: &'a str,
}

impl<'a> Pages<'a> {
    pub(crate) fn read(work: &'a Directory, kit: &Kit, branch: Option<String>) -> Self {
        let templates = templates::files(work).map_or_else(Vec::new, |files| {
            files.into_iter().map(|(_, _, template)| template).collect()
        });
        Self {
            work,
            nodes: tree::scan_open(work, kit),
            locations: Locations::read(work).ok(),
            templates,
            sources: root_sources(work),
            branch,
        }
    }

    fn telling(&self) -> Option<Telling<'_>> {
        let branch = self.branch.as_deref()?;
        let at = self.nodes.iter().position(|node| node.id == branch)?;
        Some(Telling::new(&self.nodes, self.locations.as_ref()?, at))
    }

    /// The whole page of the root `id`, from `source`: its file as it may go to the team.
    pub(crate) fn page(&self, id: &str, source: &str) -> String {
        let source = turned(source);
        let parts = split(&source);
        let telling = self.telling();
        let told = Told {
            pages: self,
            telling: telling.as_ref(),
            id,
        };
        let mut lines = told.header(parts.front);
        lines.extend(told.properties(parts.front));
        lines.extend(told.connections(parts.front));
        lines.push("---".to_owned());
        format!("{}\n{}", lines.join("\n"), parts.body)
    }

    /// What the root keeps that has a value here, one line each, for a summary.
    pub(crate) fn held(&self, id: &str, source: &str) -> Vec<String> {
        let source = turned(source);
        let parts = split(&source);
        let telling = self.telling();
        let told = Told {
            pages: self,
            telling: telling.as_ref(),
            id,
        };
        let mut lines = told.listed(parts.front).0;
        lines.extend(told.connections(parts.front).into_iter().skip(1));
        lines
    }

    fn name_of(&self, id: &str) -> Option<&str> {
        self.sources
            .iter()
            .find(|source| source.id == id)
            .map(|source| source.name.as_str())
    }

    fn template(&self, id: &str) -> Option<&Template> {
        self.templates.iter().find(|template| template.id == id)
    }
}

/// The header keys told as they are, with the words they are told with.
const PLAIN: [(&str, &str); 6] = [
    ("title", "title"),
    ("type", "template"),
    ("status", "status"),
    ("description", "description"),
    ("x-vivarium-alias", "also called"),
    ("x-vivarium-superseded-by", "replaced by"),
];

impl Told<'_> {
    fn header(&self, front: &str) -> Vec<String> {
        let header = vivarium_core::RootHeader::read(front);
        let mut lines = vec!["---".to_owned()];
        for (key, words) in PLAIN {
            let values = header.as_ref().map_or_else(Vec::new, |one| one.values(key));
            if !values.is_empty() {
                lines.push(format!("{words}: {}", values.join(", ")));
            }
        }
        lines.extend(self.sources(front));
        lines.extend(others(front));
        lines
    }

    fn sources(&self, front: &str) -> Option<String> {
        let data = read_front(front)?;
        let written: Vec<String> = data
            .get("sources")?
            .items()
            .iter()
            .filter_map(|item| {
                let place = item.get("resource").and_then(|one| one.word());
                place.or_else(|| item.word())
            })
            .collect();
        (!written.is_empty()).then(|| format!("sources: {}", written.join(", ")))
    }

    /// The properties in the order of the page: the template's first, then the root's own.
    fn ordered(&self, front: &str) -> Vec<Property> {
        let mut found = read_front(front).map_or_else(Vec::new, |data| properties_of(&data));
        let template = vivarium_core::field(front, "type").unwrap_or_default();
        if let Some(template) = self.pages.template(&template) {
            found.sort_by_key(|property| {
                template
                    .properties
                    .iter()
                    .position(|one| same_property(&one.name, &property.name))
                    .unwrap_or(usize::MAX)
            });
        }
        found
    }

    /// The lines of the properties that say something here, and the names of those that do not.
    fn listed(&self, front: &str) -> (Vec<String>, Vec<String>) {
        let properties = self.ordered(front);
        let template = vivarium_core::field(front, "type").unwrap_or_default();
        let mut empty: Vec<String> = self.pages.template(&template).map_or_else(Vec::new, |one| {
            one.properties
                .iter()
                .filter(|wanted| {
                    !properties
                        .iter()
                        .any(|one| same_property(&one.name, &wanted.name))
                })
                .map(|wanted| wanted.name.clone())
                .collect()
        });
        let mut lines = Vec::new();
        for property in properties {
            if property.values.is_empty() {
                empty.push(property.name);
            } else {
                lines.extend(self.property(&property));
            }
        }
        (lines, empty)
    }

    fn properties(&self, front: &str) -> Vec<String> {
        let (lines, empty) = self.listed(front);
        let mut all = Vec::new();
        if !lines.is_empty() {
            all.push(self.heading());
            all.extend(lines);
        }
        if !empty.is_empty() {
            all.push(format!("without a value: {}", empty.join(", ")));
        }
        let unread = unread_properties(front).len();
        if unread > 0 {
            all.push(format!(
                "{unread} properties are written in a way Vivarium cannot read, and are left out"
            ));
        }
        all
    }

    fn heading(&self) -> String {
        let at = self
            .telling
            .and(self.pages.branch.as_deref())
            .and_then(|branch| self.label_of(branch));
        match at {
            Some(label) => format!(
                "properties, as they stand at «{label}» (what a later part changes is said, not told):"
            ),
            None => "properties, each value with the part it holds from:".to_owned(),
        }
    }

    fn property(&self, property: &Property) -> Vec<String> {
        let kind = match property.holds {
            Holds::Option if !property.options.is_empty() => {
                format!("option of {}", property.options.join(" | "))
            }
            Holds::WhoKnows => "who knows".to_owned(),
            Holds::TextPerRoot => "a text for each root".to_owned(),
            Holds::Root => "root".to_owned(),
            _ => property.holds.word().to_owned(),
        };
        let groups = by_subject(&property.values);
        let many = matches!(property.holds, Holds::WhoKnows | Holds::TextPerRoot);
        let mut lines = Vec::new();
        if many {
            lines.push(format!("- {} [{kind}]:", property.name));
        }
        for group in groups {
            let said = self.group(&property.holds, &group);
            lines.push(if many {
                format!("  - {said}")
            } else {
                format!("- {} [{kind}]: {said}", property.name)
            });
        }
        lines
    }

    /// What one subject's values say: what holds here, or all of them, then what is planned,
    /// believed and changed later.
    fn group(&self, holds: &Holds, values: &[&PropertyValue]) -> String {
        let subject = values.first().and_then(|first| self.subject(first));
        let mut said = self.values(holds, values);
        for value in values {
            said.extend(self.ahead(value));
        }
        let said = said.join("; ");
        match subject {
            Some(subject) => format!("{subject}: {said}"),
            None => said,
        }
    }

    fn subject(&self, value: &PropertyValue) -> Option<String> {
        if let Some(who) = value.who.as_deref() {
            return Some(self.person(who));
        }
        value
            .of
            .as_deref()
            .map(|of| format!("about {}", self.person(of)))
    }

    fn values(&self, holds: &Holds, values: &[&PropertyValue]) -> Vec<String> {
        let owned: Vec<PropertyValue> = values.iter().map(|one| (*one).clone()).collect();
        let Some(telling) = self.telling else {
            return owned.iter().map(|one| self.dated(holds, one)).collect();
        };
        let held = holding(&owned, telling.at(), |since| {
            telling.position(self.id, since)
        });
        let mut said: Vec<String> = held.iter().map(|one| self.dated(holds, one.now)).collect();
        if said.is_empty() {
            said.push(match holds {
                Holds::WhoKnows => "does not know yet".to_owned(),
                _ => "no value yet here".to_owned(),
            });
        }
        said.extend(self.later(&owned));
        said
    }

    /// The parts after this one where something said changes.
    fn later<T: Dated>(&self, values: &[T]) -> Option<String> {
        let telling = self.telling?;
        let parts: Vec<String> = values
            .iter()
            .filter_map(Dated::since)
            .filter(|since| !telling.holds(self.id, since))
            .map(|since| self.part(since))
            .collect();
        (!parts.is_empty()).then(|| format!("changes later, from {}", parts.join(" and ")))
    }

    fn dated(&self, holds: &Holds, value: &PropertyValue) -> String {
        let words = value.words();
        let mut said = match holds {
            Holds::Root => words
                .iter()
                .map(|one| self.person(one))
                .collect::<Vec<_>>()
                .join(" · "),
            Holds::Moment => words
                .iter()
                .map(|one| self.moment(one))
                .collect::<Vec<_>>()
                .join(" · "),
            Holds::WhoKnows => words
                .iter()
                .map(|one| stance(one))
                .collect::<Vec<_>>()
                .join(" · "),
            _ => words.join(" · "),
        };
        if let Some(since) = value.since.as_deref() {
            said.push_str(&format!(" (since {})", self.part(since)));
        }
        if let Some(source) = value.source.as_deref() {
            said.push_str(&format!(" [source: {source}]"));
        }
        said
    }

    fn ahead(&self, value: &PropertyValue) -> Vec<String> {
        let mut said = Vec::new();
        if let Some(planned) = &value.planned {
            let place = match (planned.within.as_deref(), planned.was.as_deref()) {
                (Some(part), _) => format!("in {}", self.part(part)),
                (None, Some(gone)) => format!("in a part since deleted ({gone})"),
                (None, None) => "with no part decided yet".to_owned(),
            };
            said.push(format!("planned: {} {place}", stance(&planned.value)));
        }
        if let Some(believes) = value.believes.as_deref() {
            said.push(format!("believes until then: {believes}"));
        }
        said
    }

    /// A root or the reader by name, with its id.
    fn person(&self, written: &str) -> String {
        if written == READER {
            return "the reader".to_owned();
        }
        let id = reference_path(self.id, written).and_then(|path| path.to_str().map(str::to_owned));
        match id
            .as_deref()
            .and_then(|id| Some((self.pages.name_of(id)?, id)))
        {
            Some((name, id)) => format!("{name} ({id})"),
            None => written.to_owned(),
        }
    }

    fn label_of(&self, id: &str) -> Option<String> {
        let at = self.pages.nodes.iter().position(|node| node.id == id)?;
        Some(tree::short_label(&self.pages.nodes, at))
    }

    /// The part a `since` names, by its label.
    fn part(&self, since: &str) -> String {
        if since == "always" {
            return "the start".to_owned();
        }
        let now = reference_path(self.id, since).and_then(|path| {
            let path = path.to_str()?;
            let moved = self.pages.locations.as_ref();
            Some(moved.map_or(path, |moved| moved.current(path)).to_owned())
        });
        now.and_then(|id| self.label_of(&id)).map_or_else(
            || "a part that is no longer there".to_owned(),
            |label| format!("«{label}»"),
        )
    }

    /// A moment as she wrote it, or the part's label when it names one.
    fn moment(&self, written: &str) -> String {
        if written.ends_with(".md") {
            self.part(written)
        } else {
            written.to_owned()
        }
    }

    fn label(&self, labels: &[Labelled]) -> Vec<String> {
        let Some(telling) = self.telling else {
            return labels
                .iter()
                .map(|one| match one.since.as_deref() {
                    Some(since) => format!("{} (since {})", one.value, self.part(since)),
                    None => one.value.clone(),
                })
                .collect();
        };
        let held = holding(labels, telling.at(), |since| {
            telling.position(self.id, since)
        });
        let mut said: Vec<String> = held.iter().map(|one| one.now.value.clone()).collect();
        said.extend(self.later(labels));
        said
    }

    /// The root's own label, those it connects to and those that connect to it.
    fn connections(&self, front: &str) -> Vec<String> {
        let mut lines = Vec::new();
        let own = self.label(&read_label(front));
        if !own.is_empty() {
            lines.push(format!("- label: {}", own.join("; ")));
        }
        for connection in read_connections(front) {
            let said = self.label(&connection.labels).join("; ");
            lines.push(format!("- {}: {said}", self.person(&connection.with)));
        }
        lines.extend(self.told_by_others());
        if !lines.is_empty() {
            lines.insert(0, "connections:".to_owned());
        }
        lines
    }

    fn told_by_others(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for source in &self.pages.sources {
            if source.id == self.id
                || withheld(&source.source)
                || kept_from_team(self.pages.work, &source.id)
            {
                continue;
            }
            let text = turned(&source.source);
            let other = Told {
                pages: self.pages,
                telling: self.telling,
                id: &source.id,
            };
            for connection in read_connections(split(&text).front) {
                let to = reference_path(&source.id, &connection.with);
                if to.as_deref().and_then(|path| path.to_str()) == Some(self.id) {
                    let said = other.label(&connection.labels).join("; ");
                    lines.push(format!("- from {} ({}): {said}", source.name, source.id));
                }
            }
        }
        lines
    }
}

/// The keys told elsewhere in the page, or that only say how Vivarium draws and keeps the file.
const TOLD_ELSEWHERE: [&str; 10] = [
    "sources",
    "verified",
    "generated",
    "x-vivarium-properties",
    "x-vivarium-connections",
    "x-vivarium-label",
    "x-vivarium-order",
    "x-vivarium-context",
    "x-vivarium-hidden-links",
    "x-vivarium-dismissed-links",
];

/// What else the header says, her own keys among them, each under its own words.
fn others(front: &str) -> Vec<String> {
    let Some(Data::Map(entries)) = read_front(front) else {
        return Vec::new();
    };
    entries
        .iter()
        .filter(|(key, _)| !TOLD_ELSEWHERE.contains(&key.as_str()))
        .filter(|(key, _)| !PLAIN.iter().any(|(plain, _)| plain == key))
        .map(|(key, value)| {
            let words = key.trim_start_matches("x-vivarium-").replace('-', " ");
            format!("{words}: {}", compact(value))
        })
        .collect()
}

fn compact(data: &Data) -> String {
    match data {
        Data::List(items) => items.iter().map(compact).collect::<Vec<_>>().join(", "),
        Data::Map(entries) => entries
            .iter()
            .map(|(key, value)| format!("{key} {}", compact(value)))
            .collect::<Vec<_>>()
            .join("; "),
        other => other.word().unwrap_or_default(),
    }
}

/// The values grouped by whom or what they are about, in the order first written.
fn by_subject(values: &[PropertyValue]) -> Vec<Vec<&PropertyValue>> {
    let mut groups: Vec<Vec<&PropertyValue>> = Vec::new();
    for value in values {
        let found = groups.iter_mut().find(|group| {
            group
                .first()
                .is_some_and(|first| first.who == value.who && first.of == value.of)
        });
        match found {
            Some(group) => group.push(value),
            None => groups.push(vec![value]),
        }
    }
    groups
}

fn stance(word: &str) -> String {
    match word {
        "not-yet" => "does not know yet".to_owned(),
        other => other.to_owned(),
    }
}

pub(crate) const DESCRIPTION: &str = "description";

pub(crate) const SOURCES: &str = "sources";

/// One of the places a root says its values come from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RootSourceView {
    /// What a value names it with.
    pub id: String,
    /// The path it is at, as the file writes it.
    pub resource: String,
}

/// A root's line and its sources.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RootPageData {
    /// «En una línea», empty when the root says none.
    pub description: String,
    /// The sources that have an id.
    pub sources: Vec<RootSourceView>,
    /// The connections other roots write towards this one, so that both pages show them (E141).
    pub incoming: Vec<IncomingConnection>,
    /// The properties of other roots that link this one, which shows on both pages (P6).
    pub linked_from: Vec<IncomingLink>,
    /// What this root knows or suspects, as the roots that keep it say it.
    pub knows: Vec<IncomingKnowledge>,
}

/// What a root keeps about another knowing it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct IncomingKnowledge {
    /// The root that keeps it.
    pub from: String,
    /// Every value it has had for this one, in the order of the file.
    pub values: Vec<PropertyValueView>,
}

/// A property of another root that names this one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct IncomingLink {
    /// The root that has the property.
    pub from: String,
    /// The name of the property.
    pub property: String,
}

/// A connection written on another root's file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct IncomingConnection {
    /// The root that writes it.
    pub from: String,
    /// The connection, as that file writes it.
    pub connection: ConnectionView,
}

/// A property some root of the work has, and what it holds there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct UsedProperty {
    /// Its name.
    pub name: String,
    /// What it holds.
    pub holds: String,
}

pub(crate) fn page_of(source: &str) -> RootPageData {
    let turned = roots::turned(source);
    let Some(data) = read_front(split(&turned).front) else {
        return RootPageData {
            description: String::new(),
            sources: Vec::new(),
            incoming: Vec::new(),
            linked_from: Vec::new(),
            knows: Vec::new(),
        };
    };
    let word = |one: &Data, name: &str| one.get(name).and_then(Data::word);
    let sources = data.get(SOURCES).map_or(&[][..], Data::items);
    RootPageData {
        description: word(&data, DESCRIPTION).unwrap_or_default(),
        sources: sources
            .iter()
            .filter_map(|one| {
                Some(RootSourceView {
                    id: word(one, "id")?,
                    resource: word(one, "resource")?,
                })
            })
            .collect(),
        incoming: Vec::new(),
        linked_from: Vec::new(),
        knows: Vec::new(),
    }
}

/// The roots but `root_id` as the lists of a page read them: each one's id and its front matter in the
/// new format. The three lists are made of one reading.
pub(crate) fn other_fronts(roots: Vec<RootSource>, root_id: &str) -> Vec<(String, String)> {
    roots
        .into_iter()
        .filter(|root| root.id != root_id)
        .map(|root| {
            let turned = roots::turned(&root.source);
            let front = split(&turned).front.to_owned();
            (root.id, front)
        })
        .collect()
}

/// The connections the other roots of the work write towards `root_id`.
pub(crate) fn incoming(others: &[(String, String)], root_id: &str) -> Vec<IncomingConnection> {
    let mut found = Vec::new();
    for (id, front) in others {
        for one in read_connections(front) {
            let view = views::connection(&one);
            let target = roots::reference_path(id, &view.with);
            if target.as_deref() == Some(Path::new(root_id)) {
                found.push(IncomingConnection {
                    from: id.clone(),
                    connection: view,
                });
            }
        }
    }
    found
}

/// The properties of the other roots that hold a root and say this one.
pub(crate) fn linked_from(others: &[(String, String)], root_id: &str) -> Vec<IncomingLink> {
    let mut found = Vec::new();
    for (id, front) in others {
        let names =
            |word: &String| roots::reference_path(id, word).as_deref() == Some(Path::new(root_id));
        found.extend(
            read_properties(front)
                .into_iter()
                .filter(|one| one.holds == Holds::Root)
                .filter(|one| {
                    one.values
                        .iter()
                        .flat_map(|value| value.words())
                        .any(|word| names(&word))
                })
                .map(|one| IncomingLink {
                    from: id.clone(),
                    property: one.name,
                }),
        );
    }
    found
}

/// What the other roots say this one knows.
pub(crate) fn knows(others: &[(String, String)], root_id: &str) -> Vec<IncomingKnowledge> {
    let mut found = Vec::new();
    for (id, front) in others {
        let values: Vec<_> = read_properties(front)
            .iter()
            .filter(|one| one.holds == Holds::WhoKnows)
            .flat_map(|one| views::property(one).values)
            .filter(|value| {
                let who = value
                    .who
                    .as_deref()
                    .and_then(|who| roots::reference_path(id, who));
                who.as_deref() == Some(Path::new(root_id))
            })
            .collect();
        if !values.is_empty() {
            found.push(IncomingKnowledge {
                from: id.clone(),
                values,
            });
        }
    }
    found
}

/// A root after a property was taken out of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RemovedProperty {
    /// What the root says now.
    pub properties: RootProperties,
    /// What to take the removal back with.
    pub undo: String,
}

#[cfg(test)]
mod tests {
    use crate::roots::page::page_of;
    use crate::roots::property_views::change::described;

    #[test]
    fn the_line_and_the_sources_are_read_and_the_line_is_written_alone() {
        let file = "---\ntype: Character\ntitle: Nora\nsources:\n  - { id: a1, resource: ../../branches/one.md }\n  - resource: ../../branches/two.md\n---\ntext\n";
        let page = page_of(file);
        assert_eq!(page.description, "");
        assert_eq!(page.sources.len(), 1);
        let front = "---\ntype: Character\ntitle: Nora\n---\n";
        let said = described(front, "Keeps the key").unwrap_or_default();
        assert_eq!(
            said,
            "---\ntype: Character\ntitle: Nora\ndescription: Keeps the key\n---\n"
        );
        assert_eq!(described(&said, "").unwrap_or_default(), front);
    }
}

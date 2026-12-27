//! The roots of a work and the typed links between them, as the agents walk them: derived from the
//! author's saved files each time, with a line for each root and never its whole text.

use std::collections::BTreeSet;

use vivarium_core::{
    MentionNames, RootHeader, markdown_links, markdown_prose, normalize_name,
    says_more_than_its_links, split, with_media_stand_ins,
};

use super::{
    DISMISSED_LINKS, HIDDEN_LINKS, LINKS, RootSource, live_id, reference_path, root_sources,
    withheld,
};
use crate::payload::RootType;
use crate::store::Directory;

/// How a link that is only a Markdown link in a root's text is called.
pub(crate) const TEXT_LINK: &str = "mention in the text";
/// How a link the author drew without giving it words is called.
const DRAWN_LINK: &str = "link the author drew";
/// The longest line that says what a root is.
const SUMMARY: usize = 260;
/// The longest words of a link or a relationship.
const WORDS: usize = 140;

/// A root as the graph shows it.
pub(crate) struct GraphRoot {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) type_id: String,
    /// The first line of its text that is neither a heading nor a picture, clipped.
    pub(crate) summary: String,
    /// The words the author gave the relationship, when the root is one.
    pub(crate) says: Option<String>,
    pub(crate) deprecated: bool,
}

/// A link from one root to another, with what it says.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct GraphLink {
    pub(crate) from: String,
    pub(crate) to: String,
    /// The label the author gave it, or the field's label.
    pub(crate) kind: String,
    /// The field that holds it; empty for a link in the text.
    key: String,
}

impl GraphLink {
    /// Whether it is of the kind asked for, by its words or by the field that holds it.
    pub(crate) fn is(&self, kind: &str) -> bool {
        let wanted = normalize_name(kind.trim());
        normalize_name(&self.kind) == wanted || normalize_name(&self.key) == wanted
    }
}

/// The work's roots and links. A root she set to never go to the team is not in it, nor its links.
pub(crate) struct RootGraph {
    pub(crate) roots: Vec<GraphRoot>,
    pub(crate) links: Vec<GraphLink>,
    withheld: BTreeSet<String>,
    mentioned: BTreeSet<String>,
}

impl RootGraph {
    /// Reads the graph, with the roots `passage` names; none when the work has moved.
    pub(crate) fn read(
        work: &Directory,
        types: &[RootType],
        label_key: Option<&str>,
        passage: &str,
    ) -> Option<Self> {
        let sources = root_sources(work);
        let mut graph = Self {
            roots: Vec::new(),
            links: Vec::new(),
            withheld: BTreeSet::new(),
            mentioned: mentions_in(&sources, passage),
        };
        let mut links = BTreeSet::new();
        for source in &sources {
            let parts = split(&source.source);
            let Some(header) = RootHeader::read(parts.front) else {
                continue;
            };
            if withheld(&source.source) {
                graph.withheld.insert(source.id.clone());
                continue;
            }
            let from = Linker {
                work,
                sources: &sources,
                from: &source.id,
            };
            from.declared(types, &header, &mut links);
            from.in_text(&header, parts.body, &mut links);
            graph.roots.push(read_one(source, &header, label_key));
        }
        graph.links = links
            .into_iter()
            .filter(|link| !graph.withheld.contains(&link.to))
            .collect();
        graph
            .mentioned
            .retain(|id| !graph.withheld.contains(id.as_str()));
        work.is_current().then_some(graph)
    }

    pub(crate) fn root(&self, id: &str) -> Option<&GraphRoot> {
        let at = self
            .roots
            .binary_search_by(|root| root.id.as_str().cmp(id))
            .ok()?;
        self.roots.get(at)
    }

    /// Whether she set the root to never go to the team.
    pub(crate) fn withholds(&self, id: &str) -> bool {
        self.withheld.contains(id)
    }

    /// The roots the passage names.
    pub(crate) fn mentioned(&self) -> &BTreeSet<String> {
        &self.mentioned
    }
}

/// The ids of the roots `passage` names, by their names and aliases.
pub(crate) fn mentioned_ids(work: &Directory, passage: &str) -> Option<BTreeSet<String>> {
    let found = mentions_in(&root_sources(work), passage);
    work.is_current().then_some(found)
}

pub(super) fn mentions_in(roots: &[RootSource], passage: &str) -> BTreeSet<String> {
    let names = MentionNames::new(roots.iter().flat_map(|root| {
        std::iter::once(root.name.as_str())
            .chain(root.aliases.iter().map(String::as_str))
            .map(|name| (root.id.as_str(), name))
    }));
    names
        .appearances(passage)
        .into_iter()
        .map(|hit| hit.root.to_owned())
        .collect()
}

fn read_one(source: &RootSource, header: &RootHeader<'_>, label_key: Option<&str>) -> GraphRoot {
    // The body as she wrote it: the words said in place of a header's picture would pass for its first line.
    let told: Vec<&str> = split(&source.source)
        .body
        .lines()
        .filter(|line| !line.starts_with('#') && !only_shows(line))
        .collect();
    let line = markdown_prose(&told.join("\n"))
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(|line| clip(line, SUMMARY))
        .unwrap_or_default();
    GraphRoot {
        id: source.id.clone(),
        name: source.name.clone(),
        type_id: header.text("type").unwrap_or_default().to_owned(),
        summary: line,
        says: label_key
            .and_then(|key| header.text(key))
            .filter(|words| !words.trim().is_empty())
            .map(|words| clip(words, WORDS)),
        deprecated: header.status() == "deprecated",
    }
}

/// Whether all a line has is pictures, sounds or films.
fn only_shows(line: &str) -> bool {
    with_media_stand_ins(line) != line && !says_more_than_its_links(&line.replace("![", "["))
}

fn clip(text: &str, limit: usize) -> String {
    let mut chars = text.chars();
    let mut kept: String = chars.by_ref().take(limit).collect();
    if chars.next().is_some() {
        kept.push('…');
    }
    kept
}

/// The links that start at one root.
struct Linker<'a> {
    work: &'a Directory,
    sources: &'a [RootSource],
    from: &'a str,
}

impl Linker<'_> {
    /// The root a path written in this one leads to, following one that was replaced.
    fn target(&self, path: &str) -> Option<String> {
        let target = reference_path(self.from, path)?;
        let target = target.to_str()?;
        let find = |id: &str| {
            self.sources
                .binary_search_by(|root| root.id.as_str().cmp(id))
                .ok()
        };
        let at = find(target).or_else(|| find(&live_id(self.work, target)?))?;
        let id = self.sources.get(at)?.id.clone();
        (id != self.from).then_some(id)
    }

    fn link(&self, to: String, kind: &str, key: &str) -> GraphLink {
        GraphLink {
            from: self.from.to_owned(),
            to,
            kind: kind.to_owned(),
            key: key.to_owned(),
        }
    }

    /// The links its header holds: the ones she drew and the ones its fields name.
    fn declared(
        &self,
        types: &[RootType],
        header: &RootHeader<'_>,
        links: &mut BTreeSet<GraphLink>,
    ) {
        let kind = types
            .iter()
            .find(|kind| header.text("type") == Some(kind.id.as_str()));
        for key in header.keys() {
            if key == HIDDEN_LINKS || key == DISMISSED_LINKS {
                continue;
            }
            if key == LINKS {
                self.drawn(header, links);
                continue;
            }
            let label = kind
                .and_then(|kind| kind.fields.iter().find(|field| field.key == key))
                .map_or(key, |field| field.label.as_str());
            for value in header.values(key) {
                if let Some(to) = self.target(&value) {
                    links.insert(self.link(to, label, key));
                }
            }
        }
    }

    fn drawn(&self, header: &RootHeader<'_>, links: &mut BTreeSet<GraphLink>) {
        let columns = ["to".to_owned(), "label".to_owned()];
        for row in header.records(LINKS, &columns) {
            let [Some(path), words] = row.as_slice() else {
                continue;
            };
            let words = words.map(str::trim).filter(|words| !words.is_empty());
            if let Some(to) = self.target(path) {
                links.insert(self.link(to, &clip(words.unwrap_or(DRAWN_LINK), WORDS), LINKS));
            }
        }
    }

    /// The Markdown links of its text, but those she hid and those a field already says.
    fn in_text(&self, header: &RootHeader<'_>, body: &str, links: &mut BTreeSet<GraphLink>) {
        let hidden: BTreeSet<String> = header
            .values(HIDDEN_LINKS)
            .iter()
            .filter_map(|path| self.target(path))
            .collect();
        for path in markdown_links(body).filter_map(link_path) {
            let Some(to) = self.target(&path) else {
                continue;
            };
            let said = links
                .iter()
                .any(|link| link.from == self.from && link.to == to);
            if !said && !hidden.contains(&to) {
                links.insert(self.link(to, TEXT_LINK, ""));
            }
        }
    }
}

impl RootSource {
    /// The files of the work that the root's own text links to.
    pub(crate) fn linked_files(&self) -> BTreeSet<String> {
        markdown_links(split(&self.source).body)
            .filter_map(link_path)
            .filter_map(|link| reference_path(&self.id, &link))
            .map(|path| path.display().to_string())
            .collect()
    }
}

pub(crate) fn link_path(link: String) -> Option<String> {
    let path = link.split(['#', '?']).next()?;
    if path.contains(':') || path.starts_with("//") {
        return None;
    }
    Some(path.to_owned())
}

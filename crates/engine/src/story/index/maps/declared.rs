use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use vivarium_core::{Knowledge, READER, RootHeader, markdown_links, split};

use super::{Appearances, MapEdge, MapEdgeKind, MapFact, MapNode, Scope, knowledge_at};
use crate::roots::knowers::{self, KNOWN_BY};
use crate::roots::payload::RootSummary;
use crate::roots::{
    DISMISSED_LINKS, HIDDEN_LINKS, LINKS, RootSource, Telling, link_path, live_id, reference_path,
    root_sources,
};
use crate::store::index::Cache;
use crate::store::{Directory, hash};
use crate::story::index::Relation;

/// How many scenes a place, an object or any other root must share with a character before the map
/// suggests a line between them.
pub(crate) const SUGGESTION_SCENES: usize = 2;

const MEMBERS: &str = "x-vivarium-between";
const LABEL: &str = "x-vivarium-label";
const UNKNOWN_BY: &str = "x-vivarium-unknown-by";

#[derive(Deserialize, Serialize)]
pub(super) struct Declared {
    pub(super) roots: Vec<Root>,
}

#[derive(Deserialize, Serialize)]
pub(super) struct Root {
    pub(super) summary: RootSummary,
    pub(super) links: Vec<String>,
    /// The roots the root's own text links to, except the links the author does not want drawn.
    #[serde(default)]
    pub(super) text_links: Vec<String>,
    /// The labelled links the root starts: the roots they go to and what each says.
    #[serde(default)]
    pub(super) labelled: Vec<Labelled>,
    /// The roots a suggestion from this root was dismissed for.
    #[serde(default)]
    pub(super) dismissed: Vec<String>,
    pub(super) members: Vec<String>,
    pub(super) label: String,
    knowledge: Vec<Declaration>,
    sources: Vec<String>,
    draft: bool,
}

/// A link the author drew from one root to another, with the words she put on it.
#[derive(Clone, Deserialize, Serialize)]
pub(super) struct Labelled {
    pub(super) to: String,
    pub(super) label: Option<String>,
}

#[derive(Deserialize, Serialize)]
struct Declaration {
    who: String,
    since: Option<String>,
    /// The scene the line says it is known since, inside the part it names.
    #[serde(default)]
    scene: Option<String>,
    /// Only a suspicion, which is not knowing.
    #[serde(default)]
    suspects: bool,
}

/// One line of what a root says about who knows it: who, since which part and which scene of it.
pub(crate) struct KnownLine {
    pub(crate) who: String,
    /// The part (or chapter) it is known since, as a branch id; `always`; none for «does not know».
    pub(crate) since: Option<String>,
    pub(crate) scene: Option<String>,
}

/// The lines of a root's known-by and unknown-by fields.
pub(crate) fn known_lines(id: &str, header: &RootHeader<'_>) -> Vec<KnownLine> {
    declarations(id, header)
        .into_iter()
        .map(|line| KnownLine {
            who: line.who,
            // A suspicion is not knowing: the line reads as «does not know».
            since: line.since.filter(|_| !line.suspects),
            scene: line.scene.filter(|_| !line.suspects),
        })
        .collect()
}

/// A nickname only some characters use, as a root's alias-used-by line says it.
pub(crate) struct AliasLine {
    pub(crate) alias: String,
    pub(crate) who: String,
    pub(crate) since: Option<String>,
    pub(crate) scene: Option<String>,
}

pub(crate) const ALIAS_USED_BY: &str = "x-vivarium-alias-used-by";

/// The lines of a root's alias-used-by field: who uses which nickname, since which part and scene.
pub(crate) fn alias_lines(id: &str, header: &RootHeader<'_>) -> Vec<AliasLine> {
    let columns = ["who".to_owned(), "since".to_owned(), "alias".to_owned()];
    header
        .records(ALIAS_USED_BY, &columns)
        .into_iter()
        .filter_map(|row| {
            let [Some(who), since, Some(alias)] = row.as_slice() else {
                return None;
            };
            let alias = alias.trim();
            if alias.is_empty() {
                return None;
            }
            let (since, scene) = since_of(id, since.unwrap_or_default())?;
            Some(AliasLine {
                alias: alias.to_owned(),
                who: reference(id, who)?,
                since,
                scene,
            })
        })
        .collect()
}

/// A `since` cell: a path, with the scene's id after a `#` when the line is about a scene. An empty
/// cell means always.
fn since_of(id: &str, cell: &str) -> Option<(Option<String>, Option<String>)> {
    let cell = cell.trim();
    if cell.is_empty() || cell == "always" {
        return Some((None, None));
    }
    let (path, scene) = match cell.split_once('#') {
        Some((path, scene)) => (
            path,
            Some(scene.trim().to_owned()).filter(|s| !s.is_empty()),
        ),
        None => (cell, None),
    };
    Some((Some(reference(id, path)?), scene))
}

pub(super) fn read_declared(directory: &Directory, cache: Option<&Cache>) -> Declared {
    let sources = root_sources(directory);
    let stamped: Vec<_> = sources
        .iter()
        .map(|root| (&root.id, hash(root.source.as_bytes())))
        .collect();
    let fingerprint = serde_json::to_vec(&(7, stamped))
        .ok()
        .map(|bytes| hash(&bytes));
    let indexed = cache.zip(fingerprint.as_deref());
    if let Some(graph) = indexed.and_then(|(cache, stamp)| cache.read_declared(stamp)) {
        return resolve_moved_roots(directory, graph);
    }
    let graph = Declared {
        roots: sources.iter().filter_map(Root::read).collect(),
    };
    if let Some((cache, stamp)) = indexed {
        cache.replace_declared(stamp, &graph);
    }
    resolve_moved_roots(directory, graph)
}

fn resolve_moved_roots(directory: &Directory, mut graph: Declared) -> Declared {
    let ids: BTreeSet<_> = graph
        .roots
        .iter()
        .map(|root| root.summary.id.clone())
        .collect();
    let mut moved = BTreeMap::new();
    for root in &mut graph.roots {
        let mut resolve = |target: &str| {
            let id = if ids.contains(target) {
                target.to_owned()
            } else {
                moved
                    .entry(target.to_owned())
                    .or_insert_with(|| live_id(directory, target))
                    .as_ref()?
                    .clone()
            };
            (id != root.summary.id && ids.contains(&id)).then_some(id)
        };
        root.labelled.retain_mut(|link| {
            let Some(to) = resolve(&link.to) else {
                return false;
            };
            link.to = to;
            true
        });
        for targets in [
            &mut root.links,
            &mut root.text_links,
            &mut root.members,
            &mut root.dismissed,
        ] {
            *targets = targets
                .iter()
                .filter_map(|target| resolve(target))
                .collect();
            targets.sort();
            targets.dedup();
        }
        root.knowledge.retain_mut(|declaration| {
            let Some(who) = resolve(&declaration.who) else {
                return false;
            };
            declaration.who = who;
            true
        });
    }
    graph
}

/// The roots with what holds at one branch, which a map of a chapter labels its lines with. Read
/// anew each time: the cache holds what holds last.
pub(super) fn read_declared_at(directory: &Directory, telling: &Telling<'_>) -> Declared {
    let roots = root_sources(directory)
        .iter()
        .filter_map(|source| {
            let parts = split(&source.source);
            let front = telling.seen(&source.id, parts.front);
            Root::read_as(source, &format!("{front}{}", parts.body))
        })
        .collect();
    resolve_moved_roots(directory, Declared { roots })
}

impl Root {
    fn read(source: &RootSource) -> Option<Self> {
        Self::read_as(source, source.seen())
    }

    fn read_as(source: &RootSource, file: &str) -> Option<Self> {
        let parts = split(file);
        let header = RootHeader::read(parts.front)?;
        // An obsolete root stays on disk and leaves the map.
        if header.status() == "deprecated" {
            return None;
        }
        let hidden = paths(&source.id, header.values(HIDDEN_LINKS));
        let text_links: Vec<_> =
            paths(&source.id, markdown_links(parts.body).filter_map(link_path))
                .into_iter()
                .filter(|to| !hidden.contains(to))
                .collect();
        let links = paths(
            &source.id,
            header.field_values_except(&[
                MEMBERS,
                KNOWN_BY,
                UNKNOWN_BY,
                LINKS,
                HIDDEN_LINKS,
                DISMISSED_LINKS,
            ]),
        );
        let label = header.text(LABEL).filter(|label| !label.trim().is_empty());
        let sources = header
            .records("sources", &["resource".to_owned()])
            .into_iter()
            .filter_map(|row| row.into_iter().flatten().next())
            .filter_map(|path| link_path(path.to_owned()));
        Some(Self {
            summary: source.summary(&header),
            links,
            text_links,
            labelled: labelled_links(&source.id, &header),
            dismissed: paths(&source.id, header.values(DISMISSED_LINKS)),
            members: paths(&source.id, header.values(MEMBERS)),
            label: label.unwrap_or(&source.name).to_owned(),
            knowledge: declarations(&source.id, &header),
            sources: paths(&source.id, sources),
            draft: header.status() == "draft",
        })
    }

    /// The words the author put on the relationship's line, when she put any: the name of its file is not a label.
    pub(super) fn own_label(&self) -> Option<String> {
        (self.label != self.summary.name).then(|| self.label.clone())
    }

    /// The two roots this root is between, when it is a relationship.
    pub(super) fn relation(&self) -> Option<Relation> {
        Relation::new(&self.summary.id, &self.members)
    }

    fn relationship_kind(&self, scope: &Scope<'_>) -> MapEdgeKind {
        let sources = self
            .sources
            .iter()
            .filter_map(|source| scope.positions.get(source.as_str()))
            .map(|&at| scope.branches[at].firm);
        let mut has_unsettled = false;
        let mut has_firm = false;
        for firm in sources {
            has_firm |= firm;
            has_unsettled |= !firm;
        }
        if self.draft || (has_unsettled && !has_firm) {
            MapEdgeKind::Draft
        } else {
            MapEdgeKind::Relationship
        }
    }

    /// Whether the root says, in its known-by or unknown-by lines, something about `who`.
    pub(super) fn mentions_in_knowledge(&self, who: &str) -> bool {
        self.knowledge.iter().any(|entry| entry.who == who)
    }

    pub(super) fn declares_knowledge(&self) -> bool {
        !self.knowledge.is_empty()
    }

    /// Who suspects it at the end of the scope without knowing it there.
    pub(super) fn suspected_by(&self, scope: &Scope<'_>) -> BTreeMap<&str, Knowledge> {
        let known = self.known_by(scope);
        self.states(scope, true)
            .into_iter()
            .filter(|(who, state)| {
                *state != Knowledge::Unknown
                    && known
                        .get(who)
                        .is_none_or(|known| *known == Knowledge::Unknown)
            })
            .collect()
    }

    pub(super) fn known_by(&self, scope: &Scope<'_>) -> BTreeMap<&str, Knowledge> {
        self.states(scope, false)
    }

    fn states(&self, scope: &Scope<'_>, suspicions: bool) -> BTreeMap<&str, Knowledge> {
        states(&self.knowledge, self.draft, scope, suspicions)
    }
}

/// Where each one declared stands at the end of the scope: knowing, or only suspecting.
fn states<'a>(
    declared: &'a [Declaration],
    draft: bool,
    scope: &Scope<'_>,
    suspicions: bool,
) -> BTreeMap<&'a str, Knowledge> {
    let mut states = BTreeMap::new();
    for entry in declared {
        let since = entry
            .since
            .as_deref()
            .filter(|_| entry.suspects == suspicions);
        if suspicions && since.is_none() {
            continue;
        }
        let state = match since {
            None => Knowledge::Unknown,
            Some("always") => knowledge_at(0, scope.through, draft),
            Some(id) => {
                let Some(&at) = scope.positions.get(id) else {
                    continue;
                };
                knowledge_at(
                    at,
                    scope.through,
                    scope.branches[at].saved_status.is_some() && !scope.branches[at].firm,
                )
            }
        };
        states
            .entry(entry.who.as_str())
            .and_modify(|previous: &mut Knowledge| *previous = (*previous).max(state))
            .or_insert(state);
    }
    states
}

/// What a root's own file says whoever reads knows of it. Read from the file each time: the
/// reader is no root, so the declarations kept of the work do not have it.
pub(super) struct Readers {
    declared: Vec<Declaration>,
    draft: bool,
}

impl Readers {
    pub(super) fn of(source: &RootSource) -> Self {
        let header = RootHeader::read(split(source.seen()).front);
        let draft = header
            .as_ref()
            .is_some_and(|header| header.status() == "draft");
        let mut declared = header.map_or_else(Vec::new, |header| declarations(&source.id, &header));
        declared.retain(|one| one.who == READER);
        Self { declared, draft }
    }

    pub(super) fn says_nothing(&self) -> bool {
        self.declared.is_empty()
    }

    /// Whether the reader knows it, and whether they only suspect it, at the end of the scope.
    pub(super) fn at(&self, scope: &Scope<'_>) -> (Option<Knowledge>, Option<Knowledge>) {
        let known = states(&self.declared, self.draft, scope, false)
            .get(READER)
            .copied();
        let suspected = states(&self.declared, self.draft, scope, true)
            .get(READER)
            .copied()
            .filter(|state| *state != Knowledge::Unknown)
            .filter(|_| known.is_none_or(|known| known == Knowledge::Unknown));
        (known, suspected)
    }
}

/// The labelled links a root's front matter lists, each to a root other than itself.
fn labelled_links(id: &str, header: &RootHeader<'_>) -> Vec<Labelled> {
    let columns = ["to".to_owned(), "label".to_owned()];
    header
        .records(LINKS, &columns)
        .into_iter()
        .filter_map(|row| {
            let [Some(to), label] = row.as_slice() else {
                return None;
            };
            let label = label.map(str::trim).filter(|label| !label.is_empty());
            Some(Labelled {
                to: reference(id, to)?,
                label: label.map(str::to_owned),
            })
        })
        .collect()
}

fn declarations(id: &str, header: &RootHeader<'_>) -> Vec<Declaration> {
    let known = knowers::entries(header, KNOWN_BY)
        .into_iter()
        .filter_map(|line| {
            let (since, scene) = match line.since?.split_once('#') {
                Some((path, scene)) => (
                    path,
                    Some(scene.trim().to_owned()).filter(|s| !s.is_empty()),
                ),
                None => (line.since?, None),
            };
            let since = match since {
                knowers::ALWAYS => knowers::ALWAYS.to_owned(),
                path => reference(id, path)?,
            };
            Some(Declaration {
                who: reference(id, line.who)?,
                since: Some(since),
                scene,
                suspects: line.suspects,
            })
        });
    let unknown = paths(id, header.values(UNKNOWN_BY))
        .into_iter()
        .map(|who| Declaration {
            who,
            since: None,
            scene: None,
            suspects: false,
        });
    known.chain(unknown).collect()
}

fn reference(from: &str, to: &str) -> Option<String> {
    if to == READER {
        return Some(READER.to_owned());
    }
    let path = reference_path(from, to)?;
    let id = path.to_str()?.to_owned();
    (id != from).then_some(id)
}

fn paths(from: &str, targets: impl IntoIterator<Item = String>) -> Vec<String> {
    targets
        .into_iter()
        .filter_map(|to| reference(from, &to))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

impl Declared {
    pub(super) fn project(
        &self,
        scope: &Scope<'_>,
        appearances: &Appearances,
    ) -> (Vec<MapNode>, Vec<MapEdge>) {
        let visible = self.visible_roots(scope, appearances);
        let mut edges = BTreeSet::new();
        let mut facts = BTreeMap::<&str, Vec<MapFact>>::new();
        for root in &self.roots {
            edges.extend(relationships(root, scope, &visible));
            let id = root.summary.id.as_str();
            if visible.contains(id) {
                edges.extend(
                    root.links
                        .iter()
                        .chain(&root.text_links)
                        .filter(|to| visible.contains(to.as_str()))
                        .map(|to| MapEdge::between(id, to, MapEdgeKind::Link)),
                );
                edges.extend(
                    root.labelled
                        .iter()
                        .filter(|link| visible.contains(link.to.as_str()))
                        .map(|link| {
                            let mut edge = MapEdge::between(id, &link.to, MapEdgeKind::Labelled);
                            edge.label.clone_from(&link.label);
                            edge
                        }),
                );
            }
            add_knowledge(root, scope, &visible, &mut edges, &mut facts);
        }
        let suggested = self.suggestions(&visible, &edges, appearances);
        edges.extend(suggested);
        let nodes = self.map_nodes(&visible, (scope, appearances), facts);
        (nodes, edges.into_iter().collect())
    }

    /// A dashed line from each place, object or other root to each character it coincides with in at
    /// least [`SUGGESTION_SCENES`] scenes, when nothing joins them yet and the author did not dismiss it.
    fn suggestions(
        &self,
        visible: &BTreeSet<&str>,
        drawn: &BTreeSet<MapEdge>,
        appearances: &Appearances,
    ) -> Vec<MapEdge> {
        let joined: BTreeSet<(&str, &str)> = drawn
            .iter()
            .map(|edge| (edge.from.as_str(), edge.to.as_str()))
            .collect();
        let dismissed: BTreeMap<&str, &Vec<String>> = self
            .roots
            .iter()
            .map(|root| (root.summary.id.as_str(), &root.dismissed))
            .collect();
        appearances
            .coincidences
            .iter()
            .filter(|(_, scenes)| **scenes >= SUGGESTION_SCENES)
            .filter(|((other, person), _)| {
                visible.contains(other.as_str())
                    && visible.contains(person.as_str())
                    && !dismissed
                        .get(other.as_str())
                        .is_some_and(|roots| roots.contains(person))
            })
            .map(|((other, person), scenes)| {
                let mut edge = MapEdge::between(other, person, MapEdgeKind::Suggested);
                edge.count = u32::try_from(*scenes).ok();
                edge
            })
            .filter(|edge| !joined.contains(&(edge.from.as_str(), edge.to.as_str())))
            .collect()
    }

    fn visible_roots(&self, scope: &Scope<'_>, appearances: &Appearances) -> BTreeSet<&str> {
        let in_scope: BTreeSet<_> = self
            .roots
            .iter()
            .filter(|root| {
                scope.group.is_none() || appearances.counts.contains_key(&root.summary.id)
            })
            .map(|root| root.summary.id.as_str())
            .collect();
        self.roots
            .iter()
            .filter(|root| in_scope.contains(root.summary.id.as_str()))
            .filter(|root| {
                root.members
                    .iter()
                    .filter(|id| in_scope.contains(id.as_str()))
                    .count()
                    < 2
            })
            .map(|root| root.summary.id.as_str())
            .collect()
    }

    fn map_nodes<'a>(
        &'a self,
        visible: &BTreeSet<&str>,
        (scope, appearances): (&Scope<'_>, &Appearances),
        mut facts: BTreeMap<&'a str, Vec<MapFact>>,
    ) -> Vec<MapNode> {
        let mut nodes: Vec<_> = self
            .roots
            .iter()
            .filter(|root| visible.contains(root.summary.id.as_str()))
            .map(|root| {
                let id = root.summary.id.as_str();
                MapNode {
                    root: root.summary.clone(),
                    facts: facts.remove(id).unwrap_or_default(),
                    mentions: appearances.counts.get(id).copied().unwrap_or_default(),
                    groups: appearances.groups.get(id).map_or(0, BTreeSet::len),
                    branches: appearances.branches_of(id, scope),
                }
            })
            .collect();
        nodes.sort_by_key(|node| {
            let at = appearances.first.get(&node.root.id);
            (at.is_none(), at.copied(), node.root.id.clone())
        });
        nodes
    }
}

fn relationships(root: &Root, scope: &Scope<'_>, visible: &BTreeSet<&str>) -> Vec<MapEdge> {
    let members: Vec<_> = root
        .members
        .iter()
        .filter(|id| visible.contains(id.as_str()))
        .collect();
    let kind = root.relationship_kind(scope);
    let mut edges = Vec::new();
    for (index, from) in members.iter().enumerate() {
        for to in &members[index + 1..] {
            let mut edge = MapEdge::between(from, to, kind);
            edge.label = root.own_label();
            edge.type_id = Some(root.summary.type_id.clone());
            edge.relationship_id = Some(root.summary.id.clone());
            edges.push(edge);
        }
    }
    edges
}

fn add_knowledge<'a>(
    root: &'a Root,
    scope: &Scope<'_>,
    visible: &BTreeSet<&str>,
    edges: &mut BTreeSet<MapEdge>,
    facts: &mut BTreeMap<&'a str, Vec<MapFact>>,
) {
    let suspected = root.suspected_by(scope);
    for (who, known) in root
        .known_by(scope)
        .into_iter()
        .filter(|(who, _)| visible.contains(who))
    {
        let suspicion = suspected.get(who).copied();
        let state = suspicion.unwrap_or(known);
        facts.entry(who).or_default().push(MapFact {
            root_id: root.summary.id.clone(),
            name: root.summary.name.clone(),
            type_id: root.summary.type_id.clone(),
            state: state.into(),
            suspects: suspicion.is_some(),
        });
        let kind = match state {
            Knowledge::Unknown => None,
            Knowledge::Draft if suspicion.is_none() => Some(MapEdgeKind::Draft),
            Knowledge::Known | Knowledge::Draft => Some(MapEdgeKind::Link),
        };
        if let Some(kind) = kind
            && visible.contains(root.summary.id.as_str())
        {
            edges.insert(MapEdge::between(who, &root.summary.id, kind));
        }
    }
}

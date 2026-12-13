use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use vivarium_core::{Knowledge, RootHeader, markdown_links, split};

use super::{Appearances, MapEdge, MapEdgeKind, MapFact, MapNode, Scope, Status, knowledge_at};
use crate::{
    RootSummary,
    roots::{RootSource, link_path, live_id, reference_path, root_sources},
    store::{Directory, hash, index::Cache},
};

const MEMBERS: &str = "x-vivarium-between";
const LABEL: &str = "x-vivarium-label";
const KNOWN_BY: &str = "x-vivarium-known-by";
const UNKNOWN_BY: &str = "x-vivarium-unknown-by";

#[derive(Deserialize, Serialize)]
pub(super) struct Declared {
    pub(super) roots: Vec<Root>,
}

#[derive(Deserialize, Serialize)]
pub(super) struct Root {
    pub(super) summary: RootSummary,
    links: Vec<String>,
    members: Vec<String>,
    label: String,
    knowledge: Vec<Declaration>,
    sources: Vec<String>,
    draft: bool,
}

#[derive(Deserialize, Serialize)]
struct Declaration {
    who: String,
    since: Option<String>,
    /// The scene the line says it is known since, inside the part it names.
    #[serde(default)]
    scene: Option<String>,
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
            since: line.since,
            scene: line.scene,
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
    let fingerprint = serde_json::to_vec(&(4, stamped))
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
        for targets in [&mut root.links, &mut root.members] {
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

impl Root {
    fn read(source: &RootSource) -> Option<Self> {
        let parts = split(&source.source);
        let header = RootHeader::read(parts.front)?;
        // An obsolete root stays on disk and leaves the map.
        if header.status() == "deprecated" {
            return None;
        }
        let links = paths(
            &source.id,
            header
                .field_values_except(&[MEMBERS, KNOWN_BY, UNKNOWN_BY])
                .into_iter()
                .chain(markdown_links(parts.body).filter_map(link_path)),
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
            members: paths(&source.id, header.values(MEMBERS)),
            label: label.unwrap_or(&source.name).to_owned(),
            knowledge: declarations(&source.id, &header),
            sources: paths(&source.id, sources),
            draft: header.status() == "draft",
        })
    }

    /// The two roots this root is between, when it is a relationship.
    pub(super) fn relation(&self) -> Option<crate::index::Relation> {
        crate::index::Relation::new(&self.summary.id, &self.members)
    }

    fn relationship_kind(&self, scope: &Scope<'_>) -> MapEdgeKind {
        let statuses = self
            .sources
            .iter()
            .filter_map(|source| scope.positions.get(source.as_str()))
            .map(|&at| scope.branches[at].saved_status);
        let mut has_unpublished = false;
        let mut has_published = false;
        for status in statuses {
            has_published |= status == Some(Status::Stable);
            has_unpublished |= status != Some(Status::Stable);
        }
        if self.draft || (has_unpublished && !has_published) {
            MapEdgeKind::Draft
        } else {
            MapEdgeKind::Relationship
        }
    }

    pub(super) fn declares_knowledge(&self) -> bool {
        !self.knowledge.is_empty()
    }

    pub(super) fn known_by(&self, scope: &Scope<'_>) -> BTreeMap<&str, Knowledge> {
        let mut states = BTreeMap::new();
        for entry in &self.knowledge {
            let state = match entry.since.as_deref() {
                None => Knowledge::Unknown,
                Some("always") => knowledge_at(0, scope.through, self.draft),
                Some(id) => {
                    let Some(&at) = scope.positions.get(id) else {
                        continue;
                    };
                    knowledge_at(
                        at,
                        scope.through,
                        scope.branches[at]
                            .saved_status
                            .is_some_and(|status| !status.is_published()),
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
}

fn declarations(id: &str, header: &RootHeader<'_>) -> Vec<Declaration> {
    let columns = ["who".to_owned(), "since".to_owned()];
    let known = header
        .records(KNOWN_BY, &columns)
        .into_iter()
        .filter_map(|row| {
            let [Some(who), Some(since)] = row.as_slice() else {
                return None;
            };
            let (path, scene) = match since.split_once('#') {
                Some((path, scene)) => (
                    path,
                    Some(scene.trim().to_owned()).filter(|s| !s.is_empty()),
                ),
                None => (*since, None),
            };
            let since = match path {
                "always" => "always".to_owned(),
                path => reference(id, path)?,
            };
            Some(Declaration {
                who: reference(id, who)?,
                since: Some(since),
                scene,
            })
        });
    let unknown = paths(id, header.values(UNKNOWN_BY))
        .into_iter()
        .map(|who| Declaration {
            who,
            since: None,
            scene: None,
        });
    known.chain(unknown).collect()
}

fn reference(from: &str, to: &str) -> Option<String> {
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
                        .filter(|to| visible.contains(to.as_str()))
                        .map(|to| MapEdge::between(id, to, MapEdgeKind::Link)),
                );
            }
            add_knowledge(root, scope, &visible, &mut edges, &mut facts);
        }
        let nodes = self.map_nodes(&visible, appearances, facts);
        (nodes, edges.into_iter().collect())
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
        appearances: &Appearances,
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
            edge.label = Some(root.label.clone());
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
    for (who, state) in root
        .known_by(scope)
        .into_iter()
        .filter(|(who, _)| visible.contains(who))
    {
        facts.entry(who).or_default().push(MapFact {
            root_id: root.summary.id.clone(),
            name: root.summary.name.clone(),
            type_id: root.summary.type_id.clone(),
            state: state.into(),
        });
        let kind = match state {
            Knowledge::Known => Some(MapEdgeKind::Link),
            Knowledge::Draft => Some(MapEdgeKind::Draft),
            Knowledge::Unknown => None,
        };
        if let Some(kind) = kind
            && visible.contains(root.summary.id.as_str())
        {
            edges.insert(MapEdge::between(who, &root.summary.id, kind));
        }
    }
}

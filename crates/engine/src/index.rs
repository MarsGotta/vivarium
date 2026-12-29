//! Appearance edges computed from branch prose. A missing cache is rebuilt from the work's files.

mod maps;
pub use maps::{
    EdgeEnd, EdgeOrigin, EdgeOriginKind, KnowledgeFact, MapEdge, MapEdgeDetail, MapEdgeKind,
    MapFact, MapGroup, MapKnowledge, MapNode, MapView, Placement, RootKnowledge, ScaleMarks,
    ThreadState, TimeScale, Timeline, TimelineEpisode, TimelineEvent, TimelinePart, TimelineThread,
};
pub(crate) use maps::{alias_lines, first_dated, known_lines, moment_of, placed, read_edge};
pub(crate) use maps::{
    declarations as map_declarations, read_knowledge, read_knowledge_sides, read_map,
    read_timeline, timeline_declarations,
};
mod health;
mod metrics;
mod together;

pub(crate) use health::HealthIndex;
pub use health::{ConnectionProblem, HealthFinding, live_findings};
pub(crate) use health::{KEPT_ALIASES, WORK_FILES, kept_aliases};
pub use metrics::{
    BoardColumn, BoardPart, BoardRow, ColumnGroup, CraftRow, FlatStretch, GroupSpan, IndexedCraft,
    LevelStretch, MetricType, MetricsBoard, MetricsDraft, NamedRoot, PartParagraph, PartWord,
    Presence, Question, QuestionKind, RepeatedWord, RootMetrics, RootPair, SharedMention,
    SharedName, WorkMetrics,
};
pub(crate) use together::{Pairs, PresentIn, Relation};
pub use together::{
    RelationScenes, TogetherMember, TogetherPart, TogetherReason, TogetherScene, TogetherWhy,
};

use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
    sync::Arc,
};

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::{BlockKind, Document, Kit, NodeType, Quote};

use crate::{
    engine::refused,
    error::EngineError,
    roots::{self, RootNames},
    store::{self, Directory, Store, index::Cache, review::Sidecar},
    tree::{self, Node},
};

/// A changed editor paragraph, with its place among the branch's blocks.
#[derive(Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MentionParagraph {
    /// The editor block.
    pub block_id: String,
    /// Its position in the branch.
    pub index: usize,
    /// The text shown, without Markdown markers. A heading, list, quote or table gives its words
    /// line by line, as the editor shows them.
    pub text: String,
    /// Whether the block is a heading, list, quote or table. The engine reads it from the open
    /// document; what the editor sends never says.
    #[serde(skip)]
    #[ts(skip)]
    pub rich: bool,
}

/// Changed prose layered over the open branch for the preview's live totals.
#[derive(Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MentionDraft {
    /// The branch still open in the editor.
    pub branch_id: String,
    /// Saved base over which the changes apply.
    pub revision: String,
    /// Paragraph ids in order, with gaps for read-only blocks.
    pub order: Vec<Option<String>>,
    /// Paragraphs whose text differs from the saved editor revision.
    pub changed: Vec<MentionParagraph>,
}

pub(crate) struct DraftBranch {
    pub(crate) branch: String,
    pub(crate) revision: String,
    paragraphs: Vec<MentionParagraph>,
    fixed: Vec<MentionParagraph>,
}

impl DraftBranch {
    pub(crate) fn new(draft: MentionDraft, document: &Document) -> Self {
        let mut paragraphs: BTreeMap<_, _> = paragraphs_of(document)
            .into_iter()
            .chain(told_rich(draft.changed, document))
            .map(|paragraph| (paragraph.block_id.clone(), paragraph))
            .collect();
        let mut fixed = document
            .blocks()
            .iter()
            .filter(|block| matches!(block.kind, BlockKind::Fixed { .. }));
        let mut former_only = Vec::new();
        let ordered = draft
            .order
            .into_iter()
            .enumerate()
            .filter_map(|(index, id)| {
                let Some(id) = id else {
                    if let Some(block) = fixed.next()
                        && let Some(text) = document.fixed_prose_of(block)
                    {
                        former_only.push(MentionParagraph {
                            index,
                            block_id: block.id.clone(),
                            text: text.to_owned(),
                            rich: false,
                        });
                    }
                    return None;
                };
                let mut paragraph = paragraphs.remove(&id)?;
                paragraph.index = index;
                Some(paragraph)
            })
            .collect();
        Self {
            branch: draft.branch_id,
            revision: draft.revision,
            paragraphs: ordered,
            fixed: former_only,
        }
    }
}

/// A candidate appearance in the editor, measured in UTF-16 code units.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MentionMark {
    /// The root it opens.
    pub root_id: String,
    /// The editor block.
    pub block_id: String,
    /// Start of the name.
    pub start: u32,
    /// End of the name.
    pub end: u32,
}

/// One occurrence in the root's list.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MentionRow {
    /// The branch to open.
    pub branch_id: String,
    /// The branch revision these positions refer to.
    pub revision: String,
    /// Its compact location in the tree.
    pub location: String,
    /// The original sentence.
    pub sentence: String,
    /// The former title this occurrence still uses, when applicable.
    pub former_name: Option<String>,
    /// Text before, within and after a highlighted former name in the sentence.
    pub excerpt: Option<[String; 3]>,

    /// The position of its paragraph in the branch.
    pub paragraph: usize,
    /// Start of the occurrence in its paragraph.
    pub start: u32,
    /// End of the occurrence in its paragraph.
    pub end: u32,
}

/// A root's mentions in reverse branch order, and the number of distinct grouping branches.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RootMentions {
    /// Individual occurrences.
    pub rows: Vec<MentionRow>,
    /// Number of grouping branches.
    pub groups: usize,
    /// Some occurrences live outside the grouping level.
    pub ungrouped: bool,
    /// Singular name for the grouping level.
    pub noun: String,
    /// Plural name for the grouping level.
    pub plural: String,
}

/// One appearance edge between a branch paragraph and a root in the derived index.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Edge {
    pub(crate) root: String,
    pub(crate) paragraph: usize,
    pub(crate) start: u32,
    pub(crate) end: u32,
    pub(crate) sentence: String,
    /// The name as the text writes it.
    pub(crate) words: String,
    #[serde(default)]
    former_name: Option<String>,
    #[serde(default)]
    excerpt: Option<[String; 3]>,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Dismissal {
    branch: String,
    root: String,
    paragraph: String,
    index: usize,
    quote: String,
    prefix: String,
    suffix: String,
    start: u32,
    end: u32,
    // Older entries used the whole branch as evidence for identical paragraphs.
    repeated: Option<(usize, String)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    duplicate: Option<(usize, usize)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    quote_count: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    branch_quote_count: Option<usize>,
    // Made on the words of a heading, list, quote or table: earlier entries were all made on paragraphs.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    rich: bool,
}

/// Keeps prior dismissal decisions attached to a moved branch.
pub(crate) fn move_dismissals(
    work: &Directory,
    moves: &[(String, String)],
) -> Result<Option<store::Change>, EngineError> {
    let path = Path::new(".vivarium").join(store::review::MENTION_DISMISSALS);
    let before = match work.read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    let mut entries: Vec<serde_json::Value> =
        serde_json::from_slice(&before).map_err(std::io::Error::other)?;
    let mut changed = false;
    for entry in &mut entries {
        let moved = entry
            .get("branch")
            .and_then(serde_json::Value::as_str)
            .and_then(|branch| moves.iter().find(|(from, _)| from == branch));
        if let Some((_, to)) = moved {
            entry["branch"] = to.as_str().into();
            changed = true;
        }
    }
    if !changed {
        return Ok(None);
    }
    let mut after = serde_json::to_vec(&entries).map_err(std::io::Error::other)?;
    after.push(b'\n');
    Ok(Some(store::Change {
        path,
        before: Some(before),
        after: Some(after),
        permissions: None,
    }))
}

pub(crate) struct Mentions {
    names: Arc<RootNames>,
    dismissals: Vec<Dismissal>,
    moved_roots: BTreeMap<String, String>,
    dismissal_file: Sidecar,
    fingerprint: String,
    directory: Directory,
}

impl Mentions {
    pub(crate) fn read(work: &Path, names: Arc<RootNames>) -> Result<Self, EngineError> {
        Self::read_at(Directory::open(work)?, names)
    }

    pub(crate) fn read_at(
        directory: Directory,
        names: Arc<RootNames>,
    ) -> Result<Self, EngineError> {
        let dismissal_file = store::review::mention_dismissals(&directory)?;
        let dismissals: Vec<Dismissal> = dismissal_file.decode()?.unwrap_or_default();
        let dismissed_roots: BTreeSet<_> = dismissals.iter().map(|entry| &entry.root).collect();
        let moved_roots: BTreeMap<_, _> = dismissed_roots
            .into_iter()
            .filter_map(|id| {
                let live = roots::live_id(&directory, id)?;
                (live != *id).then(|| (id.clone(), live))
            })
            .collect();
        // The same names listed in another order are the same rules: the map reads them from the declared
        // roots and the metrics from the catalogue, and the one cache row of a part must serve both.
        let sorted = |entries: &[(String, String)]| {
            let mut entries = entries.to_vec();
            entries.sort();
            entries
        };
        // The number changes whenever the way the index reads a block does, so that rows made the
        // earlier way are read again: 7 is the one that keeps the name as the text writes it.
        let rules = serde_json::to_vec(&(
            7,
            sorted(names.entries()),
            sorted(names.former().entries()),
            &dismissals,
            &moved_roots,
        ))
        .map_err(std::io::Error::other)?;
        Ok(Self {
            names,
            dismissals,
            moved_roots,
            dismissal_file,
            fingerprint: store::hash(&rules),
            directory,
        })
    }

    pub(crate) fn marks(
        &self,
        branch: &str,
        paragraphs: &[MentionParagraph],
        saved: &Document,
    ) -> Vec<MentionMark> {
        let saved = if self.dismissals.iter().any(|entry| entry.branch == branch) {
            paragraphs_of(saved)
        } else {
            Vec::new()
        };
        let anchors = Anchors::new(&saved, self, branch);
        paragraphs
            .iter()
            .flat_map(|paragraph| {
                self.edges(paragraph, &anchors)
                    .into_iter()
                    .filter(|edge| edge.former_name.is_none())
                    .map(|edge| mark(paragraph, &edge))
            })
            .collect()
    }

    pub(crate) fn mentioned_in(&self, branch: &str, document: &Document) -> BTreeSet<String> {
        self.compute_edges(branch, &paragraphs_of(document), &[])
            .into_iter()
            .map(|edge| edge.root)
            .collect()
    }

    pub(crate) fn dismiss(
        &mut self,
        store: &mut Store,
        branch: &str,
        document: &Document,
        mark: &MentionMark,
    ) -> Result<(), EngineError> {
        let paragraphs = paragraphs_of(document);
        let anchors = Anchors::new(&paragraphs, self, branch);
        let paragraph = paragraphs
            .iter()
            .find(|paragraph| paragraph.block_id == mark.block_id)
            .ok_or_else(stale)?;
        let valid = self.edges(paragraph, &anchors).into_iter().any(|edge| {
            edge.former_name.is_none()
                && edge.root == mark.root_id
                && edge.start == mark.start
                && edge.end == mark.end
        });
        if !valid {
            return Err(stale());
        }
        let dismissal = anchors
            .anchor(paragraph, &mark.root_id, mark.start, mark.end)
            .ok_or_else(stale)?;
        self.dismissals.push(dismissal);
        if let Err(error) = self.dismissal_file.save(store, &self.dismissals) {
            self.dismissals.pop();
            return Err(refused(error));
        }
        Ok(())
    }

    pub(crate) fn rebuild(&self, space: &Path, kit: &Kit) {
        if self.names.entries().is_empty() && self.names.former().entries().is_empty() {
            return;
        }
        let Some(cache) = Cache::open(space, &self.directory) else {
            return;
        };
        for node in tree::scan_open(&self.directory, kit) {
            self.branch_edges(Some(&cache), &node.id, None);
        }
    }

    pub(crate) fn fingerprint(&self) -> &str {
        &self.fingerprint
    }

    pub(crate) fn report(
        &self,
        space: &Path,
        kit: &Kit,
        root: &str,
        draft: Option<&DraftBranch>,
    ) -> RootMentions {
        let nodes = tree::scan_open(&self.directory, kit);
        let grouping = grouping_type(&nodes);
        let owners = tree::group_owners(&nodes);
        let mut report = RootMentions {
            rows: Vec::new(),
            groups: 0,
            ungrouped: false,
            noun: grouping.map_or_else(String::new, |level| level.noun.clone()),
            plural: grouping.map_or_else(String::new, |level| level.plural.clone()),
        };
        let cache = (!self.names.entries().is_empty())
            .then(|| Cache::open(space, &self.directory))
            .flatten();
        let mut groups = BTreeSet::new();
        for index in (0..nodes.len()).rev() {
            let node = &nodes[index];
            let Some((revision, edges)) = self.branch_edges(cache.as_ref(), &node.id, draft) else {
                continue;
            };
            let mut matching = edges
                .into_iter()
                .rev()
                .filter(|edge| edge.root == root)
                .peekable();
            if matching.peek().is_none() {
                continue;
            }
            let trail = lineage(&nodes, index);
            let location = location(&trail);
            if let Some(group) = owners[index] {
                groups.insert(&nodes[group].id);
            } else {
                report.ungrouped = true;
            }
            report
                .rows
                .extend(matching.map(|edge| row(node, &revision, &location, edge)));
        }
        report.groups = groups.len();
        report
    }

    fn branch_edges(
        &self,
        cache: Option<&Cache>,
        branch: &str,
        draft: Option<&DraftBranch>,
    ) -> Option<(String, Vec<Edge>)> {
        if let Some(draft) = draft.filter(|draft| draft.branch == branch) {
            return Some((
                draft.revision.clone(),
                self.compute_edges(branch, &draft.paragraphs, &draft.fixed),
            ));
        }
        let (revision, source) = self.branch_source(branch)?;
        let document = std::cell::OnceCell::new();
        let edges = self.cached_edges(cache, branch, &revision, || {
            document.get_or_init(|| {
                Document::parse_as(source, tree::is_verse(self.directory.path(), branch))
            })
        });
        Some((revision, edges))
    }

    fn branch_source(&self, branch: &str) -> Option<(String, String)> {
        let source = String::from_utf8(self.directory.read(Path::new(branch)).ok()?).ok()?;
        Some((store::hash(source.as_bytes()), source))
    }

    fn cached_edges<'a>(
        &self,
        cache: Option<&Cache>,
        branch: &str,
        revision: &str,
        document: impl FnOnce() -> &'a Document,
    ) -> Vec<Edge> {
        let fingerprint = format!("{}:{revision}", self.fingerprint);
        if let Some(edges) = cache.and_then(|cache| cache.read(branch, &fingerprint)) {
            return edges;
        }
        let edges = self.document_edges(branch, document());
        if let Some(cache) = cache {
            cache.replace(branch, &fingerprint, &edges);
        }
        edges
    }

    fn document_edges(&self, branch: &str, document: &Document) -> Vec<Edge> {
        self.compute_edges(
            branch,
            &paragraphs_of(document),
            &fixed_paragraphs(document),
        )
    }

    fn compute_edges(
        &self,
        branch: &str,
        paragraphs: &[MentionParagraph],
        fixed: &[MentionParagraph],
    ) -> Vec<Edge> {
        let anchors = Anchors::new(paragraphs, self, branch);
        let mut edges: Vec<_> = paragraphs
            .iter()
            .flat_map(|paragraph| self.edges(paragraph, &anchors))
            .chain(
                fixed
                    .iter()
                    .flat_map(|paragraph| self.former_edges(paragraph)),
            )
            .collect();
        edges.sort_by_key(|edge| (edge.paragraph, edge.start, edge.end));
        edges
    }

    fn edges(&self, paragraph: &MentionParagraph, anchors: &Anchors<'_>) -> Vec<Edge> {
        let mut edges: Vec<_> = self
            .names
            .appearances(&paragraph.text)
            .into_iter()
            .filter_map(|hit| {
                let edge = edge_for(paragraph, hit.root, &hit);
                (!anchors.is_dismissed(paragraph, hit.root, edge.start, edge.end)).then_some(edge)
            })
            .chain(self.former_edges(paragraph))
            .collect();
        edges.sort_by_key(|edge| {
            (
                edge.start,
                edge.end,
                edge.root.clone(),
                edge.former_name.is_none(),
            )
        });
        edges.dedup_by(|a, b| a.start == b.start && a.end == b.end && a.root == b.root);
        edges
    }
    fn former_edges<'a>(
        &'a self,
        paragraph: &'a MentionParagraph,
    ) -> impl Iterator<Item = Edge> + 'a {
        self.names
            .former()
            .appearances(&paragraph.text)
            .map(|(hit, root, former)| {
                let sentence_at = hit.sentence.as_ptr().addr() - paragraph.text.as_ptr().addr();
                let start = hit.range.start - sentence_at;
                let end = hit.range.end - sentence_at;
                let mut edge = edge_for(paragraph, root, &hit);
                edge.former_name = Some(former.to_owned());
                edge.excerpt = hit
                    .sentence
                    .get(..start)
                    .zip(hit.sentence.get(start..end))
                    .zip(hit.sentence.get(end..))
                    .map(|((before, quote), after)| {
                        [before.to_owned(), quote.to_owned(), after.to_owned()]
                    });
                edge
            })
    }
}

fn edge_for(paragraph: &MentionParagraph, root: &str, hit: &vivarium_core::Appearance<'_>) -> Edge {
    Edge {
        root: root.to_owned(),
        paragraph: paragraph.index,
        start: units(&paragraph.text[..hit.range.start]),
        end: units(&paragraph.text[..hit.range.end]),
        sentence: hit.sentence.to_owned(),
        words: paragraph.text[hit.range.clone()].to_owned(),
        former_name: None,
        excerpt: None,
    }
}

fn stale() -> EngineError {
    EngineError::Invalid("the mention has changed".to_owned())
}

fn row(node: &Node, revision: &str, location: &str, edge: Edge) -> MentionRow {
    MentionRow {
        branch_id: node.id.clone(),
        revision: revision.to_owned(),
        location: location.to_owned(),
        sentence: edge.sentence,
        former_name: edge.former_name,
        excerpt: edge.excerpt,
        paragraph: edge.paragraph,
        start: edge.start,
        end: edge.end,
    }
}

fn mark(paragraph: &MentionParagraph, edge: &Edge) -> MentionMark {
    MentionMark {
        root_id: edge.root.clone(),
        block_id: paragraph.block_id.clone(),
        start: edge.start,
        end: edge.end,
    }
}

pub(crate) fn units(text: &str) -> u32 {
    u32::try_from(text.encode_utf16().count()).unwrap_or(u32::MAX)
}

/// The blocks whose words are marked: the paragraphs, and the headings, lists, quotes and tables, each
/// as one text. Code and the blocks the editor cannot model hold no names.
pub(crate) fn paragraphs_of(document: &Document) -> Vec<MentionParagraph> {
    document
        .blocks()
        .iter()
        .enumerate()
        .filter_map(|(index, block)| {
            let (text, rich) = match block.kind {
                BlockKind::Paragraph => (
                    document
                        .runs_of(block)
                        .into_iter()
                        .map(|run| run.text)
                        .collect(),
                    false,
                ),
                BlockKind::Rich => (document.rich_text_of(block)?, true),
                BlockKind::Fixed { .. } => return None,
            };
            Some(MentionParagraph {
                index,
                block_id: block.id.clone(),
                text,
                rich,
            })
        })
        .collect()
}

/// The blocks the editor sends as they are in its document, told which of them are headings, lists,
/// quotes and tables by the document the engine holds.
pub(crate) fn told_rich(
    mut sent: Vec<MentionParagraph>,
    document: &Document,
) -> Vec<MentionParagraph> {
    for paragraph in &mut sent {
        paragraph.rich = document
            .blocks()
            .iter()
            .any(|block| block.id == paragraph.block_id && block.kind == BlockKind::Rich);
    }
    sent
}

fn grouping_type(nodes: &[Node]) -> Option<&NodeType> {
    tree::grouping_type(nodes)
}

fn location(trail: &[&Node]) -> String {
    trail
        .iter()
        .map(|node| node.compact_label())
        .collect::<Vec<_>>()
        .join(" · ")
}

pub(crate) fn fixed_paragraphs(document: &Document) -> Vec<MentionParagraph> {
    document
        .blocks()
        .iter()
        .enumerate()
        .filter(|(_, block)| matches!(block.kind, BlockKind::Fixed { .. }))
        .filter_map(|(index, block)| {
            Some(MentionParagraph {
                index,
                block_id: block.id.clone(),
                text: document.fixed_prose_of(block)?.to_owned(),
                rich: false,
            })
        })
        .collect()
}

fn lineage(nodes: &[Node], index: usize) -> Vec<&Node> {
    let mut trail = Vec::new();
    let mut current = Some(index);
    while let Some(at) = current {
        trail.push(&nodes[at]);
        current = nodes[at].parent;
    }
    trail.reverse();
    trail
}

struct Anchors<'a> {
    branch: &'a str,
    saved: &'a [MentionParagraph],
    dismissals: Vec<&'a Dismissal>,
    moved_roots: &'a BTreeMap<String, String>,
}

impl<'a> Anchors<'a> {
    fn new(saved: &'a [MentionParagraph], mentions: &'a Mentions, branch: &'a str) -> Self {
        Self {
            branch,
            saved,
            dismissals: mentions
                .dismissals
                .iter()
                .filter(|entry| entry.branch == branch)
                .collect(),
            moved_roots: &mentions.moved_roots,
        }
    }

    fn anchor(
        &self,
        paragraph: &MentionParagraph,
        root: &str,
        start: u32,
        end: u32,
    ) -> Option<Dismissal> {
        let equal: Vec<_> = self
            .pool(paragraph.rich)
            .filter(|other| other.text == paragraph.text)
            .collect();
        let duplicate = (equal.len() > 1).then(|| {
            (
                equal.partition_point(|other| other.index < paragraph.index),
                equal.len(),
            )
        });
        let Quote {
            quote,
            prefix,
            suffix,
        } = Quote::from_paragraph(&paragraph.text, start, end)?;
        Some(Dismissal {
            branch: self.branch.to_owned(),
            root: root.to_owned(),
            paragraph: store::hash(paragraph.text.as_bytes()),
            index: paragraph.index,
            quote_count: Some(paragraph.text.matches(&quote).count()),
            branch_quote_count: Some(self.count_quotes(paragraph.rich, &quote)),
            quote,
            prefix,
            suffix,
            start,
            end,
            repeated: None,
            duplicate,
            rich: paragraph.rich,
        })
    }

    /// The saved blocks a block is told apart from: paragraphs among paragraphs, and headings, lists,
    /// quotes and tables among themselves, so that a dismissal made before they were marked reads the
    /// same as it did.
    fn pool(&self, rich: bool) -> impl Iterator<Item = &MentionParagraph> {
        self.saved.iter().filter(move |other| other.rich == rich)
    }

    fn count_quotes(&self, rich: bool, quote: &str) -> usize {
        self.pool(rich)
            .map(|paragraph| paragraph.text.matches(quote).count())
            .sum()
    }

    fn saved_fingerprint(&self) -> String {
        let text = self
            .pool(false)
            .map(|paragraph| paragraph.text.as_str())
            .collect::<Vec<_>>()
            .join("\n\n");
        store::hash(text.as_bytes())
    }

    fn is_dismissed(&self, paragraph: &MentionParagraph, root: &str, start: u32, end: u32) -> bool {
        self.dismissals.iter().any(|entry| {
            self.moved_roots.get(&entry.root).unwrap_or(&entry.root) == root
                && entry.rich == paragraph.rich
                && self.placed_range(paragraph, entry) == Some((start, end))
        })
    }

    fn placed_range(&self, paragraph: &MentionParagraph, entry: &Dismissal) -> Option<(u32, u32)> {
        if entry.paragraph != store::hash(paragraph.text.as_bytes()) {
            return self.relocated_range(paragraph, entry);
        }
        let certain = if let Some((index, fingerprint)) = &entry.repeated {
            *index == paragraph.index && *fingerprint == self.saved_fingerprint()
        } else {
            let (ordinal, count) = entry.duplicate.unwrap_or((0, 1));
            let mut equal = self
                .pool(paragraph.rich)
                .filter(|other| other.text == paragraph.text);
            let selected = equal.nth(ordinal);
            let same_place = selected.is_some_and(|other| other.block_id == paragraph.block_id)
                && equal.count() + ordinal + 1 == count;
            // Another copy was edited, so this one has fewer twins than when it was dismissed: it is still the
            // dismissed one when it sits where the dismissal was made.
            same_place || self.remaining_copy(paragraph, entry, count)
        };
        certain.then_some((entry.start, entry.end))
    }

    /// Whether the copies of a repeated paragraph that were there at the dismissal have shrunk, and this one is at its index.
    fn remaining_copy(
        &self,
        paragraph: &MentionParagraph,
        entry: &Dismissal,
        count: usize,
    ) -> bool {
        entry.duplicate.is_some()
            && entry.index == paragraph.index
            && self
                .pool(paragraph.rich)
                .filter(|other| other.text == paragraph.text)
                .count()
                < count
    }

    // After an edit within the same paragraph, keep a dismissal only if its context still
    // identifies it uniquely and the original paragraph does not survive in a different block.
    fn relocated_range(
        &self,
        paragraph: &MentionParagraph,
        entry: &Dismissal,
    ) -> Option<(u32, u32)> {
        if entry.repeated.is_some() || entry.duplicate.is_some() || entry.index != paragraph.index {
            return None;
        }
        let original_elsewhere = self.pool(paragraph.rich).any(|other| {
            other.block_id != paragraph.block_id
                && store::hash(other.text.as_bytes()) == entry.paragraph
        });
        if original_elsewhere {
            return None;
        }
        // If a paragraph disappeared outright, its former position can now hold another quote.
        if entry
            .branch_quote_count
            .is_some_and(|count| self.count_quotes(paragraph.rich, &entry.quote) != count)
        {
            return None;
        }
        entry.range_with_context(&paragraph.text)
    }
}

impl Dismissal {
    fn range_with_context(&self, text: &str) -> Option<(u32, u32)> {
        if self.quote.is_empty() {
            return None;
        }
        let anchor = Quote {
            quote: self.quote.clone(),
            prefix: self.prefix.clone(),
            suffix: self.suffix.clone(),
        };
        anchor
            .in_paragraph(text)
            .or_else(|| self.range_with_one_side(text))
    }

    // One surviving side and an unchanged number of quotes can identify the range after an edit.
    fn range_with_one_side(&self, text: &str) -> Option<(u32, u32)> {
        let occurrences = text.match_indices(&self.quote);
        if self
            .quote_count
            .is_some_and(|count| occurrences.clone().count() != count)
        {
            return None;
        }
        let mut candidates = occurrences.filter_map(|(at, quote)| {
            let end = at + quote.len();
            let before = if self.prefix.is_empty() {
                at == 0
            } else {
                text[..at].ends_with(&self.prefix)
            };
            let after = if self.suffix.is_empty() {
                end == text.len()
            } else {
                text[end..].starts_with(&self.suffix)
            };
            (before || after).then_some((units(&text[..at]), units(&text[..end])))
        });
        let (start, end) = candidates.next()?;
        let located = self.quote_count.is_some() || self.start == start;
        (located && candidates.next().is_none()).then_some((start, end))
    }
}

#[cfg(test)]
mod tests {
    use std::{fs, path::PathBuf};

    use crate::payload::{RootCatalogue, RootSummary};

    use super::*;

    const BRANCH: &str = "branches/part.md";
    const ROOT: &str = "roots/note.md";
    const PARAGRAPH: &str = "Vi el papel al salir.";

    fn names() -> Arc<RootNames> {
        Arc::new(RootNames::new(RootCatalogue {
            types: Vec::new(),
            groups: Vec::new(),
            roots: vec![RootSummary {
                id: ROOT.to_owned(),
                revision: String::new(),
                type_id: "object".to_owned(),
                name: "La nota".to_owned(),
                aliases: vec!["el papel".to_owned()],
                malformed: false,
                deprecated: false,
                picture: None,
                former_names: vec![],
                uncounted_aliases: Vec::new(),
                group_id: None,
                order: None,
            }],
        }))
    }

    fn document(text: &str) -> Document {
        Document::parse(text.to_owned())
    }

    fn marks(work: &Path, doc: &Document) -> Result<Vec<MentionMark>, EngineError> {
        Ok(Mentions::read(work, names())?.marks(BRANCH, &paragraphs_of(doc), doc))
    }

    fn dismissal_path(work: &Path) -> PathBuf {
        work.join(".vivarium")
            .join(store::review::MENTION_DISMISSALS)
    }

    fn dismiss(
        work: &Path,
        store: &mut Store,
        doc: &Document,
        mark: &MentionMark,
    ) -> Result<(), EngineError> {
        Mentions::read(work, names())?.dismiss(store, BRANCH, doc, mark)
    }

    fn summary(id: &str, name: &str) -> RootSummary {
        RootSummary {
            id: id.to_owned(),
            revision: String::new(),
            type_id: "object".to_owned(),
            name: name.to_owned(),
            aliases: vec![],
            malformed: false,
            deprecated: false,
            picture: None,
            former_names: vec![],
            uncounted_aliases: Vec::new(),
            group_id: None,
            order: None,
        }
    }

    #[test]
    fn the_same_names_in_another_order_share_one_fingerprint()
    -> Result<(), Box<dyn std::error::Error>> {
        // The map lists the roots as declared and the metrics as catalogued; both must find the cached rows.
        let folder = tempfile::tempdir()?;
        let roots = vec![summary("roots/a.md", "Ana"), summary("roots/b.md", "Beto")];
        let reversed = roots.iter().rev().cloned().collect();
        let first = Mentions::read(folder.path(), Arc::new(RootNames::from_roots(roots)))?;
        let second = Mentions::read(folder.path(), Arc::new(RootNames::from_roots(reversed)))?;
        assert_eq!(first.fingerprint(), second.fingerprint());
        let other = vec![summary("roots/a.md", "Ana"), summary("roots/b.md", "Berta")];
        let third = Mentions::read(folder.path(), Arc::new(RootNames::from_roots(other)))?;
        assert_ne!(first.fingerprint(), third.fingerprint());
        Ok(())
    }

    const RICH: &str = "# El papel\n\nVi el papel al salir.\n\n- Iris guarda el papel\n- Theo no\n\n> Nora lee el papel\n\n| Quién | Qué |\n|---|---|\n| Iris | el papel |\n";

    /// marks-in-rich-blocks: the name of a root is marked in a heading, a list item, a quote and a table
    /// cell as it is in a paragraph, at the place the editor shows it.
    #[test]
    fn a_name_is_marked_in_headings_lists_quotes_and_tables()
    -> Result<(), Box<dyn std::error::Error>> {
        let folder = tempfile::tempdir()?;
        let doc = document(RICH);
        let found = marks(folder.path(), &doc)?;
        let at = |block: usize| -> Vec<(u32, u32)> {
            found
                .iter()
                .filter(|mark| mark.block_id == doc.blocks()[block].id)
                .map(|mark| (mark.start, mark.end))
                .collect()
        };
        assert_eq!(at(0), [(0, 8)], "the heading");
        assert_eq!(at(1), [(3, 11)], "the paragraph");
        assert_eq!(
            at(2),
            [(12, 20)],
            "the item, counted from the start of the list's text"
        );
        assert_eq!(at(3), [(9, 17)], "the quote");
        assert_eq!(at(4), [(15, 23)], "the cell");
        Ok(())
    }

    /// marks-in-rich-blocks: a root only a heading or a table cell names is still named by the part.
    #[test]
    fn a_root_named_only_in_a_heading_or_a_cell_counts_as_mentioned()
    -> Result<(), Box<dyn std::error::Error>> {
        let folder = tempfile::tempdir()?;
        let mentions = Mentions::read(folder.path(), names())?;
        for text in [
            "# El papel\n\nNada.\n",
            "Nada.\n\n| A | B |\n|---|---|\n| 1 | el papel |\n",
        ] {
            let named = mentions.mentioned_in(BRANCH, &document(text));
            assert!(named.contains(ROOT), "{text:?}: {named:?}");
        }
        Ok(())
    }

    /// marks-in-rich-blocks: a dismissal made before headings were marked still sets aside the paragraph it was
    /// made on when a heading with the same words is written, and the heading is marked on its own.
    #[test]
    fn an_earlier_dismissal_is_not_moved_to_a_heading_with_the_same_words()
    -> Result<(), Box<dyn std::error::Error>> {
        let folder = tempfile::tempdir()?;
        let work = folder.path();
        let before = document(&format!("{PARAGRAPH}\n\nEl viento cambió."));
        let [first] = marks(work, &before)?.try_into().map_err(|_| stale())?;
        dismiss(work, &mut Store::default(), &before, &first)?;
        let after = document(&format!(
            "# {PARAGRAPH}\n\n{PARAGRAPH}\n\nEl viento cambió."
        ));
        let shown = marks(work, &after)?;
        assert_eq!(shown.len(), 1, "{shown:?}");
        assert_eq!(
            shown[0].block_id,
            after.blocks()[0].id,
            "the heading, not the paragraph"
        );
        Ok(())
    }

    /// marks-in-rich-blocks: a mention in a list is set aside like one in a paragraph, and the paragraph's
    /// own dismissal does not turn into the list's.
    #[test]
    fn a_mention_in_a_list_can_be_dismissed_and_stays_dismissed()
    -> Result<(), Box<dyn std::error::Error>> {
        let folder = tempfile::tempdir()?;
        let work = folder.path();
        let doc = document(RICH);
        let list = doc.blocks()[2].id.clone();
        let mark = marks(work, &doc)?
            .into_iter()
            .find(|mark| mark.block_id == list)
            .ok_or("no mark in the list")?;
        dismiss(work, &mut Store::default(), &doc, &mark)?;
        let after = marks(work, &doc)?;
        assert!(after.iter().all(|mark| mark.block_id != list), "{after:?}");
        assert_eq!(after.len(), 4, "the others are still marked");
        Ok(())
    }

    #[test]
    fn dismissal_uses_the_revision_it_decoded() -> Result<(), Box<dyn std::error::Error>> {
        let folder = tempfile::tempdir()?;
        let work = folder.path();
        let doc = document(&format!(
            "{PARAGRAPH}\n\nOtro papel: el papel.\n\nEl papel se mojó."
        ));
        let mut store = Store::default();
        let [first, second, third] = marks(work, &doc)?.try_into().map_err(|_| stale())?;
        dismiss(work, &mut store, &doc, &first)?;

        let mut earlier = Mentions::read(work, names())?;
        dismiss(work, &mut store, &doc, &second)?;
        let outside = fs::read(dismissal_path(work))?;
        let refused = earlier.dismiss(&mut store, BRANCH, &doc, &third);
        assert!(matches!(refused, Err(EngineError::ExternalEditConflict)));
        assert_eq!(fs::read(dismissal_path(work))?, outside);
        assert_eq!(marks(work, &doc)?, [third]);
        Ok(())
    }

    #[test]
    fn dismissal_survives_adjacent_edits_and_unrelated_edits_near_repeats()
    -> Result<(), Box<dyn std::error::Error>> {
        let folder = tempfile::tempdir()?;
        let work = folder.path();
        let doc = document(&format!(
            "{PARAGRAPH}\n\nEl viento cambió.\n\n{PARAGRAPH}\n\nTomé el papel al salir."
        ));
        let mut store = Store::default();
        let [first, second, third] = marks(work, &doc)?.try_into().map_err(|_| stale())?;
        dismiss(work, &mut store, &doc, &second)?;
        dismiss(work, &mut store, &doc, &third)?;

        let edited = document(&format!(
            "{PARAGRAPH}\n\nEl viento soplaba.\n\n{PARAGRAPH}\n\nTomé el papel al entrar."
        ));
        assert_eq!(marks(work, &edited)?, [first]);
        let changed_repeat = document(&format!(
            "{PARAGRAPH}\n\nEl viento cambió.\n\nLa luz cambió."
        ));
        assert_eq!(marks(work, &changed_repeat)?.len(), 1);
        Ok(())
    }
    #[test]
    fn a_dismissal_in_one_of_two_identical_paragraphs_stays_when_the_other_is_edited()
    -> Result<(), Box<dyn std::error::Error>> {
        let folder = tempfile::tempdir()?;
        let work = folder.path();
        let doc = document(&format!("{PARAGRAPH}\n\nEl viento cambió.\n\n{PARAGRAPH}"));
        let mut store = Store::default();
        let [_, second] = marks(work, &doc)?.try_into().map_err(|_| stale())?;
        dismiss(work, &mut store, &doc, &second)?;

        // The first copy is edited and saved: the dismissed one is still the paragraph at the same place.
        let edited = document(&format!(
            "Vi el papel al entrar.\n\nEl viento cambió.\n\n{PARAGRAPH}"
        ));
        let shown = marks(work, &edited)?;
        assert_eq!(
            shown.len(),
            1,
            "only the edited copy shows its mark: {shown:?}"
        );
        assert_eq!(shown[0].block_id, paragraphs_of(&edited)[0].block_id);
        // The copy that was not dismissed is the one that keeps its mark when the dismissed one is edited.
        let other = document(&format!(
            "{PARAGRAPH}\n\nEl viento cambió.\n\nVi el papel al entrar."
        ));
        let kept = marks(work, &other)?;
        assert_eq!(
            kept.len(),
            2,
            "the first copy shows its mark again: {kept:?}"
        );
        Ok(())
    }

    #[test]
    fn removing_a_paragraph_leaves_its_neighbors_mentions_intact()
    -> Result<(), Box<dyn std::error::Error>> {
        let folder = tempfile::tempdir()?;
        let work = folder.path();
        let other = "Vi el papel al entrar.";
        let doc = document(&format!("{PARAGRAPH}\n\n{other}"));
        let [first, _] = marks(work, &doc)?.try_into().map_err(|_| stale())?;
        dismiss(work, &mut Store::default(), &doc, &first)?;

        assert_eq!(marks(work, &document(other))?.len(), 1);
        Ok(())
    }
}

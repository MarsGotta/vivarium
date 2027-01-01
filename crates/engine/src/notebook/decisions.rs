//! What the author decided about the plot, and where the version it replaced is still told.
//!
//! A decision is an entry of the work's notebook, or a root of the kit's decision type the author
//! recorded before the notebook: either way it is the author's own Markdown. The scanner is
//! deterministic: it looks for the phrases a decision retired in the work's branches, roots and
//! documents and says where, with the quote. Nothing here asks a model or writes a file.

use std::collections::BTreeSet;
use std::path::Path;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::{Kit, RootHeader, find_retired, split};

use crate::base::error::EngineError;
use crate::kit::DecisionsConfig;
use crate::kit::payload::RootType;
use crate::notebook::{self, DECISION, NOTE, NotebookEntry, read_entries};
use crate::roots::{self, RootSource, root_sources};
use crate::store::Directory;
use crate::store::layout::{NOTEBOOK, PlaceKind};
use crate::tree;
use crate::tree::payload::NodeStatus;

/// The work's documents that can tell a version of the story.
pub(crate) const DOCUMENTS: [&str; 4] = ["zeed.md", "tone.md", "outline.md", "where-we-are.md"];

/// A decision about the plot, as its root says it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PlotDecision {
    /// The file's id in the work.
    pub id: String,
    /// The kind of notebook entry it is: `decision`, or the kind of another entry that keeps phrases.
    pub kind: String,
    /// The entry's title.
    pub name: String,
    /// The day it was decided, as the author wrote it.
    pub decided_on: Option<String>,
    /// Who decided it.
    pub decided_by: Option<String>,
    /// The version that holds from now on.
    pub decision: Option<String>,
    /// The version it replaced.
    pub replaces: Option<String>,
    /// How the replaced version was told.
    pub retired_phrases: Vec<String>,
    /// The places the author said already tell it right, as `file#phrase`.
    pub kept: Vec<String>,
    /// Whether the decision itself was retired: it is no longer watched.
    pub retired: bool,
    /// The entry's text, which the interface asks of the notebook.
    #[serde(skip)]
    pub text: String,
    /// The branch it is linked to, when it is linked to one.
    #[serde(skip)]
    pub about: Option<String>,
}

/// One sentence that still tells a retired version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RetiredHit {
    /// The retired phrase it tells.
    pub phrase: String,
    /// The sentence, exactly as it is written.
    pub quote: String,
    /// The paragraph it is in, from zero.
    pub block: u32,
}

/// A place of the work that still tells the replaced version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RetiredPlace {
    /// The file's id in the work.
    pub id: String,
    /// What kind of document it is.
    pub kind: PlaceKind,
    /// The name the author knows it by; for a branch, where it sits.
    pub name: String,
    /// The same on one short line: «8 · Aida (I)» for a part, its name for anything else.
    pub short: String,
    /// Whether it is firm text, published or approved where the work comes out together: it changes only when the author accepts a change.
    pub published: bool,
    /// Every sentence of it that tells the old version.
    pub hits: Vec<RetiredHit>,
}

/// A decision and every place that still tells what it replaced.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DecisionReport {
    /// The decision.
    pub decision: PlotDecision,
    /// The places that still tell the old version, in the order of the work.
    pub places: Vec<RetiredPlace>,
}

/// What Revisar says about a part: a sentence that tells a version the author replaced.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RetiredFinding {
    /// The decision's root id.
    pub decision_id: String,
    /// The decision's title.
    pub decision_name: String,
    /// The version that holds from now on, when the decision says it.
    pub decision: Option<String>,
    /// The day it was decided.
    pub decided_on: Option<String>,
    /// The retired phrase the sentence tells.
    pub phrase: String,
    /// The sentence, exactly as it is written.
    pub quote: String,
    /// The paragraph it is in, from zero.
    pub block: u32,
}

impl From<NotebookEntry> for PlotDecision {
    fn from(entry: NotebookEntry) -> Self {
        Self {
            id: entry.id,
            kind: entry.kind,
            name: entry.title,
            decided_on: entry.date,
            decided_by: entry.decided_by,
            decision: entry.decision,
            replaces: entry.replaces,
            retired_phrases: entry.phrases,
            kept: entry.kept,
            retired: entry.retired,
            text: entry.text,
            about: entry.about,
        }
    }
}

/// The decisions the author recorded, in the notebook and as roots, by name, with what the other entries
/// of the notebook retired besides: any entry that keeps phrases is watched, whatever its kind.
pub(crate) fn plot_decisions(work: &Directory, config: &DecisionsConfig) -> Vec<PlotDecision> {
    among(read_entries(work, config))
}

fn among(entries: Vec<NotebookEntry>) -> Vec<PlotDecision> {
    let mut found: Vec<PlotDecision> = entries
        .into_iter()
        .filter(|entry| entry.kind == DECISION || !entry.phrases.is_empty())
        .map(PlotDecision::from)
        .collect();
    found.sort_by(|left, right| {
        left.name
            .to_lowercase()
            .cmp(&right.name.to_lowercase())
            .then_with(|| left.id.cmp(&right.id))
    });
    found
}

/// The roots and the notebook's entries of a work, read once for whoever asks both for its decisions and for where
/// what they retired is still told.
pub(crate) struct Recorded {
    roots: Vec<RootSource>,
    entries: Vec<NotebookEntry>,
}

impl Recorded {
    pub(crate) fn read(work: &Directory, config: &DecisionsConfig) -> Self {
        let roots = root_sources(work);
        let entries = notebook::entries_among(work, config, &roots);
        Self { roots, entries }
    }

    /// [`plot_decisions`] of what was read.
    pub(crate) fn decisions(&self) -> Vec<PlotDecision> {
        among(self.entries.clone())
    }
}

/// [`plot_decisions`] without the ones the author keeps from the team.
pub(crate) fn team_plot_decisions(work: &Directory, config: &DecisionsConfig) -> Vec<PlotDecision> {
    let kept = kept_entries(work, config);
    let mut found = plot_decisions(work, config);
    found.retain(|decision| !kept.contains(&decision.id));
    found
}

/// The ids of the notebook's entries the author keeps from the team.
pub(crate) fn kept_entries(work: &Directory, config: &DecisionsConfig) -> BTreeSet<String> {
    notebook::kept_from_team(work, &read_entries(work, config))
}

/// The decision in a root, when the root is one.
pub(crate) fn plot_decision(
    work: &Directory,
    config: &DecisionsConfig,
    id: &str,
) -> Option<PlotDecision> {
    plot_decisions(work, config)
        .into_iter()
        .find(|decision| decision.id == id)
}

/// Every place of the work that still tells what the decision replaced. A retired decision, or one
/// without phrases, has none.
pub(crate) fn places(
    work: &Directory,
    kit: &Kit,
    config: &DecisionsConfig,
    decision: &PlotDecision,
) -> Vec<RetiredPlace> {
    let told = telling(work, kit, config, watched_phrases(decision));
    told.into_iter()
        .filter_map(|place| {
            let hits = unsettled(decision, &place.id, place.hits.clone());
            (!hits.is_empty()).then_some(RetiredPlace { hits, ..place })
        })
        .collect()
}

/// How a place the author said is already right is written in its decision.
pub(crate) fn kept_key(place: &str, phrase: &str) -> String {
    format!("{place}#{phrase}")
}

/// The hits of a place the author has not said are right.
fn unsettled(decision: &PlotDecision, place: &str, mut hits: Vec<RetiredHit>) -> Vec<RetiredHit> {
    hits.retain(|hit| !decision.kept.contains(&kept_key(place, &hit.phrase)));
    hits
}

/// [`places`] of each decision, in the same order. The work is read once, however many decisions there
/// are: a text that tells a phrase of any of them is read once more, and looked at for each.
pub(crate) fn places_of_each(
    work: &Directory,
    kit: &Kit,
    config: &DecisionsConfig,
    decisions: &[PlotDecision],
) -> Vec<Vec<RetiredPlace>> {
    let every: BTreeSet<&String> = decisions.iter().flat_map(watched_phrases).collect();
    let every: Vec<String> = every.into_iter().cloned().collect();
    let told = telling(work, kit, config, &every);
    let told: Vec<_> = told
        .into_iter()
        .filter_map(|place| Some((source_of(work, &place.id)?, place)))
        .collect();
    let of_one = |decision: &PlotDecision| {
        told.iter()
            .filter_map(|(source, place)| {
                let hits = hits_of(source, watched_phrases(decision));
                let hits = unsettled(decision, &place.id, hits);
                (!hits.is_empty()).then(|| RetiredPlace {
                    hits,
                    ..place.clone()
                })
            })
            .collect()
    };
    decisions.iter().map(of_one).collect()
}

/// The phrases of a decision that no text should tell: none when it is retired.
fn watched_phrases(decision: &PlotDecision) -> &[String] {
    if decision.retired {
        &[]
    } else {
        &decision.retired_phrases
    }
}

/// The branches, the documents and the roots that tell one of `phrases`, the decisions left out.
fn telling(
    work: &Directory,
    kit: &Kit,
    config: &DecisionsConfig,
    phrases: &[String],
) -> Vec<RetiredPlace> {
    if phrases.is_empty() {
        return Vec::new();
    }
    let mut found = Vec::new();
    let nodes = tree::scan_open(work, kit);
    for at in 0..nodes.len() {
        push_branch(&mut found, work, &nodes, at, phrases);
    }
    for name in DOCUMENTS {
        let place = (name, PlaceKind::Document, name.to_owned());
        push(&mut found, work, place, false, phrases);
    }
    for root in root_sources(work) {
        let is_decision = RootHeader::read(split(&root.source).front)
            .is_some_and(|header| header.text("type") == Some(config.decision_type.as_str()));
        if is_decision {
            continue;
        }
        let place = (root.id.as_str(), PlaceKind::Root, root.name.clone());
        add(&mut found, place, false, hits_of(&root.source, phrases));
    }
    found
}

/// Every text of the work the team reads that still tells a version some decision replaced: the
/// branches and the notes beside them, the work's documents, the roots and the notebook's entries.
/// The decisions themselves are not looked at (they hold the phrases), and neither is the archive nor
/// the canon the work imported.
pub(crate) fn everywhere(work: &Directory, kit: &Kit, recorded: &Recorded) -> Vec<RetiredPlace> {
    let decisions = recorded.decisions();
    let mut phrases: Vec<String> = decisions
        .iter()
        .filter(|decision| !decision.retired)
        .flat_map(|decision| decision.retired_phrases.iter().cloned())
        .collect();
    phrases.sort();
    phrases.dedup();
    if phrases.is_empty() {
        return Vec::new();
    }
    let watched: Vec<&str> = decisions
        .iter()
        .map(|decision| decision.id.as_str())
        .collect();
    let mut found = Vec::new();
    let nodes = tree::scan_open(work, kit);
    for at in 0..nodes.len() {
        push_branch(&mut found, work, &nodes, at, &phrases);
    }
    for id in notes_beside(work, kit, &nodes) {
        let name = id.trim_start_matches("branches/").to_owned();
        push(
            &mut found,
            work,
            (&id, PlaceKind::Branch, name),
            false,
            &phrases,
        );
    }
    for name in DOCUMENTS {
        let place = (name, PlaceKind::Document, name.to_owned());
        push(&mut found, work, place, false, &phrases);
    }
    kept_texts(work, recorded, &watched, &phrases, &mut found);
    found
}

/// The roots and the notebook's entries that tell one of the phrases, leaving out the decisions and the loose notes.
fn kept_texts(
    work: &Directory,
    recorded: &Recorded,
    watched: &[&str],
    phrases: &[String],
    found: &mut Vec<RetiredPlace>,
) {
    for root in &recorded.roots {
        if !watched.contains(&root.id.as_str()) {
            let place = (root.id.as_str(), PlaceKind::Root, root.name.clone());
            add(found, place, false, hits_of(&root.source, phrases));
        }
    }
    for entry in &recorded.entries {
        // A note is a loose idea or an old conversation: what it tells is not the work's.
        if entry.kind != NOTE && !watched.contains(&entry.id.as_str()) {
            let place = (entry.id.as_str(), PlaceKind::Entry, entry.title.clone());
            push(found, work, place, false, phrases);
        }
    }
}

/// The Markdown files under `branches/` that are no branch of the tree and are not archived: the
/// notes an episode keeps beside its parts.
fn notes_beside(work: &Directory, kit: &Kit, nodes: &[tree::Node]) -> Vec<String> {
    let mut found = Vec::new();
    collect_notes(work, Path::new("branches"), &mut found);
    found.sort();
    found.retain(|id| {
        !nodes.iter().any(|node| node.id == *id) && !id.split('/').any(|part| part == "archive")
    });
    // Which are archived is told by reading every branch again: with no file beside them there is nothing to ask it of.
    if found.is_empty() {
        return found;
    }
    let archived = tree::scan_archived(work, kit);
    found.retain(|id| {
        !archived
            .iter()
            .any(|gone| id.starts_with(gone.id.trim_end_matches("branch.md")))
    });
    found
}

fn collect_notes(work: &Directory, folder: &Path, found: &mut Vec<String>) {
    for (name, directory) in work.entries(folder).unwrap_or_default() {
        let Some(name) = name.to_str().filter(|name| !name.starts_with('.')) else {
            continue;
        };
        let path = folder.join(name);
        if directory {
            collect_notes(work, &path, found);
        } else if name.ends_with(".md")
            && let Some(id) = path.to_str()
        {
            found.push(id.to_owned());
        }
    }
}

/// Adds a place to `found` when it tells one of the phrases; `place` is its id, kind and name.
fn push(
    found: &mut Vec<RetiredPlace>,
    work: &Directory,
    place: (&str, PlaceKind, String),
    published: bool,
    phrases: &[String],
) {
    let hits = hits_in(work, place.0, phrases).unwrap_or_default();
    add(found, place, published, hits);
}

/// [`push`] of a text whose hits are known.
fn add(
    found: &mut Vec<RetiredPlace>,
    place: (&str, PlaceKind, String),
    published: bool,
    hits: Vec<RetiredHit>,
) {
    let (id, kind, name) = place;
    if hits.is_empty() {
        return;
    }
    found.push(RetiredPlace {
        id: id.to_owned(),
        kind,
        short: name.clone(),
        name,
        published,
        hits,
    });
}

/// Adds the branch at `at` to `found` when it tells one of the phrases, named where it sits and in short.
fn push_branch(
    found: &mut Vec<RetiredPlace>,
    work: &Directory,
    nodes: &[tree::Node],
    at: usize,
    phrases: &[String],
) {
    let node = &nodes[at];
    let name = tree::trail(nodes, at).join(" › ");
    let published = node.firm || node.shown == Some(NodeStatus::Published);
    push(
        found,
        work,
        (&node.id, PlaceKind::Branch, name),
        published,
        phrases,
    );
    if let Some(place) = found.last_mut().filter(|place| place.id == node.id) {
        place.short = tree::short_label(nodes, at);
    }
}

fn source_of(work: &Directory, id: &str) -> Option<String> {
    String::from_utf8(work.read(Path::new(id)).ok()?).ok()
}

fn hits_in(work: &Directory, id: &str, phrases: &[String]) -> Option<Vec<RetiredHit>> {
    Some(hits_of(&source_of(work, id)?, phrases))
}

/// Every sentence of a file's text that tells one of the phrases.
fn hits_of(source: &str, phrases: &[String]) -> Vec<RetiredHit> {
    find_retired(split(source).body, phrases)
        .into_iter()
        .map(|hit| RetiredHit {
            phrase: hit.phrase,
            quote: hit.quote,
            block: u32::try_from(hit.block).unwrap_or(u32::MAX),
        })
        .collect()
}

/// The report of one decision.
pub(crate) fn report(
    work: &Directory,
    kit: &Kit,
    config: &DecisionsConfig,
    id: &str,
) -> Option<DecisionReport> {
    let decision = plot_decision(work, config, id)?;
    let places = places(work, kit, config, &decision);
    Some(DecisionReport { decision, places })
}

/// What Revisar finds in one part: every sentence that tells a version a decision replaced.
pub(crate) fn findings_in(
    work: &Directory,
    config: &DecisionsConfig,
    branch: &str,
) -> Vec<RetiredFinding> {
    let mut findings = Vec::new();
    for decision in plot_decisions(work, config) {
        if decision.retired || decision.retired_phrases.is_empty() {
            continue;
        }
        let hits = hits_in(work, branch, &decision.retired_phrases).unwrap_or_default();
        for hit in unsettled(&decision, branch, hits) {
            findings.push(RetiredFinding {
                decision_id: decision.id.clone(),
                decision_name: decision.name.clone(),
                decision: decision.decision.clone(),
                decided_on: decision.decided_on.clone(),
                phrase: hit.phrase,
                quote: hit.quote,
                block: hit.block,
            });
        }
    }
    findings.sort_by_key(|finding| finding.block);
    findings
}

/// A decision the AI proposes to record, made into the file of its root.
pub(crate) struct Proposed {
    /// Where the root would go.
    pub(crate) path: String,
    /// Its name.
    pub(crate) title: String,
    /// What the card says in a line.
    pub(crate) summary: String,
    /// The whole file.
    pub(crate) text: String,
}

/// The root a proposed decision would be, or why it cannot be one: it needs a name, what holds now and
/// at least one phrase, and it must not repeat a decision the work already has.
pub(crate) fn proposed(
    work: &Directory,
    config: &DecisionsConfig,
    kind: &RootType,
    proposal: &DecisionProposal,
    (day, by): (&str, &str),
) -> Result<Proposed, EngineError> {
    let said = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
    let title = said(&proposal.title);
    let decision = said(&proposal.decision);
    let replaces = said(&proposal.replaces);
    let phrases: Vec<String> = proposal
        .retired_phrases
        .iter()
        .map(|phrase| said(phrase))
        .filter(|phrase| !phrase.is_empty())
        .collect();
    if title.is_empty() || decision.is_empty() || phrases.is_empty() {
        return Err(EngineError::Invalid(
            "a decision needs a title, what holds now and the phrases that told the replaced version"
                .to_owned(),
        ));
    }
    let known = team_plot_decisions(work, config);
    if known.iter().any(|known| {
        !known.retired
            && phrases.iter().all(|phrase| {
                known
                    .retired_phrases
                    .iter()
                    .any(|told| told.eq_ignore_ascii_case(phrase))
            })
    }) {
        return Err(EngineError::Invalid(
            "the work already records a decision with those phrases".to_owned(),
        ));
    }
    let today = day.get(..10).unwrap_or(day);
    let summary = if replaces.is_empty() {
        decision.clone()
    } else {
        format!("{decision} · antes: {replaces}")
    };
    let path = free_path(work, config, &title);
    let said = (title, decision, replaces, phrases);
    let text = decision_text(config, kind, proposal, (today, by), &said);
    Ok(Proposed {
        path,
        summary,
        title: said.0,
        text,
    })
}

/// The file of a proposed decision: its fields in the kit's keys, its phrases and, as its text, why.
fn decision_text(
    config: &DecisionsConfig,
    kind: &RootType,
    proposal: &DecisionProposal,
    (today, by): (&str, &str),
    said: &(String, String, String, Vec<String>),
) -> String {
    let (title, decision, replaces, phrases) = said;
    let words = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut lines = vec![
        format!("generated: {{ by: {by}, at: {today} }}"),
        format!("{}: {}", config.decided_on, vivarium_core::quote(today)),
        format!("{}: {}", config.decision, vivarium_core::quote(decision)),
    ];
    if !replaces.is_empty() {
        lines.push(format!(
            "{}: {}",
            config.replaces,
            vivarium_core::quote(replaces)
        ));
    }
    lines.push(format!("{}:", config.retired_phrases));
    lines.extend(
        phrases
            .iter()
            .map(|phrase| format!("  - {}", vivarium_core::quote(phrase))),
    );
    lines.push(format!("{}: decidida", config.state));
    let body = proposal.why.as_deref().map(words).unwrap_or_default();
    vivarium_core::root_file(&vivarium_core::RootSpec {
        kind: &kind.id,
        title,
        draft: true,
        lines,
        sources: Vec::new(),
        body: &body,
    })
}

/// Where a new decision goes: the notebook's folder for decisions and a name no file of the work has.
fn free_path(work: &Directory, config: &DecisionsConfig, title: &str) -> String {
    let stem = roots::root_slug(title);
    let folder = config.decision_kind().folder;
    let directory = format!("{}/{folder}", NOTEBOOK);
    let mut path = format!("{directory}/{stem}.md");
    let mut suffix = 2;
    while work.has_name(Path::new(&path)).unwrap_or(false) {
        path = format!("{directory}/{stem}-{suffix}.md");
        suffix += 1;
    }
    path
}

/// A decision about the plot that the part settles, for the author to record or not.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct DecisionProposal {
    /// In Spanish, a short name for the decision.
    pub(crate) title: String,
    /// In Spanish, one sentence: the version that holds from now on.
    pub(crate) decision: String,
    /// In Spanish, one sentence: the version it replaced.
    pub(crate) replaces: String,
    /// How the replaced version was told, in the author's words, as short phrases the text may still
    /// contain. At least one.
    pub(crate) retired_phrases: Vec<String>,
    /// In Spanish, why the author decided it, when they said so.
    pub(crate) why: Option<String>,
}

/// What the author says about a decision with one button.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, TS, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum DecisionMark {
    /// «Ya está en el texto»: the places that still seem to tell the old version are right.
    Settled,
    /// «Ya no vale».
    Retired,
    /// «Volver a usarla».
    Restored,
}

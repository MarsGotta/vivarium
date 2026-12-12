//! What the scenes say about the story's time and about who knows what: the deterministic warnings
//! Comprobar shows (with the quote, the place and what to do), the scenes the chronology draws, and
//! what the scene popover suggests. Everything is read from the author's files; nothing is written
//! and nothing asks a model.
//!
//! The time of a scene is what the author wrote in its marker, read with the kit's words for story
//! time (see `vivarium_core::scene_time`). The ledger is the roots' known-by lines (which accept a
//! scene after the part), the roots' alias-used-by lines (a nickname only some characters use) and the
//! dash dialogue of the scenes themselves (see `vivarium_core::scene_ledger`).

use std::collections::BTreeMap;
use std::path::Path;

use serde::Serialize;
use ts_rs::TS;
use vivarium_core::{
    AliasRule, DialogueRules, EpisodeSpan, FactRule, Kit, Ledger, LedgerIssue, MentionNames,
    Moment, RootHeader, Since, Spot, StoryClock, StoryVocabulary, TimeIssue, TimeRules, TimedScene,
    check_time, field, markdown_prose, moments, opening_sentence, split,
};

use crate::index::{alias_lines, known_lines};
use crate::kit::{ScenesConfig, scenes as kit_scenes, story};
use crate::payload::RootType;
use crate::roots::root_sources;
use crate::scenes::{PartRecord, SceneRecord, read_parts};
use crate::store::Directory;
use crate::tree::{self, Node};

/// The most warnings one read lists.
const MAX_WARNINGS: usize = 200;
/// The most names the popover suggests of each kind.
const MAX_PLACES: usize = 5;
const MAX_PRESENT: usize = 10;

/// What a warning is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum StoryWarningKind {
    /// A scene told after another happens before it, and says nothing of looking back.
    OutOfOrder,
    /// A scene opens by saying it comes after the one before, and its time says otherwise.
    CueContradicts,
    /// A chapter has a scene outside the days its episode covers.
    OutsideSpan,
    /// A character says a nickname that is not theirs to use.
    RestrictedAlias,
    /// A character refers to something before the scene where they learn it.
    UnknownFact,
}

/// A scene named in a warning.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SceneRef {
    /// The part's branch identifier.
    pub branch_id: String,
    /// The part's label.
    pub part_label: String,
    /// The scene's place in the part, from 0.
    pub scene: u32,
    /// What the author wrote for when it happens.
    pub when: Option<String>,
    /// Where it happens.
    pub place: Option<String>,
}

/// One thing the scenes do not agree about, with where it is, the words that show it and what to do.
/// The author decides; nothing blocks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct StoryWarning {
    pub kind: StoryWarningKind,
    /// Where it is: the part and the scene.
    pub at: SceneRef,
    /// The scene's id, when it has one.
    pub scene_id: Option<String>,
    /// The words that show it, as the author wrote them.
    pub quote: String,
    /// The scene it is compared with (time), or where the one who speaks learns it (the ledger).
    pub other: Option<SceneRef>,
    /// The phrase that opens the scene to say it comes after (time).
    pub cue: Option<String>,
    /// How many days the episode covers, and the first and last of them when they are dates.
    #[ts(type = "number | null")]
    pub span_days: Option<i64>,
    pub span_from: Option<String>,
    pub span_to: Option<String>,
    /// The root the line is about: the owner of the nickname, or the fact.
    pub root_id: Option<String>,
    pub root_name: Option<String>,
    /// Who says it.
    pub speaker_id: Option<String>,
    pub speaker_name: Option<String>,
    /// The nickname, or the name the line gives the fact.
    pub word: Option<String>,
}

/// A scene as the chronology draws it, under the part that tells it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TimelineScene {
    /// The part's position among the timeline's parts.
    pub part: u32,
    /// The scene's place in the part, from 0.
    pub index: u32,
    pub id: Option<String>,
    pub when: Option<String>,
    pub place: Option<String>,
    pub present: Vec<String>,
    pub kind: Option<String>,
    /// The words say a time the engine could place.
    pub placed: bool,
    /// The scene is in a warning about the time.
    pub warned: bool,
    /// Its first words.
    pub excerpt: String,
}

/// Names the scene popover offers for its places and who is present.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SceneSuggestions {
    /// Places the scene names, the most named first.
    pub places: Vec<String>,
    /// Who the scene names, the most named first.
    pub present: Vec<String>,
}

pub(crate) fn declarations(config: &ts_rs::Config) -> [String; 5] {
    [
        StoryWarningKind::decl(config),
        SceneRef::decl(config),
        StoryWarning::decl(config),
        TimelineScene::decl(config),
        SceneSuggestions::decl(config),
    ]
}

// ── The work's scenes, read once ────────────────────────────────────────────────────────────────

/// The scenes of a work with the order they are told in and the places they sit in the tree.
pub(crate) struct Study {
    pub(crate) parts: Vec<PartRecord>,
    nodes: Vec<Node>,
    scenes_config: ScenesConfig,
    /// For each part and scene, the time the author's words say.
    pub(crate) moments: Vec<Vec<Option<Moment>>>,
    /// Every scene in the order they are told, as (part, scene).
    flat: Vec<(usize, usize)>,
    /// The contradictions the checks found, over positions in `flat`.
    time_issues: Vec<TimeIssue>,
    span_days: Option<i64>,
}

fn clock(kit: &Kit) -> StoryClock {
    StoryClock::new(&story(kit).map_or_else(StoryVocabulary::default, |config| config.vocabulary()))
}

/// Each part's chapter (its parent) and the episode above it, as positions among the nodes.
fn homes(
    parts: &[PartRecord],
    nodes: &[Node],
    span_level: &str,
) -> Vec<(Option<usize>, Option<usize>)> {
    parts
        .iter()
        .map(|part| {
            let at = nodes.iter().position(|node| node.id == part.branch_id);
            let chapter = at.and_then(|at| nodes[at].parent);
            let mut up = chapter;
            while let Some(index) = up.filter(|&index| nodes[index].level.id != span_level) {
                up = nodes[index].parent;
            }
            (chapter, up)
        })
        .collect()
}

fn time_rules(config: &ScenesConfig) -> TimeRules {
    let timeline = &config.timeline;
    TimeRules {
        after_cues: timeline.after_cues.clone(),
        before_cues: timeline.before_cues.clone(),
        retrospective_kinds: timeline.retrospective_kinds.clone(),
        cue_chars: timeline.cue_chars,
    }
}

/// Reads every part's scenes and checks their times against the order they are told in.
pub(crate) fn study(directory: &Directory, kit: &Kit) -> Study {
    let parts = read_parts(directory, kit);
    let nodes = tree::scan_open(directory, kit);
    let scenes_config = kit_scenes(kit);
    let clock = clock(kit);
    let homes = homes(&parts, &nodes, &scenes_config.timeline.span_level);
    let span_days = span_days(directory, &scenes_config);
    let spans = spans(directory, &nodes, &scenes_config, span_days, &homes);
    let mut flat: Vec<(usize, usize)> = Vec::new();
    let mut listed: Vec<TimedScene<'_>> = Vec::new();
    for (pi, part) in parts.iter().enumerate() {
        for (si, scene) in part.scenes.iter().enumerate() {
            flat.push((pi, si));
            listed.push(TimedScene {
                chapter: homes[pi].0.unwrap_or(usize::MAX - pi),
                episode: homes[pi].1,
                when: scene.info.when.as_deref(),
                kind: scene.info.kind.as_deref(),
                text: &scene.text,
            });
        }
    }
    let all = moments(&clock, &listed);
    let found = check_time(&clock, &time_rules(&scenes_config), &listed, &spans);
    let mut shaped: Vec<Vec<Option<Moment>>> =
        parts.iter().map(|p| vec![None; p.scenes.len()]).collect();
    for (&(pi, si), moment) in flat.iter().zip(all) {
        shaped[pi][si] = moment;
    }
    Study {
        parts,
        nodes,
        scenes_config,
        moments: shaped,
        flat,
        time_issues: found,
        span_days,
    }
}

/// How many days the work says an episode covers.
fn span_days(directory: &Directory, config: &ScenesConfig) -> Option<i64> {
    let key = &config.timeline.span_days_key;
    if key.is_empty() {
        return None;
    }
    let source = String::from_utf8(directory.read(Path::new("index.md")).ok()?).ok()?;
    field(split(&source).front, key)?
        .trim()
        .parse::<i64>()
        .ok()
        .filter(|days| (1..=3660).contains(days))
}

fn spans(
    directory: &Directory,
    nodes: &[Node],
    config: &ScenesConfig,
    days: Option<i64>,
    homes: &[(Option<usize>, Option<usize>)],
) -> Vec<EpisodeSpan> {
    let Some(days) = days else {
        return Vec::new();
    };
    let mut episodes: Vec<usize> = homes.iter().filter_map(|(_, episode)| *episode).collect();
    episodes.sort_unstable();
    episodes.dedup();
    episodes
        .into_iter()
        .map(|episode| EpisodeSpan {
            episode,
            days,
            starts: starts(directory, &nodes[episode], &config.timeline.starts_key),
        })
        .collect()
}

fn starts(directory: &Directory, node: &Node, key: &str) -> Option<String> {
    if key.is_empty() {
        return None;
    }
    let source = String::from_utf8(directory.read(Path::new(&node.id)).ok()?).ok()?;
    field(split(&source).front, key).filter(|value| !value.trim().is_empty())
}

impl Study {
    fn reference(&self, pi: usize, si: usize) -> SceneRef {
        let part = &self.parts[pi];
        let scene = &part.scenes[si].info;
        SceneRef {
            branch_id: part.branch_id.clone(),
            part_label: part.label.clone(),
            scene: scene.index,
            when: scene.when.clone(),
            place: scene.place.clone(),
        }
    }

    fn warning(&self, kind: StoryWarningKind, pi: usize, si: usize, quote: String) -> StoryWarning {
        StoryWarning {
            kind,
            at: self.reference(pi, si),
            scene_id: self.parts[pi].scenes[si].info.id.clone(),
            quote,
            other: None,
            cue: None,
            span_days: None,
            span_from: None,
            span_to: None,
            root_id: None,
            root_name: None,
            speaker_id: None,
            speaker_name: None,
            word: None,
        }
    }

    /// The warnings about the story's time.
    pub(crate) fn time_warnings(&self) -> Vec<StoryWarning> {
        self.time_issues
            .iter()
            .map(|issue| {
                let quote = |scene: &SceneRecord| opening_sentence(&scene.text);
                let (pi, si) = self.flat[match issue {
                    TimeIssue::OutOfOrder { scene, .. }
                    | TimeIssue::CueContradicts { scene, .. }
                    | TimeIssue::OutsideSpan { scene, .. } => *scene,
                }];
                let here = &self.parts[pi].scenes[si];
                match issue {
                    TimeIssue::OutOfOrder { with, .. } => {
                        let (wp, ws) = self.flat[*with];
                        let mut warning =
                            self.warning(StoryWarningKind::OutOfOrder, pi, si, quote(here));
                        warning.other = Some(self.reference(wp, ws));
                        warning
                    }
                    TimeIssue::CueContradicts {
                        with,
                        cue,
                        sentence,
                        ..
                    } => {
                        let (wp, ws) = self.flat[*with];
                        let mut warning = self.warning(
                            StoryWarningKind::CueContradicts,
                            pi,
                            si,
                            sentence.clone(),
                        );
                        warning.other = Some(self.reference(wp, ws));
                        warning.cue = Some(cue.clone());
                        warning
                    }
                    TimeIssue::OutsideSpan { from, until, .. } => {
                        let mut warning =
                            self.warning(StoryWarningKind::OutsideSpan, pi, si, quote(here));
                        warning.span_days = self.span_days;
                        warning.span_from = from.date();
                        warning.span_to = until.plus_days(-1).date();
                        warning
                    }
                }
            })
            .collect()
    }

    /// The scenes of the given parts for the chronology, each with its part's position in `parts`.
    pub(crate) fn timeline_scenes(&self, parts: &[&str]) -> Vec<TimelineScene> {
        let warned: Vec<(usize, usize)> = self
            .time_issues
            .iter()
            .map(|issue| {
                self.flat[match issue {
                    TimeIssue::OutOfOrder { scene, .. }
                    | TimeIssue::CueContradicts { scene, .. }
                    | TimeIssue::OutsideSpan { scene, .. } => *scene,
                }]
            })
            .collect();
        let mut out = Vec::new();
        for (at, id) in parts.iter().enumerate() {
            let Some(pi) = self.parts.iter().position(|part| part.branch_id == *id) else {
                continue;
            };
            for (si, scene) in self.parts[pi].scenes.iter().enumerate() {
                let info = &scene.info;
                out.push(TimelineScene {
                    part: u32::try_from(at).unwrap_or(u32::MAX),
                    index: info.index,
                    id: info.id.clone(),
                    when: info.when.clone(),
                    place: info.place.clone(),
                    present: info.present.clone(),
                    kind: info.kind.clone(),
                    placed: self.moments[pi][si].is_some(),
                    warned: warned.contains(&(pi, si)),
                    excerpt: info.excerpt.clone(),
                });
            }
        }
        out
    }

    /// Where a part or chapter first appears in the telling: its position among the parts.
    fn first_part_of(&self, branch: &str) -> Option<usize> {
        if let Some(at) = self.parts.iter().position(|part| part.branch_id == branch) {
            return Some(at);
        }
        let node = self.nodes.iter().position(|node| node.id == branch)?;
        self.parts.iter().position(|part| {
            let mut up = self.nodes.iter().position(|n| n.id == part.branch_id);
            while let Some(index) = up {
                if index == node {
                    return true;
                }
                up = self.nodes[index].parent;
            }
            false
        })
    }

    /// Where a scene sits in the telling, by its id.
    pub(crate) fn find_scene(&self, id: &str) -> Option<Spot> {
        self.parts.iter().enumerate().find_map(|(pi, part)| {
            part.scenes
                .iter()
                .position(|scene| scene.info.id.as_deref() == Some(id))
                .map(|si| (pi, si))
        })
    }

    /// The spot a line says something is known or used since: the scene when its id is found, else the
    /// start of the part (or of the chapter's first part).
    fn since_spot(&self, since: Option<&str>, scene: Option<&str>) -> Option<Spot> {
        let since = since?;
        if since == "always" {
            return None;
        }
        if let Some(found) = scene.and_then(|id| self.find_scene(id)) {
            return Some(found);
        }
        self.first_part_of(since).map(|pi| (pi, 0))
    }

    /// The scene at a spot as a reference.
    pub(crate) fn at(&self, spot: Spot) -> SceneRef {
        self.reference(spot.0, spot.1)
    }
}

// ── The ledger ──────────────────────────────────────────────────────────────────────────────────

/// What the roots say about who uses and knows what, ready to check the scenes against.
pub(crate) struct Book {
    ledger: Ledger,
    names: BTreeMap<String, String>,
    /// The facts and the nicknames, for the reads that ask about one scene.
    pub(crate) facts: Vec<FactRule>,
    pub(crate) aliases: Vec<AliasRule>,
}

fn dialogue_rules(config: &ScenesConfig) -> DialogueRules {
    DialogueRules {
        dashes: config
            .dialogue
            .dashes
            .iter()
            .filter_map(|dash| dash.chars().next())
            .collect(),
        speech_verbs: config.dialogue.speech_verbs.clone(),
        addressee: config.dialogue.addressee.clone(),
    }
}

/// Reads the roots' lines into rules.
pub(crate) fn book(directory: &Directory, study: &Study, root_types: &[RootType]) -> Book {
    let present: Vec<&str> = root_types
        .iter()
        .filter(|kind| kind.scene_role.as_deref() == Some("present"))
        .map(|kind| kind.id.as_str())
        .collect();
    let mut names: BTreeMap<String, String> = BTreeMap::new();
    let mut characters: Vec<(String, String)> = Vec::new();
    let mut facts: Vec<FactRule> = Vec::new();
    let mut aliases: Vec<AliasRule> = Vec::new();
    for source in root_sources(directory) {
        let Some(header) = RootHeader::read(split(&source.source).front) else {
            continue;
        };
        let summary = source.summary(&header);
        if summary.deprecated || summary.malformed {
            continue;
        }
        names.insert(summary.id.clone(), summary.name.clone());
        if present.contains(&summary.type_id.as_str()) {
            for name in std::iter::once(&summary.name).chain(&summary.aliases) {
                characters.push((summary.id.clone(), name.clone()));
            }
            read_aliases(&source.id, &header, study, &mut aliases);
        }
        facts.extend(fact_rule(&source.id, &header, &summary, study));
    }
    let ledger = Ledger::new(
        characters
            .iter()
            .map(|(id, name)| (id.as_str(), name.as_str())),
        aliases.clone(),
        facts.clone(),
        dialogue_rules(&study.scenes_config),
    );
    Book {
        ledger,
        names,
        facts,
        aliases,
    }
}

/// What a root says about who knows it, when it says anything.
fn fact_rule(
    id: &str,
    header: &RootHeader<'_>,
    summary: &crate::RootSummary,
    study: &Study,
) -> Option<FactRule> {
    let lines = known_lines(id, header);
    if lines.is_empty() {
        return None;
    }
    let mut rule = FactRule {
        fact: summary.id.clone(),
        names: std::iter::once(summary.name.clone())
            .chain(summary.aliases.clone())
            .collect(),
        knows: Vec::new(),
        unaware: Vec::new(),
    };
    for line in lines {
        match line.since {
            None => rule.unaware.push(line.who),
            Some(since) => rule.knows.push(Since {
                who: line.who,
                since: study.since_spot(Some(&since), line.scene.as_deref()),
            }),
        }
    }
    Some(rule)
}

fn read_aliases(id: &str, header: &RootHeader<'_>, study: &Study, rules: &mut Vec<AliasRule>) {
    let mut found: Vec<AliasRule> = Vec::new();
    for line in alias_lines(id, header) {
        let user = Since {
            who: line.who,
            since: study.since_spot(line.since.as_deref(), line.scene.as_deref()),
        };
        match found.iter_mut().find(|rule| rule.alias == line.alias) {
            Some(rule) => rule.users.push(user),
            None => found.push(AliasRule {
                alias: line.alias,
                owner: id.to_owned(),
                users: vec![user],
            }),
        }
    }
    rules.extend(found);
}

impl Book {
    /// The warnings the scenes' dialogue raises.
    pub(crate) fn warnings(&self, study: &Study) -> Vec<StoryWarning> {
        let name = |id: &str| self.names.get(id).cloned().unwrap_or_else(|| id.to_owned());
        let mut out = Vec::new();
        for (pi, part) in study.parts.iter().enumerate() {
            for (si, scene) in part.scenes.iter().enumerate() {
                for issue in self.ledger.check(&scene.text, (pi, si)) {
                    out.push(match issue {
                        LedgerIssue::RestrictedAlias {
                            alias,
                            owner,
                            speaker,
                            sentence,
                        } => {
                            let mut warning =
                                study.warning(StoryWarningKind::RestrictedAlias, pi, si, sentence);
                            warning.root_name = Some(name(&owner));
                            warning.root_id = Some(owner);
                            warning.speaker_name = Some(name(&speaker));
                            warning.speaker_id = Some(speaker);
                            warning.word = Some(alias);
                            warning
                        }
                        LedgerIssue::UnknownFact {
                            fact,
                            speaker,
                            name: used,
                            sentence,
                            learns,
                        } => {
                            let mut warning =
                                study.warning(StoryWarningKind::UnknownFact, pi, si, sentence);
                            warning.other = learns.map(|spot| study.at(spot));
                            warning.root_name = Some(name(&fact));
                            warning.root_id = Some(fact);
                            warning.speaker_name = Some(name(&speaker));
                            warning.speaker_id = Some(speaker);
                            warning.word = Some(used);
                            warning
                        }
                    });
                }
            }
        }
        out
    }

    /// The name of a root as the roots give it.
    pub(crate) fn name(&self, id: &str) -> Option<&str> {
        self.names.get(id).map(String::as_str)
    }
}

/// Every warning of the work's scenes, or of one part, in the order the work is told.
pub(crate) fn warnings(
    directory: &Directory,
    kit: &Kit,
    root_types: &[RootType],
    branch: Option<&str>,
) -> Vec<StoryWarning> {
    let study = study(directory, kit);
    let book = book(directory, &study, root_types);
    let mut all = study.time_warnings();
    all.extend(book.warnings(&study));
    all.retain(|warning| branch.is_none_or(|id| warning.at.branch_id == id));
    let order = |warning: &StoryWarning| {
        (
            study
                .parts
                .iter()
                .position(|part| part.branch_id == warning.at.branch_id),
            warning.at.scene,
        )
    };
    all.sort_by_key(order);
    all.truncate(MAX_WARNINGS);
    all
}

// ── What the popover suggests ───────────────────────────────────────────────────────────────────

/// The places and the characters a scene's prose names, from the roots whose types the kit says are
/// places and characters in a scene.
pub(crate) fn suggestions(
    directory: &Directory,
    scene_text: &str,
    root_types: &[RootType],
) -> SceneSuggestions {
    let (entries, display) = scene_roots(directory, root_types);
    let matcher = MentionNames::new(
        entries
            .iter()
            .map(|(id, name)| (id.as_str(), name.as_str())),
    );
    let mut counts: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    let mut order = 0;
    let prose = markdown_prose(scene_text);
    for paragraph in prose.lines() {
        for found in matcher.appearances(paragraph) {
            let entry = counts.entry(found.root).or_insert_with(|| {
                order += 1;
                (0, order)
            });
            entry.0 += 1;
        }
    }
    let mut ranked: Vec<(&str, (usize, usize))> = counts.into_iter().collect();
    ranked.sort_by(|a, b| b.1.0.cmp(&a.1.0).then(a.1.1.cmp(&b.1.1)));
    let pick = |wanted: &str, limit: usize| -> Vec<String> {
        ranked
            .iter()
            .filter_map(|(id, _)| display.get(*id))
            .filter(|(_, role)| role == wanted)
            .map(|(name, _)| name.clone())
            .take(limit)
            .collect()
    };
    SceneSuggestions {
        places: pick("place", MAX_PLACES),
        present: pick("present", MAX_PRESENT),
    }
}

/// The names of the roots with a role in a scene (root id and name), and each one's name and role.
type SceneRoots = (Vec<(String, String)>, BTreeMap<String, (String, String)>);

/// The names (root id, name) of the roots whose type the kit gives a role in a scene, and for each its
/// name and role.
fn scene_roots(directory: &Directory, root_types: &[RootType]) -> SceneRoots {
    let mut entries = Vec::new();
    let mut display = BTreeMap::new();
    for source in root_sources(directory) {
        let Some(header) = RootHeader::read(split(&source.source).front) else {
            continue;
        };
        let summary = source.summary(&header);
        let role = root_types
            .iter()
            .find(|kind| kind.id == summary.type_id)
            .and_then(|kind| kind.scene_role.clone());
        let Some(role) = role.filter(|_| !summary.deprecated && !summary.malformed) else {
            continue;
        };
        for name in std::iter::once(&summary.name).chain(&summary.aliases) {
            entries.push((summary.id.clone(), name.clone()));
        }
        display.insert(summary.id, (summary.name, role));
    }
    (entries, display)
}

/// What the popover suggests for one scene of one part.
pub(crate) fn suggestions_for(
    directory: &Directory,
    kit: &Kit,
    root_types: &[RootType],
    branch: &str,
    index: usize,
) -> Option<SceneSuggestions> {
    let parts = read_parts(directory, kit);
    let scene = parts
        .iter()
        .find(|part| part.branch_id == branch)?
        .scenes
        .get(index)?;
    Some(suggestions(directory, &scene.text, root_types))
}

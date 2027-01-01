//! The story's chronology: its events in story order, the parts that tell them in the order they are
//! told, and the threads the story opens and has yet to close. Everything here is derived from the
//! author's files; the only thing the app ever writes is the order of an event the author arranged.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;

use serde::Serialize;
use ts_rs::TS;
use vivarium_core::{Kit, RootHeader, StoryClock, field, normalize_name, split};

use super::{MapGroup, Scope, known_kit, timeline_dates, timeline_days};
use crate::base::error::EngineError;
use crate::kit::payload::TypeInfo;
use crate::kit::{self, StoryConfig, story};
use crate::roots::payload::RootSummary;
use crate::roots::{RootNames, RootSource, root_sources};
use crate::store::Directory;
use crate::store::index::Cache;
use crate::story::index::{Mentions, revised};
use crate::story::story_scenes::{self, TimelineScene};
use crate::tree::opened::OpenedWork;
use crate::tree::trail;

/// How an event came to have its place in the story.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Placement {
    /// The author's words say when it happens and the engine read them.
    Words,
    /// The words do not say it, and the author arranged the event between others.
    Arranged,
    /// Nothing places it yet.
    Unplaced,
}

/// Where a thread stands, as the author wrote it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ThreadState {
    Open,
    Closed,
    Abandoned,
}

/// An event of the story and where it sits in the story's time and in the telling.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TimelineEvent {
    pub root: RootSummary,
    /// The author's own words for when it happens.
    pub when: Option<String>,
    pub placement: Placement,
    /// The sortable position in the story, when it has one.
    #[ts(type = "number | null")]
    pub order: Option<i64>,
    /// The parts that tell it, as positions in the timeline's parts, in the order they are told.
    pub told_in: Vec<usize>,
    /// The day it happens (`YYYY-MM-DD`) when its own words say one, or else the day the episode that tells it begins.
    pub day: Option<String>,
    /// Its words say it only roughly («hacia»), so it is drawn with soft edges.
    pub soft: bool,
    /// How its date reads at each scale of the axis.
    pub marks: Option<ScaleMarks>,
}

/// The scales of the axis (P17).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum TimeScale {
    Days,
    Months,
    Years,
    Centuries,
}

/// A date as each scale marks it; none where it says nothing that fine or that coarse.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ScaleMarks {
    pub days: Option<String>,
    pub months: Option<String>,
    pub years: Option<String>,
    pub centuries: Option<String>,
}

/// A stretch of the story an episode's «Cuándo.» line dates.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TimelineEpisode {
    pub label: String,
    /// The first day it says, `YYYY-MM-DD`.
    pub from: String,
    /// The last day it says, when it says two.
    pub to: Option<String>,
}

/// A part of the work in the order it is told.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TimelinePart {
    pub id: String,
    pub label: String,
    pub trail: String,
    /// The episode, in the timeline's episodes, whose «Cuándo.» dates it.
    pub episode: Option<usize>,
    /// The label of the chapter (or whatever level the maps group by) the part sits in.
    pub group_label: Option<String>,
    /// The part is not published.
    pub draft: bool,
}

/// A thread the story opens, with the stretch of the telling it runs through.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TimelineThread {
    pub root: RootSummary,
    pub state: ThreadState,
    /// What it opens, in the author's words.
    pub opened: Option<String>,
    /// How it should close, in the author's words.
    pub closes: Option<String>,
    /// The part it is first named in, as a position in the timeline's parts.
    pub start: Option<usize>,
    /// The part it closes in, or the last part that names it; open threads have none.
    pub end: Option<usize>,
    /// It was planted before the first part shown.
    pub starts_before: bool,
    /// It goes on past the last part shown.
    pub continues: bool,
    /// Nothing closes it yet: it runs to the end of the telling.
    pub open_ended: bool,
    /// It is open, named in one stretch of the work and never again after it.
    pub waiting: bool,
    /// The label of the part where it was planted.
    pub planted_in: Option<String>,
    /// For an open thread, how many chapters (or whatever the maps group by) the telling has gone on since it was
    /// last named; none while it is named in the last one.
    pub away: Option<usize>,
}

/// The story's events, parts and threads, for the work or for one chapter of it.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Timeline {
    /// Events in story order; those nothing places come last.
    pub events: Vec<TimelineEvent>,
    /// The parts, in the order they are told.
    pub parts: Vec<TimelinePart>,
    /// The stretches of the story the episodes' «Cuándo.» lines date, in the order they are told.
    pub episodes: Vec<TimelineEpisode>,
    pub threads: Vec<TimelineThread>,
    /// The scenes of the parts shown, in the order they are told, each under its part.
    pub scenes: Vec<TimelineScene>,
    pub groups: Vec<MapGroup>,
    pub group_id: Option<String>,
    pub suggested_group: Option<String>,
    pub group_level: Option<TypeInfo>,
    /// Whether the work's kit tells time at all.
    pub supported: bool,
    /// The scale the dates ask for; none while nothing is dated.
    pub scale: Option<TimeScale>,
}

impl Timeline {
    fn unsupported() -> Self {
        Self {
            events: Vec::new(),
            parts: Vec::new(),
            episodes: Vec::new(),
            threads: Vec::new(),
            scenes: Vec::new(),
            groups: Vec::new(),
            group_id: None,
            suggested_group: None,
            group_level: None,
            supported: false,
            scale: None,
        }
    }
}

pub(crate) fn declarations(config: &ts_rs::Config) -> [String; 9] {
    [
        Placement::decl(config),
        TimeScale::decl(config),
        ScaleMarks::decl(config),
        ThreadState::decl(config),
        TimelineEvent::decl(config),
        TimelinePart::decl(config),
        TimelineThread::decl(config),
        TimelineEpisode::decl(config),
        Timeline::decl(config),
    ]
}

pub(crate) fn read_timeline(
    space: &Path,
    work: &Path,
    kit: &Kit,
    group_id: Option<&str>,
    current: Option<&str>,
) -> Result<Timeline, EngineError> {
    let directory = Directory::open(work)?;
    let kit = known_kit(work, kit);
    let Some((kit, config)) = kit.and_then(|kit| Some((kit, story(kit)?))) else {
        return Ok(Timeline::unsupported());
    };
    let cache = Cache::open(space, &directory);
    // The tree, what each part says, the scenes and the days come from this one reading.
    let opened = OpenedWork::with_kit(directory.clone(), kit);
    let scope = Scope::new(opened.nodes(), Some(kit), group_id, current)?;
    let sources = root_sources(&directory);
    let reads = kit::date_reader(kit);
    let roots = story_roots(&sources, &config, &tracked_types(&kit.id), &reads);
    let (told, mentioned) = told_in(&opened, cache.as_ref(), &sources, &roots, &scope)?;
    if !directory.is_current() {
        return Err(EngineError::NotFound(work.display().to_string()));
    }
    let parts = telling(&scope, &told);
    let mut timeline = compose(
        &config.vocabulary(),
        roots,
        &parts,
        &told,
        scope.group.is_none(),
    );
    timeline.scale = timeline_dates::place(
        &mut timeline.events,
        &config.date_words(&kit.bring_in.retired.months),
        config.era_label(),
    );
    let shown: Vec<&str> = timeline.parts.iter().map(|part| part.id.as_str()).collect();
    timeline.scenes = story_scenes::study(&opened).timeline_scenes(&shown);
    timeline_days::date(&mut timeline, &opened, &kit::view_words(kit));
    timeline.groups = scope.options(&mentioned);
    timeline.group_id = group_id.map(str::to_owned);
    timeline.suggested_group = scope.suggested();
    timeline.group_level = scope.level.map(TypeInfo::from);
    Ok(timeline)
}

/// The kinds of root the kit says track their return.
fn tracked_types(kit_id: &str) -> Vec<String> {
    kit::kit_data(kit_id)
        .map(|data| {
            data.root_types
                .iter()
                .filter(|kind| kind.tracks_return)
                .map(|kind| kind.id.clone())
                .collect()
        })
        .unwrap_or_default()
}

/// The branches that name each root, by the root's id.
type Told = BTreeMap<String, BTreeSet<usize>>;

/// The branches that tell each event and thread, and the groups that tell any of them. A branch tells one when it
/// names it, and when the root's own text links that branch: a thread is often called by a title no page says.
fn told_in(
    opened: &OpenedWork<'_>,
    cache: Option<&Cache>,
    sources: &[RootSource],
    roots: &[StoryRoot],
    scope: &Scope<'_>,
) -> Result<(Told, BTreeSet<usize>), EngineError> {
    let names: Vec<_> = sources
        .iter()
        .filter_map(|source| {
            let header = RootHeader::read(split(source.seen()).front)?;
            let summary = source.summary(&header);
            (!summary.deprecated).then_some(summary)
        })
        .collect();
    let names = Arc::new(RootNames::from_roots(names));
    let mentions = Mentions::read_at(opened.directory().clone(), names)?;
    let named: BTreeSet<_> = roots.iter().map(|root| root.summary.id.as_str()).collect();
    let mut told = linked_in(sources, &named, scope);
    for (index, branch) in scope.branches.iter().enumerate() {
        let held = || opened.text(&branch.id).map(|text| revised(text.to_owned()));
        let Some((_, edges)) = mentions.edges_of(cache, branch, None, held) else {
            continue;
        };
        for edge in edges.iter().filter(|edge| edge.former_name.is_none()) {
            if !named.contains(edge.root.as_str()) {
                continue;
            }
            told.entry(edge.root.clone()).or_default().insert(index);
        }
    }
    let mentioned = told
        .values()
        .flatten()
        .filter_map(|&index| scope.owners[index])
        .collect();
    Ok((told, mentioned))
}

/// The branches each root's own text links to. One with branches inside it (a chapter) holds no prose of its own, so
/// linking it tells nothing.
fn linked_in(sources: &[RootSource], named: &BTreeSet<&str>, scope: &Scope<'_>) -> Told {
    let holding: BTreeSet<usize> = scope
        .branches
        .iter()
        .filter_map(|node| node.parent)
        .collect();
    let mut told = Told::new();
    for source in sources
        .iter()
        .filter(|source| named.contains(source.id.as_str()))
    {
        let parts: BTreeSet<usize> = source
            .linked_files()
            .iter()
            .filter_map(|file| scope.positions.get(file.as_str()).copied())
            .filter(|index| !holding.contains(index))
            .collect();
        if !parts.is_empty() {
            told.insert(source.id.clone(), parts);
        }
    }
    told
}

/// An event or a thread, read from its header.
struct StoryRoot {
    summary: RootSummary,
    kind: Kind,
    when: Option<String>,
    arranged: Option<i64>,
    state: ThreadState,
    opened: Option<String>,
    closes: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Event,
    Thread,
}

/// The story's events and threads: roots of the event type, and of the thread type or of any type the kit says tracks
/// its return (an object planted in one scene and paid off in another), so that what the story plants has its bar.
fn story_roots(
    sources: &[RootSource],
    config: &StoryConfig,
    tracked: &[String],
    reads: &dyn Fn(&str) -> bool,
) -> Vec<StoryRoot> {
    sources
        .iter()
        .filter_map(|source| {
            let header = RootHeader::read(split(source.seen()).front)?;
            let summary = source.summary(&header);
            if summary.deprecated || summary.malformed {
                return None;
            }
            let kind = if summary.type_id == config.event_type {
                Kind::Event
            } else if summary.type_id == config.thread_type || tracked.contains(&summary.type_id) {
                Kind::Thread
            } else {
                let arranged = header.integer(&config.arranged).is_some();
                placed(&source.source, arranged, reads).then_some(Kind::Event)?
            };
            let text = |key: &str| {
                header
                    .text(key)
                    .map(str::trim)
                    .filter(|text| !text.is_empty())
                    .map(str::to_owned)
            };
            Some(StoryRoot {
                kind,
                // A year written bare, «1789», is a number to YAML.
                when: text(&config.when)
                    .or_else(|| bare_year(&source.source, &config.when))
                    .or_else(|| moment_of(&source.source)),
                arranged: header.integer(&config.arranged),
                state: thread_state(text(&config.thread_state).as_deref(), config),
                opened: text(&config.thread_opened),
                closes: text(&config.thread_closes),
                summary,
            })
        })
        .collect()
}

fn bare_year(source: &str, key: &str) -> Option<String> {
    field(split(source).front, key)
        .filter(|value| !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_digit()))
}

/// Whether a root that is no event of the kit is on the timeline: the author arranged it, or its
/// moment is understood. A moment kept as text alone stays on its page.
pub(crate) fn placed(source: &str, arranged: bool, reads: &dyn Fn(&str) -> bool) -> bool {
    arranged || moment_of(source).is_some_and(|words| reads(&words))
}

/// What the author wrote of the first property that holds a moment, under any name: it puts its
/// root on the timeline (E137).
pub(crate) fn moment_of(source: &str) -> Option<String> {
    vivarium_core::read_properties(split(source).front)
        .into_iter()
        .filter(|property| property.holds == vivarium_core::Holds::Moment)
        .find_map(|property| property.values.first()?.words().first().cloned())
        .filter(|words| !words.trim().is_empty())
}

fn thread_state(text: Option<&str>, config: &StoryConfig) -> ThreadState {
    let Some(text) = text.map(normalize_name) else {
        return ThreadState::Open;
    };
    let says = |words: &[String]| words.iter().any(|word| normalize_name(word) == text);
    if says(&config.states.closed) {
        ThreadState::Closed
    } else if says(&config.states.abandoned) {
        ThreadState::Abandoned
    } else {
        ThreadState::Open
    }
}

/// What the telling needs to know about one part.
struct Part {
    /// Its position in the work's branches.
    node: usize,
    id: String,
    label: String,
    trail: String,
    group: Option<usize>,
    group_label: Option<String>,
    draft: bool,
    in_scope: bool,
}

/// The parts, in the order they are told: the branches that hold prose, which are the branches with
/// nothing inside them and the ones that name any root.
fn telling(scope: &Scope<'_>, told: &BTreeMap<String, BTreeSet<usize>>) -> Vec<Part> {
    let nodes = scope.branches;
    let holding: BTreeSet<usize> = nodes.iter().filter_map(|node| node.parent).collect();
    let named: BTreeSet<usize> = told.values().flatten().copied().collect();
    let owners: Vec<usize> = scope
        .owners
        .iter()
        .flatten()
        .copied()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    nodes
        .iter()
        .enumerate()
        .filter(|(index, _)| !holding.contains(index) || named.contains(index))
        .map(|(index, node)| {
            let group = scope.owners[index];
            Part {
                node: index,
                id: node.id.clone(),
                label: node.label.clone(),
                trail: trail(nodes, index).join(" · "),
                group: group.and_then(|at| owners.iter().position(|owner| *owner == at)),
                group_label: group.map(|at| nodes[at].label.clone()),
                draft: !nodes[index].firm,
                in_scope: scope.includes(index),
            }
        })
        .collect()
}

/// Builds the timeline from what the files say. It reads nothing itself, so what it decides can be
/// tested apart from the disk. `whole_work` is whether no chapter was chosen.
fn compose(
    vocabulary: &vivarium_core::StoryVocabulary,
    roots: Vec<StoryRoot>,
    parts: &[Part],
    told: &Told,
    whole_work: bool,
) -> Timeline {
    let clock = StoryClock::new(vocabulary);
    let shown: Vec<usize> = (0..parts.len()).filter(|&at| parts[at].in_scope).collect();
    let position: BTreeMap<usize, usize> = shown
        .iter()
        .enumerate()
        .map(|(at, &part)| (part, at))
        .collect();
    let part_of: BTreeMap<usize, usize> = parts
        .iter()
        .enumerate()
        .map(|(at, part)| (part.node, at))
        .collect();
    let mut events = Vec::new();
    let mut threads = Vec::new();
    for root in roots {
        let mut everywhere: Vec<usize> = told
            .get(&root.summary.id)
            .into_iter()
            .flatten()
            .filter_map(|node| part_of.get(node).copied())
            .collect();
        everywhere.sort_unstable();
        let here: Vec<usize> = everywhere
            .iter()
            .filter_map(|part| position.get(part).copied())
            .collect();
        match root.kind {
            Kind::Event if whole_work || !here.is_empty() => events.push(event(&clock, root, here)),
            Kind::Event => {}
            Kind::Thread => threads.extend(thread(root, parts, &everywhere, &shown, whole_work)),
        }
    }
    sort_in_story_order(&mut events, &mut threads);
    Timeline {
        events,
        parts: shown.iter().map(|&at| shown_part(&parts[at])).collect(),
        episodes: Vec::new(),
        threads,
        scenes: Vec::new(),
        groups: Vec::new(),
        group_id: None,
        suggested_group: None,
        group_level: None,
        supported: true,
        scale: None,
    }
}

pub(super) fn sort_in_story_order(events: &mut [TimelineEvent], threads: &mut [TimelineThread]) {
    events.sort_by_cached_key(|event| {
        (
            event.order.is_none(),
            event.order,
            normalize_name(&event.root.name),
            event.root.id.clone(),
        )
    });
    threads.sort_by_cached_key(|thread| {
        (
            thread.start.is_none(),
            thread.start,
            normalize_name(&thread.root.name),
        )
    });
}

fn shown_part(part: &Part) -> TimelinePart {
    TimelinePart {
        id: part.id.clone(),
        label: part.label.clone(),
        trail: part.trail.clone(),
        episode: None,
        group_label: part.group_label.clone(),
        draft: part.draft,
    }
}

fn event(clock: &StoryClock, root: StoryRoot, told_in: Vec<usize>) -> TimelineEvent {
    let words = root.when.as_deref();
    let parsed = words
        .and_then(|words| clock.parse(words))
        .map(|time| time.order);
    let (placement, order) = match (parsed, root.arranged) {
        (Some(order), _) => (Placement::Words, Some(order)),
        (None, Some(order)) => (Placement::Arranged, Some(order)),
        (None, None) => (Placement::Unplaced, None),
    };
    TimelineEvent {
        root: root.summary,
        when: root.when,
        placement,
        order,
        told_in,
        day: None,
        soft: false,
        marks: None,
    }
}

/// A thread's span in the telling. `everywhere` holds every part that names it, `shown` the parts of
/// the scope; the span is cut to the scope, and a thread with no part in it is left out of a chapter.
fn thread(
    root: StoryRoot,
    parts: &[Part],
    everywhere: &[usize],
    shown: &[usize],
    whole_work: bool,
) -> Option<TimelineThread> {
    let planted = everywhere.first().copied();
    let open = root.state == ThreadState::Open;
    let waiting = open && waiting(parts, everywhere);
    let reach = if open {
        parts.len().checked_sub(1)
    } else {
        everywhere.last().copied()
    };
    let cut = planted.zip(reach).and_then(|(from, to)| {
        let inside: Vec<usize> = (0..shown.len())
            .filter(|&at| (from..=to).contains(&shown[at]))
            .collect();
        Some((*inside.first()?, *inside.last()?, from, to))
    });
    if cut.is_none() && !whole_work {
        return None;
    }
    Some(TimelineThread {
        planted_in: planted.map(|at| parts[at].label.clone()),
        open_ended: open && planted.is_some(),
        start: cut.map(|(first, ..)| first),
        end: cut.and_then(|(_, last, ..)| (!open).then_some(last)),
        starts_before: cut.is_some_and(|(first, _, from, _)| from < shown[first]),
        continues: cut.is_some_and(|(_, last, _, to)| to > shown[last]),
        state: root.state,
        opened: root.opened,
        closes: root.closes,
        waiting,
        away: open.then(|| away(parts, everywhere)).flatten(),
        root: root.summary,
    })
}

/// How many stretches (chapters) of the telling come after the last one that names the thread.
fn away(parts: &[Part], everywhere: &[usize]) -> Option<usize> {
    let last = parts.iter().filter_map(|part| part.group).max()?;
    let named = everywhere.iter().filter_map(|&at| parts[at].group).max()?;
    (last > named).then(|| last - named)
}

/// An open thread that the work names in one stretch (one chapter, or whatever the maps group by) and
/// never after it, with later stretches still to come.
fn waiting(parts: &[Part], everywhere: &[usize]) -> bool {
    let groups: BTreeSet<Option<usize>> = everywhere.iter().map(|&at| parts[at].group).collect();
    let last = parts.iter().filter_map(|part| part.group).max();
    match (groups.iter().next(), groups.len()) {
        (Some(Some(group)), 1) => last.is_some_and(|last| *group < last),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit;

    fn part(node: usize, label: &str, group: usize, draft: bool, in_scope: bool) -> Part {
        Part {
            node,
            id: format!("branches/{label}.md"),
            label: label.to_owned(),
            trail: label.to_owned(),
            group: Some(group),
            group_label: Some(format!("Cap. {group}")),
            draft,
            in_scope,
        }
    }

    fn thread_root(state: ThreadState) -> StoryRoot {
        StoryRoot {
            summary: RootSummary {
                id: "roots/threads/map.md".to_owned(),
                revision: String::new(),
                type_id: "Thread".to_owned(),
                name: "El mapa".to_owned(),
                aliases: Vec::new(),
                former_names: Vec::new(),
                uncounted_aliases: Vec::new(),
                group_id: None,
                order: None,
                malformed: false,
                deprecated: false,
                picture: None,
                context: crate::roots::payload::RootContext::Detected,
            },
            kind: Kind::Thread,
            when: None,
            arranged: None,
            state,
            opened: None,
            closes: None,
        }
    }

    fn four_parts() -> Vec<Part> {
        vec![
            part(0, "Uno", 0, false, true),
            part(1, "Dos", 1, false, true),
            part(2, "Tres", 2, true, true),
            part(3, "Cuatro", 3, true, true),
        ]
    }

    #[test]
    fn a_closed_thread_runs_from_where_it_is_planted_to_the_last_part_that_names_it() {
        let parts = four_parts();
        let shown: Vec<usize> = (0..4).collect();
        let found = thread(
            thread_root(ThreadState::Closed),
            &parts,
            &[0, 2],
            &shown,
            true,
        );
        let found = found.map(|t| (t.start, t.end, t.open_ended, t.waiting));
        assert_eq!(found, Some((Some(0), Some(2), false, false)));
    }

    #[test]
    fn an_open_thread_runs_open_ended_and_waits_when_named_in_one_chapter_only() {
        let parts = four_parts();
        let shown: Vec<usize> = (0..4).collect();
        let found = thread(thread_root(ThreadState::Open), &parts, &[1], &shown, true);
        let found = found.map(|t| (t.start, t.end, t.open_ended, t.waiting, t.planted_in));
        assert_eq!(
            found,
            Some((Some(1), None, true, true, Some("Dos".to_owned())))
        );
        let returned = thread(
            thread_root(ThreadState::Open),
            &parts,
            &[1, 3],
            &shown,
            true,
        );
        assert_eq!(returned.map(|t| t.waiting), Some(false));
    }

    #[test]
    fn a_thread_named_in_the_last_chapter_only_is_not_waiting() {
        let parts = four_parts();
        let shown: Vec<usize> = (0..4).collect();
        let found = thread(thread_root(ThreadState::Open), &parts, &[3], &shown, true);
        assert_eq!(found.map(|t| t.waiting), Some(false));
    }

    #[test]
    fn an_abandoned_thread_ends_where_it_was_last_named_and_is_not_open_ended() {
        let parts = four_parts();
        let shown: Vec<usize> = (0..4).collect();
        let found = thread(
            thread_root(ThreadState::Abandoned),
            &parts,
            &[0, 1],
            &shown,
            true,
        );
        let found = found.map(|t| (t.state, t.end, t.open_ended));
        assert_eq!(found, Some((ThreadState::Abandoned, Some(1), false)));
    }

    #[test]
    fn a_thread_never_named_has_no_span_and_leaves_a_chapter() {
        let parts = four_parts();
        let shown: Vec<usize> = (0..4).collect();
        let whole = thread(thread_root(ThreadState::Open), &parts, &[], &shown, true);
        assert_eq!(whole.map(|t| (t.start, t.open_ended)), Some((None, false)));
        assert!(thread(thread_root(ThreadState::Open), &parts, &[], &shown, false).is_none());
    }

    #[test]
    fn a_chapter_cuts_a_span_and_marks_what_lies_beyond_it() {
        let mut parts = four_parts();
        parts[0].in_scope = false;
        parts[3].in_scope = false;
        let shown = vec![1, 2];
        let found = thread(
            thread_root(ThreadState::Closed),
            &parts,
            &[0, 3],
            &shown,
            false,
        );
        let found = found.map(|t| (t.start, t.end, t.starts_before, t.continues));
        assert_eq!(found, Some((Some(0), Some(1), true, true)));
    }

    #[test]
    fn the_parts_a_thread_is_named_in_are_draft_or_published_by_their_status() {
        let parts = four_parts();
        assert!(!parts[1].draft && parts[2].draft);
    }

    fn event_root(id: &str, name: &str, when: Option<&str>, arranged: Option<i64>) -> StoryRoot {
        let mut root = thread_root(ThreadState::Open);
        root.kind = Kind::Event;
        root.summary.id = format!("roots/events/{id}.md");
        root.summary.name = name.to_owned();
        root.summary.type_id = "Event".to_owned();
        root.when = when.map(str::to_owned);
        root.arranged = arranged;
        root
    }

    fn vocabulary() -> Result<vivarium_core::StoryVocabulary, EngineError> {
        let data = kit::default_kit()?;
        kit::story(&data.kit)
            .map(|story| story.vocabulary())
            .ok_or_else(|| EngineError::Invalid("the kit tells no time".to_owned()))
    }

    #[test]
    fn events_come_in_story_order_whatever_order_they_are_told_in() -> Result<(), EngineError> {
        let parts = four_parts();
        let told = BTreeMap::from([
            ("roots/events/storm.md".to_owned(), BTreeSet::from([0])),
            ("roots/events/wedding.md".to_owned(), BTreeSet::from([1])),
            ("roots/events/birth.md".to_owned(), BTreeSet::from([2, 3])),
        ]);
        let roots = vec![
            event_root("wedding", "La boda", Some("otoño del año 2"), None),
            event_root("birth", "El nacimiento", Some("día 1"), None),
            event_root("storm", "La tormenta", Some("día 3 · noche"), None),
        ];
        let timeline = compose(&vocabulary()?, roots, &parts, &told, true);
        let names: Vec<_> = timeline
            .events
            .iter()
            .map(|e| e.root.name.as_str())
            .collect();
        assert_eq!(names, ["El nacimiento", "La tormenta", "La boda"]);
        let told_in: Vec<_> = timeline.events.iter().map(|e| e.told_in.clone()).collect();
        assert_eq!(told_in, [vec![2, 3], vec![0], vec![1]]);
        Ok(())
    }

    #[test]
    fn words_that_do_not_parse_use_the_arranged_order_and_unplaced_events_come_last()
    -> Result<(), EngineError> {
        let parts = four_parts();
        let told = BTreeMap::new();
        let before = event_root("a", "A", Some("día 3"), None);
        let after = event_root("b", "B", Some("día 4"), None);
        let between = event_root("c", "C", Some("hace mucho"), Some(2560));
        let loose = event_root("d", "D", None, None);
        let timeline = compose(
            &vocabulary()?,
            vec![loose, after, between, before],
            &parts,
            &told,
            true,
        );
        let found: Vec<_> = timeline
            .events
            .iter()
            .map(|e| (e.root.name.as_str(), e.placement))
            .collect();
        assert_eq!(
            found,
            [
                ("A", Placement::Words),
                ("C", Placement::Arranged),
                ("B", Placement::Words),
                ("D", Placement::Unplaced)
            ]
        );
        Ok(())
    }

    #[test]
    fn the_words_win_over_an_arranged_order_once_they_parse() -> Result<(), EngineError> {
        let roots = vec![event_root("a", "A", Some("día 3"), Some(-9))];
        let timeline = compose(&vocabulary()?, roots, &four_parts(), &BTreeMap::new(), true);
        assert_eq!(timeline.events[0].placement, Placement::Words);
        assert!(timeline.events[0].order > Some(0));
        Ok(())
    }

    #[test]
    fn a_chapter_shows_only_the_events_told_in_it() -> Result<(), EngineError> {
        let mut parts = four_parts();
        parts[0].in_scope = false;
        parts[2].in_scope = false;
        parts[3].in_scope = false;
        let told = BTreeMap::from([
            ("roots/events/a.md".to_owned(), BTreeSet::from([0, 1])),
            ("roots/events/b.md".to_owned(), BTreeSet::from([2])),
        ]);
        let roots = vec![
            event_root("a", "A", Some("día 1"), None),
            event_root("b", "B", Some("día 2"), None),
            event_root("c", "C", Some("día 3"), None),
        ];
        let timeline = compose(&vocabulary()?, roots, &parts, &told, false);
        assert_eq!(timeline.events.len(), 1);
        assert_eq!(timeline.events[0].told_in, [0]);
        assert_eq!(timeline.parts.len(), 1);
        Ok(())
    }
}

//! The Escaleta's views put together: the core's reading of the outline's text against the work's tree, the days, the
//! people who tell it and the lines.

use std::path::Path;

use vivarium_core::{
    Document, Kit, MentionNames, OutlineNode, OutlineText, StorySpan, ViewBlock, ViewWords,
    outline_text, view_blocks,
};

use super::days::{Placed, landing_check, station_days};
use super::lines::{self, LineSource};
use super::stations::{Tree, code, heading};
use super::{
    OutlineGroup, OutlineMoveCheck, OutlineNarrator, OutlineRoot, OutlineRuleView,
    OutlineRulesView, OutlineSegment, OutlineState, OutlineStation, OutlineThreadType, OutlineUnit,
    OutlineView, OutlineVoice,
};
use crate::kit::{OutlineAxis, OutlineConfig};
use crate::payload::{RootCatalogue, TypeInfo};
use crate::store::Directory;

/// What the views are read with, beyond the outline's own text.
pub(crate) struct OutlineInput<'a> {
    pub(crate) work: &'a Path,
    pub(crate) kit: &'a Kit,
    pub(crate) config: &'a OutlineConfig,
    /// What the work calls its outline.
    pub(crate) name: String,
    /// The work's title.
    pub(crate) title: String,
    pub(crate) catalogue: &'a RootCatalogue,
    pub(crate) names: &'a MentionNames,
    pub(crate) words: &'a ViewWords,
    /// The Semilla's sentence for the work, for an outline that says none.
    pub(crate) zeed_premise: Option<String>,
}

/// The word a kit with a work in installments has for what is out; where the work comes out together it is approved.
const OUT_STATE: &str = "publicado";
const APPROVED_STATE: &str = "aprobado";

/// The kit's three state words, the first as the work's release says it.
fn states(words: &[String], together: bool) -> Vec<String> {
    let said = |word: &String| match word.as_str() {
        OUT_STATE if together => APPROVED_STATE.to_owned(),
        _ => word.clone(),
    };
    words.iter().map(said).collect()
}

/// The outline's text and the tree, read once.
struct Reading {
    tree: Tree,
    blocks: Vec<ViewBlock>,
    text: OutlineText,
    stations: Vec<usize>,
    spans: Vec<Option<StorySpan>>,
}

impl Reading {
    fn of(document: &Document, input: &OutlineInput<'_>) -> Option<Self> {
        let directory = Directory::open(input.work).ok()?;
        let tree = Tree::read(input.work, &directory, input.kit);
        let known = known(&tree);
        let blocks = view_blocks(document, input.words, input.names);
        let text = outline_text(
            document,
            &blocks,
            input.words,
            input.names,
            &known,
            &input.config.rules,
        );
        let mut stations = tree.stations(input.config);
        let sections: Vec<Vec<&str>> = stations
            .iter()
            .map(|&station| section_text(document, &blocks, &text, station))
            .collect();
        let mut spans = station_days(&tree, &stations, &sections, &input.words.months);
        if input.config.axis == OutlineAxis::StoryDate && spans.iter().all(Option::is_some) {
            let mut paired: Vec<(usize, Option<StorySpan>)> =
                stations.into_iter().zip(spans).collect();
            paired.sort_by_key(|(_, span)| {
                span.as_ref()
                    .and_then(|span| vivarium_core::day_number(&span.from))
            });
            (stations, spans) = paired.into_iter().unzip();
        }
        Some(Self {
            tree,
            blocks,
            text,
            stations,
            spans,
        })
    }
}

/// What the outline's reader needs of each branch.
pub(super) fn known(tree: &Tree) -> Vec<OutlineNode> {
    tree.nodes
        .iter()
        .map(|node| OutlineNode {
            noun: node.level.noun.clone(),
            number: node.number,
            by_siblings: node.level.numbering.mode == vivarium_core::NumberingMode::Siblings,
            title: node.title.clone(),
            parent: node.parent,
        })
        .collect()
}

/// The paragraphs of the outline's section about a station, in order, as the author wrote them (the bold of «**Cuándo.**»
/// is what marks that line): what its days are read from.
fn section_text<'a>(
    document: &'a Document,
    blocks: &[ViewBlock],
    text: &OutlineText,
    station: usize,
) -> Vec<&'a str> {
    blocks
        .iter()
        .zip(&text.section_of)
        .filter(|(block, section)| {
            **section == Some(station) && block.shape == vivarium_core::Shape::Paragraph
        })
        .filter_map(|(block, _)| document.blocks().get(block.index))
        .map(|block| document.text_of(block))
        .collect()
}

/// The Escaleta's views, and the blocks they leave as notes, by index. None when the work's folder cannot be read.
pub(crate) fn read(
    document: &Document,
    input: &OutlineInput<'_>,
) -> Option<(OutlineView, Vec<usize>)> {
    let reading = Reading::of(document, input)?;
    let people = People::of(&reading, input);
    let units: Vec<Vec<usize>> = reading
        .stations
        .iter()
        .map(|&station| reading.tree.within(station, |at| reading.tree.unit[at]))
        .collect();
    let unit_roots = |unit: usize| -> Vec<String> {
        line_of(&reading, unit)
            .map(|line| line.lead_roots.iter().chain(&line.roots).cloned().collect())
            .unwrap_or_default()
    };
    let (lines, marks) = lines::read(&LineSource {
        catalogue: input.catalogue,
        config: input.config,
        names: input.names,
        blocks: &reading.blocks,
        section_of: &reading.text.section_of,
        kept: &reading.text.kept,
        turns: &reading.text.turns,
        threads: &reading.text.threads,
        summaries: &|station| summary_of(&reading, station),
        tree: &reading.tree,
        stations: &reading.stations,
        units: &units,
        unit_roots: &unit_roots,
    });
    let ctx = Ctx {
        reading: &reading,
        input,
        people: &people,
        lines: &lines,
    };
    let stations: Vec<OutlineStation> = reading
        .stations
        .iter()
        .zip(units)
        .zip(marks)
        .enumerate()
        .map(|(at, ((&station, units), marks))| station_view(&ctx, at, station, &units, marks))
        .collect();
    let view = view(&reading, input, people.legend, stations, lines);
    Some((view, reading.text.notes.clone()))
}

/// What a move would do to the chronology, read before it is made. None when the branch is not in the tree.
pub(crate) fn move_check(
    document: &Document,
    input: &OutlineInput<'_>,
    branch: &str,
    landing: Option<(Option<usize>, usize)>,
) -> Option<OutlineMoveCheck> {
    let reading = Reading::of(document, input)?;
    let moved = reading
        .tree
        .nodes
        .iter()
        .position(|node| node.id == branch)?;
    let (parent, position) = landing.unwrap_or_else(|| here_now(&reading.tree, moved));
    Some(landing_check(
        &reading.tree,
        &reading.stations,
        &reading.spans,
        &input.words.months,
        moved,
        &Placed { parent, position },
    ))
}

/// Where a branch stands now: what holds it and its place among the others there.
fn here_now(tree: &Tree, moved: usize) -> (Option<usize>, usize) {
    let parent = tree.nodes[moved].parent;
    let position = (0..moved)
        .filter(|&at| tree.nodes[at].parent == parent)
        .count();
    (parent, position)
}

/// The outline's line about a unit, when a lead names it.
fn line_of(reading: &Reading, unit: usize) -> Option<&vivarium_core::BranchLine> {
    reading.text.lines.iter().find(|line| line.target == unit)
}

/// Who tells the work: the legend's narrators (who tell its groups and units) and the eves' (all in the next tone).
struct People {
    legend: Vec<OutlineNarrator>,
    secondary: u8,
}

impl People {
    fn of(reading: &Reading, input: &OutlineInput<'_>) -> Self {
        let mut legend: Vec<OutlineNarrator> = Vec::new();
        for (at, node) in reading.tree.nodes.iter().enumerate() {
            if Some(&node.level.id) == input.config.eve.as_ref() {
                continue;
            }
            let Some(root) = reading.tree.narrators.own(at) else {
                continue;
            };
            if legend.iter().any(|known| known.root == root) {
                continue;
            }
            legend.push(OutlineNarrator {
                root: root.to_owned(),
                name: name_of(input.catalogue, root),
                tone: u8::try_from(legend.len() % 4 + 1).unwrap_or(1),
            });
        }
        let secondary = u8::try_from(legend.len() % 4 + 1).unwrap_or(1);
        Self { legend, secondary }
    }

    /// The tone of someone a line names: hers in the legend, else the one of who is not there.
    fn tone_of(&self, name: &str) -> u8 {
        self.legend
            .iter()
            .find(|known| known.name == name)
            .map_or(self.secondary, |known| known.tone)
    }

    /// The name and tone of who tells a branch.
    fn of_root(&self, root: &str, catalogue: &RootCatalogue) -> (String, u8) {
        self.legend
            .iter()
            .find(|known| known.root == root)
            .map_or_else(
                || (name_of(catalogue, root), self.secondary),
                |known| (known.name.clone(), known.tone),
            )
    }
}

fn name_of(catalogue: &RootCatalogue, root: &str) -> String {
    catalogue
        .roots
        .iter()
        .find(|known| known.id == root)
        .map_or_else(|| root.to_owned(), |known| known.name.clone())
}

/// What every station and unit is read with.
struct Ctx<'a> {
    reading: &'a Reading,
    input: &'a OutlineInput<'a>,
    people: &'a People,
    lines: &'a [super::OutlineLine],
}

/// One station with what stands under it.
fn station_view(
    ctx: &Ctx<'_>,
    at: usize,
    station: usize,
    units: &[usize],
    marks: Vec<super::OutlineMark>,
) -> OutlineStation {
    let tree = &ctx.reading.tree;
    let node = &tree.nodes[station];
    let group_ids = ctx
        .input
        .config
        .groups
        .as_ref()
        .map_or_else(Vec::new, |groups| {
            tree.within(station, |inner| &tree.nodes[inner].level.id == groups)
        });
    let eve = ctx.input.config.eve.as_ref().and_then(|eve| {
        units
            .iter()
            .copied()
            .find(|&unit| &tree.nodes[unit].level.id == eve)
    });
    let span = ctx.reading.spans[at].as_ref();
    OutlineStation {
        id: node.id.clone(),
        number: node.number_text(),
        name: node.title.clone().unwrap_or_else(|| node.label.clone()),
        heading: heading(node),
        state: tree.station_state(units),
        from: span.map(|span| span.from.clone()),
        to: span
            .filter(|span| span.to != span.from)
            .map(|span| span.to.clone()),
        groups: group_ids
            .iter()
            .map(|&group| group_view(ctx, group))
            .collect(),
        has_eve: eve.is_some(),
        eve_narrator: eve.and_then(|eve| eve_narrator(ctx, eve)),
        units: units
            .iter()
            .map(|&unit| unit_view(ctx, unit, &group_ids, eve == Some(unit)))
            .collect(),
        summary: summary_of(ctx.reading, station),
        marks,
    }
}

fn group_view(ctx: &Ctx<'_>, group: usize) -> OutlineGroup {
    let node = &ctx.reading.tree.nodes[group];
    let told = ctx
        .reading
        .tree
        .narrator(group)
        .map(|root| ctx.people.of_root(root, ctx.input.catalogue));
    OutlineGroup {
        id: node.id.clone(),
        number: node.number_text(),
        label: node.label.clone(),
        narrator: told.as_ref().map(|(name, _)| name.clone()),
        tone: told.map(|(_, tone)| tone),
    }
}

/// Who tells an eve: its own point of view, else the root its line's lead names («Víspera (Marta)»), else its title.
fn eve_narrator(ctx: &Ctx<'_>, eve: usize) -> Option<String> {
    let reading = ctx.reading;
    if let Some(name) = told_by(reading, eve) {
        return Some(name.to_owned());
    }
    if let Some(root) = reading.tree.narrators.own(eve) {
        return Some(name_of(ctx.input.catalogue, root));
    }
    if let Some(root) = line_of(reading, eve).and_then(|line| line.lead_roots.first()) {
        return Some(name_of(ctx.input.catalogue, root));
    }
    reading.tree.nodes[eve].title.clone()
}

/// What the outline says a station tells.
fn summary_of(reading: &Reading, station: usize) -> String {
    reading
        .text
        .summaries
        .iter()
        .find(|summary| summary.target == station)
        .and_then(|summary| reading.blocks.get(summary.index))
        .map_or_else(String::new, |block| block.text.clone())
}

/// The name the line of a unit gives in brackets for who tells it, when it does.
fn told_by(reading: &Reading, unit: usize) -> Option<&str> {
    line_of(reading, unit).and_then(|line| vivarium_core::lead_narrator(&line.lead))
}

/// How a unit is named and who tells it.
struct Naming {
    code: String,
    title: String,
    card: String,
    told: Option<(String, u8)>,
}

fn naming(ctx: &Ctx<'_>, unit: usize, group: Option<usize>, eve: bool) -> Naming {
    let tree = &ctx.reading.tree;
    let node = &tree.nodes[unit];
    if eve {
        let told = eve_narrator(ctx, unit).map(|name| (name, ctx.people.secondary));
        let title = told.as_ref().map_or_else(
            || node.level.label.clone(),
            |(name, _)| format!("{} · {name}", node.level.label),
        );
        return Naming {
            code: node.level.label.clone(),
            card: title.clone(),
            title,
            told,
        };
    }
    let code = code(tree, unit, group);
    let told = match told_by(ctx.reading, unit) {
        Some(name) => Some((name.to_owned(), ctx.people.tone_of(name))),
        None => tree
            .narrator(unit)
            .map(|root| ctx.people.of_root(root, ctx.input.catalogue)),
    };
    Naming {
        title: code.clone(),
        code,
        card: node.label.clone(),
        told,
    }
}

fn unit_view(ctx: &Ctx<'_>, unit: usize, groups: &[usize], eve: bool) -> OutlineUnit {
    let tree = &ctx.reading.tree;
    let node = &tree.nodes[unit];
    let group = groups.iter().position(|&group| tree.inside(unit, group));
    let naming = naming(ctx, unit, group.map(|at| groups[at]), eve);
    let line = line_of(ctx.reading, unit);
    let named: Vec<String> = line
        .map(|line| dedup(&[line.lead_roots.clone(), line.roots.clone()].concat()))
        .unwrap_or_default();
    let state = tree.state(unit);
    OutlineUnit {
        id: node.id.clone(),
        eve,
        group: group.and_then(|at| u32::try_from(at).ok()),
        code: naming.code,
        title: naming.title,
        card: naming.card,
        state,
        published_on: node
            .published_on
            .clone()
            .filter(|_| state == OutlineState::Published),
        planned: node
            .planned
            .clone()
            .filter(|_| state != OutlineState::Published),
        narrator: naming.told.as_ref().map(|(name, _)| name.clone()),
        tone: naming.told.map(|(_, tone)| tone),
        line: line
            .map(|line| line.body.iter().cloned().map(crate::rich::run).collect())
            .unwrap_or_default(),
        line_block: line
            .and_then(|line| ctx.reading.blocks.get(line.index))
            .map(|block| block.id.clone()),
        lines: lines_named(ctx.lines, &named),
        roots: roots(ctx, named),
        current: tree.resume == Some(unit),
        movable: crate::tree::movable(&tree.nodes, unit),
        reading_minutes: tree.bodies[unit]
            .as_deref()
            .filter(|body| !body.trim().is_empty())
            .map(|body| crate::engine::reading_minutes(&Document::parse(body.to_owned()))),
    }
}

fn roots(ctx: &Ctx<'_>, named: Vec<String>) -> Vec<OutlineRoot> {
    named
        .into_iter()
        .map(|id| OutlineRoot {
            name: name_of(ctx.input.catalogue, &id),
            id,
        })
        .collect()
}

/// The lines of the view a unit's line names, by their place.
fn lines_named(lines: &[super::OutlineLine], named: &[String]) -> Vec<u32> {
    lines
        .iter()
        .enumerate()
        .filter(|(_, drawn)| named.contains(&drawn.root))
        .filter_map(|(at, _)| u32::try_from(at).ok())
        .collect()
}

fn dedup(roots: &[String]) -> Vec<String> {
    let mut kept: Vec<String> = Vec::new();
    for root in roots {
        if !kept.contains(root) {
            kept.push(root.clone());
        }
    }
    kept
}

/// How many of the stations' units `keep` keeps.
fn count(stations: &[OutlineStation], keep: impl Fn(&OutlineUnit) -> bool) -> u32 {
    let total: usize = stations
        .iter()
        .map(|station| station.units.iter().filter(|unit| keep(unit)).count())
        .sum();
    u32::try_from(total).unwrap_or(u32::MAX)
}

/// The whole view, once its stations are read.
fn view(
    reading: &Reading,
    input: &OutlineInput<'_>,
    narrators: Vec<OutlineNarrator>,
    stations: Vec<OutlineStation>,
    lines: Vec<super::OutlineLine>,
) -> OutlineView {
    let kit_type = |id: &str| input.kit.node_type(id).map(TypeInfo::from);
    let (premise, premise_block) = premise(reading, input);
    OutlineView {
        people: present(input.catalogue),
        thread_type: thread_type(input),
        mark_words: input.words.outline.marks.clone(),
        name: input.name.clone(),
        help: input.config.help.clone(),
        title: input.title.clone(),
        premise,
        premise_block,
        station_type: kit_type(&input.config.stations)
            .unwrap_or_else(|| generic(&input.config.stations)),
        group_type: input.config.groups.as_deref().and_then(kit_type),
        eve_type: input.config.eve.as_deref().and_then(kit_type),
        unit_type: kit_type(&input.config.unit).unwrap_or_else(|| generic(&input.config.unit)),
        eve_hint: input.config.eve_hint.clone(),
        axis_hint: input.config.axis_hint.clone(),
        lines_label: input.config.lines.clone(),
        states: states(&input.config.states, reading.tree.together),
        kept_label: input
            .words
            .kept_for_end
            .first()
            .map(|phrase| capitalized(phrase))
            .unwrap_or_default(),
        narrators,
        here: here(reading, &stations),
        groups: u32::try_from(
            stations
                .iter()
                .map(|station| station.groups.len())
                .sum::<usize>(),
        )
        .unwrap_or(u32::MAX),
        units: count(&stations, |_| true),
        published: count(&stations, |unit| unit.state == OutlineState::Published),
        from: stations.first().and_then(|station| station.from.clone()),
        to: stations
            .last()
            .and_then(|station| station.to.clone().or_else(|| station.from.clone())),
        rules: rules(reading),
        stations,
        lines,
    }
}

/// The roots that are present in scenes, by name.
fn present(catalogue: &RootCatalogue) -> Vec<OutlineVoice> {
    let kinds: Vec<&str> = catalogue
        .types
        .iter()
        .filter(|kind| kind.scene_role.as_deref() == Some("present"))
        .map(|kind| kind.id.as_str())
        .collect();
    catalogue
        .roots
        .iter()
        .filter(|root| !root.malformed && !root.deprecated)
        .filter(|root| kinds.contains(&root.type_id.as_str()))
        .map(|root| OutlineVoice {
            root: root.id.clone(),
            name: root.name.clone(),
        })
        .collect()
}

fn thread_type(input: &OutlineInput<'_>) -> Option<OutlineThreadType> {
    let id = input.config.line_types.first()?;
    let kind = input.catalogue.types.iter().find(|kind| &kind.id == id)?;
    Some(OutlineThreadType {
        id: kind.id.clone(),
        label: kind.label.clone(),
    })
}

fn generic(id: &str) -> TypeInfo {
    TypeInfo::from(&vivarium_core::NodeType::generic(id))
}

fn capitalized(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

/// The station the author is writing: the one that holds where she resumes, else the first not yet published.
fn here(reading: &Reading, stations: &[OutlineStation]) -> Option<u32> {
    let resumed = reading
        .tree
        .resume
        .and_then(|unit| reading.tree.station_of(unit, &reading.stations));
    resumed
        .or_else(|| {
            stations
                .iter()
                .position(|station| station.state != OutlineState::Published)
        })
        .and_then(|at| u32::try_from(at).ok())
}

/// The work in one sentence: the outline's, else the Semilla's, cut where it names a root.
fn premise(reading: &Reading, input: &OutlineInput<'_>) -> (Vec<OutlineSegment>, Option<String>) {
    if let Some(premise) = &reading.text.premise {
        let block = reading
            .blocks
            .get(premise.index)
            .map(|block| block.id.clone());
        return (segments(&premise.runs, input.names), block);
    }
    let runs: Vec<vivarium_core::Run> = input
        .zeed_premise
        .iter()
        .map(|text| vivarium_core::Run::plain(text))
        .collect();
    (segments(&runs, input.names), None)
}

/// Runs cut where they name a root, each piece with its marks.
fn segments(runs: &[vivarium_core::Run], names: &MentionNames) -> Vec<OutlineSegment> {
    let text: String = runs.iter().map(|run| run.text.as_str()).collect();
    let hits = names.appearances(&text);
    let mut cuts: Vec<usize> = hits
        .iter()
        .flat_map(|hit| [hit.range.start, hit.range.end])
        .collect();
    let mut at = 0;
    for run in runs {
        cuts.push(at);
        at += run.text.len();
    }
    cuts.push(at);
    cuts.sort_unstable();
    cuts.dedup();
    cuts.windows(2)
        .filter_map(|pair| {
            let (start, end) = (pair[0], pair[1]);
            let run = run_at(runs, start)?;
            let root = hits
                .iter()
                .find(|hit| hit.range.start <= start && end <= hit.range.end)
                .map(|hit| hit.root.to_owned());
            Some(OutlineSegment {
                text: text.get(start..end)?.to_owned(),
                italic: run.italic,
                bold: run.bold,
                root,
            })
        })
        .collect()
}

fn run_at(runs: &[vivarium_core::Run], offset: usize) -> Option<&vivarium_core::Run> {
    let mut at = 0;
    runs.iter().find(|run| {
        let inside = offset >= at && offset < at + run.text.len();
        at += run.text.len();
        inside
    })
}

/// The outline's reading rules, with the blocks the editor names them by.
fn rules(reading: &Reading) -> Option<OutlineRulesView> {
    let rules = reading.text.rules.as_ref()?;
    Some(OutlineRulesView {
        title: rules.title.clone(),
        rules: rules
            .items
            .iter()
            .filter_map(|rule| {
                Some(OutlineRuleView {
                    block_id: reading.blocks.get(rule.index)?.id.clone(),
                    title: rule.lead.clone(),
                    body: rule.body.iter().cloned().map(crate::rich::run).collect(),
                })
            })
            .collect(),
    })
}

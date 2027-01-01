//! The Escaleta as its views draw it (P19, DocEscaleta and DocEscaletaTablero): the work in one sentence, the outline's
//! own reading rules, the sections whose heading names a branch of the work, the lines whose bold lead names a branch
//! («**8 (II).** …», «**Víspera (Marta).** …»), and what the text keeps for the end. The tree says the rest; whatever is
//! none of these is a note.

use std::collections::BTreeSet;

use super::forms::{self, fold, sentence_end};
use super::{Shape, ViewBlock, ViewWords};
use crate::documents::outline::{OutlineNode, outline_links};
use crate::language::mentions::MentionNames;
use crate::text::document::Document;
use crate::text::inline::Run;
use crate::text::rich::Node;

/// What the Escaleta's views read in its text.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OutlineText {
    /// The work in one sentence: the first plain paragraph before any section.
    pub premise: Option<OutlinePremise>,
    /// The outline's own reading rules, under their heading.
    pub rules: Option<OutlineRules>,
    /// For each block, the branch whose section it stands in: the branch its heading names.
    pub section_of: Vec<Option<usize>>,
    /// The lines whose bold lead names a branch, in the order of the text.
    pub lines: Vec<BranchLine>,
    /// What the text keeps for the end, sentence by sentence.
    pub kept: Vec<KeptLine>,
    /// The turning points the reading rules name, in the order of the text.
    pub turns: Vec<TurningLine>,
    /// What each station's section says first about it, before any line: the paragraph with no name in bold.
    pub summaries: Vec<OutlineSummary>,
    /// The «Cuándo.» paragraph of each station's section.
    pub whens: Vec<OutlineSummary>,
    /// The threads the author placed herself, listed under their heading.
    pub threads: Vec<ThreadEntry>,
    /// The blocks that are none of these, by index, in order.
    pub notes: Vec<usize>,
}

/// A paragraph of a station's section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutlineSummary {
    /// The station, by its place in `nodes`.
    pub target: usize,
    /// The paragraph.
    pub index: usize,
}

/// A thread the author placed: «- **La campana.** Episodio 2: asoma · Episodio 4: momento clave.»
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThreadEntry {
    /// The list it is in.
    pub index: usize,
    /// Its name in bold, without the point.
    pub name: String,
    /// Where it is, and how much.
    pub marks: Vec<ThreadMark>,
}

/// One station of a thread.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThreadMark {
    /// The station, by its place in `nodes`.
    pub target: usize,
    /// 1 it shows, 2 it weighs, 3 a key moment.
    pub strength: u8,
}

/// The work in one sentence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutlinePremise {
    /// The paragraph it comes from.
    pub index: usize,
    /// Its first sentence, with its marks.
    pub runs: Vec<Run>,
}

/// The outline's reading rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutlineRules {
    /// The heading they stand under.
    pub heading: usize,
    /// The heading's words.
    pub title: String,
    /// One per list item or paragraph under it.
    pub items: Vec<OutlineRule>,
}

/// One reading rule: its lead in bold, when it has one, and what follows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutlineRule {
    /// The block it is in: a paragraph, or the list that holds it.
    pub index: usize,
    /// Its name in bold.
    pub lead: Option<String>,
    /// What follows the name.
    pub body: Vec<Run>,
}

/// A paragraph or a list item whose bold lead names a branch: the branch's line in the views.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BranchLine {
    /// The block it is in: a paragraph, or the list that holds it.
    pub index: usize,
    /// The branch the lead names, by its place in `nodes`.
    pub target: usize,
    /// The lead, as written.
    pub lead: String,
    /// The first sentence after the lead.
    pub body: Vec<Run>,
    /// The roots the lead names, in order.
    pub lead_roots: Vec<String>,
    /// The roots the first sentence names, in order.
    pub roots: Vec<String>,
}

/// A sentence that keeps something for the end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptLine {
    /// The block it is in.
    pub index: usize,
    /// What is kept.
    pub text: String,
    /// The roots it names.
    pub roots: Vec<String>,
}

/// A sentence of a reading rule that names a turning point of a line, at a part of the work: «**La marea.** Punto de giro
/// en 8 (II): la red no sale entera ni una vez.»
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TurningLine {
    /// The block the rule is in.
    pub index: usize,
    /// The branch the sentence names, by its place in `nodes`.
    pub target: usize,
    /// The roots the line is about: those the rule's lead names, or else those the sentence names.
    pub roots: Vec<String>,
    /// The sentence, without its final point.
    pub text: String,
}

/// A paragraph of the text as the outline reads it: a whole paragraph block, or the first paragraph of a list item.
struct Piece {
    index: usize,
    lead: Option<String>,
    body: Vec<Run>,
}

/// Reads the Escaleta's text against the work's tree: `nodes` are the branches as the outline's reader knows them, and
/// `rules` the words the heading of the reading rules opens with («Cómo leerla»).
#[must_use]
pub fn outline_text(
    document: &Document,
    blocks: &[ViewBlock],
    words: &ViewWords,
    names: &MentionNames,
    nodes: &[OutlineNode],
    rules: &[String],
) -> OutlineText {
    let section_of = sections(blocks, nodes);
    let mut used = BTreeSet::new();
    let rules = rules_of(document, blocks, words, rules, &mut used);
    let turns = turns_of(rules.as_ref(), words, names, nodes);
    let premise = premise(blocks).inspect(|premise| {
        used.insert(premise.index);
    });
    let threads = threads_of(document, blocks, words, nodes, &mut used);
    let (summaries, whens) = station_paragraphs(document, blocks, &section_of, words, &mut used);
    let mut lines = Vec::new();
    let mut kept = Vec::new();
    for (index, block) in blocks.iter().enumerate() {
        let pieces = pieces(document, block, words);
        let mut named = 0;
        for piece in &pieces {
            if let Some(line) = line_of(piece, section_of[index], names, nodes) {
                lines.push(line);
                named += 1;
            }
            kept.extend(kept_of(piece, words, names));
        }
        if !pieces.is_empty() && named == pieces.len() {
            used.insert(index);
        }
    }
    // The mark of a block the views draw goes with it: alone, it is no note.
    let marks: Vec<usize> = used
        .iter()
        .flat_map(|&at| document.marks_over(at))
        .collect();
    used.extend(marks);
    OutlineText {
        premise,
        rules,
        section_of,
        lines,
        kept,
        turns,
        summaries,
        whens,
        threads,
        notes: notes_of(blocks, &used, nodes),
    }
}

/// What the views leave as notes. A heading with nothing under it that names a branch is not one: the views show that
/// branch.
fn notes_of(blocks: &[ViewBlock], used: &BTreeSet<usize>, nodes: &[OutlineNode]) -> Vec<usize> {
    let bare_branch = |index: usize| {
        blocks.iter().any(|block| {
            block.index == index
                && matches!(block.shape, Shape::Heading(_))
                && named_by_heading(&block.text, nodes).is_some()
        }) && !blocks.iter().any(|block| block.section == Some(index))
    };
    let mut notes = super::notes_of(blocks, used);
    notes.retain(|&index| !bare_branch(index));
    notes
}

/// The paragraphs of a station's section that say something about the station: its «Cuándo.», and the first paragraph
/// with no name in bold before any other thing.
fn station_paragraphs(
    document: &Document,
    blocks: &[ViewBlock],
    section_of: &[Option<usize>],
    words: &ViewWords,
    used: &mut BTreeSet<usize>,
) -> (Vec<OutlineSummary>, Vec<OutlineSummary>) {
    let mut summaries = Vec::new();
    let mut whens = Vec::new();
    let mut open: Option<usize> = None;
    for (at, block) in blocks.iter().enumerate() {
        if matches!(block.shape, Shape::Heading(_)) {
            open = section_of[at];
            continue;
        }
        let Some(target) = open.filter(|target| section_of[at] == Some(*target)) else {
            continue;
        };
        let found = document.blocks().get(block.index);
        // A line that marks the block under it says nothing of the station.
        if found.is_some_and(|found| document.mark_line(found).is_some()) {
            continue;
        }
        let source = found.map_or("", |found| document.text_of(found));
        let when = crate::story::when_day::when_line(source, words.outline.when_word());
        if block.shape == Shape::Paragraph && when.is_some() {
            used.insert(block.index);
            whens.push(OutlineSummary {
                target,
                index: block.index,
            });
        } else if block.shape == Shape::Paragraph && block.lead.is_none() && block.mark.is_none() {
            used.insert(block.index);
            summaries.push(OutlineSummary {
                target,
                index: block.index,
            });
            open = None;
        } else {
            open = None;
        }
    }
    (summaries, whens)
}

/// The threads listed under the heading that opens with one of the kit's words.
fn threads_of(
    document: &Document,
    blocks: &[ViewBlock],
    words: &ViewWords,
    nodes: &[OutlineNode],
    used: &mut BTreeSet<usize>,
) -> Vec<ThreadEntry> {
    let Some((heading, level)) = thread_heading(blocks, words) else {
        return Vec::new();
    };
    used.insert(heading);
    let mut entries = Vec::new();
    for block in &blocks[heading + 1..] {
        if matches!(block.shape, Shape::Heading(next) if next <= level) {
            break;
        }
        let found: Vec<ThreadEntry> = pieces(document, block, words)
            .into_iter()
            .filter_map(|piece| thread_of(&piece, words, nodes))
            .collect();
        if !found.is_empty() {
            used.insert(block.index);
        }
        entries.extend(found);
    }
    entries
}

/// The heading the threads are listed under, with its level.
pub(super) fn thread_heading(blocks: &[ViewBlock], words: &ViewWords) -> Option<(usize, u8)> {
    blocks.iter().find_map(|block| match block.shape {
        Shape::Heading(level)
            if words
                .outline
                .threads
                .iter()
                .any(|word| !word.is_empty() && fold(&block.text) == fold(word)) =>
        {
            Some((block.index, level))
        }
        _ => None,
    })
}

fn thread_of(piece: &Piece, words: &ViewWords, nodes: &[OutlineNode]) -> Option<ThreadEntry> {
    let name = piece.lead.as_deref()?.trim_end_matches(['.', ':']).trim();
    let body: String = piece.body.iter().map(|run| run.text.as_str()).collect();
    let marks = body
        .split('·')
        .filter_map(|said| thread_mark(said, words, nodes))
        .collect();
    (!name.is_empty()).then(|| ThreadEntry {
        index: piece.index,
        name: name.to_owned(),
        marks,
    })
}

/// «Episodio 2: asoma».
fn thread_mark(said: &str, words: &ViewWords, nodes: &[OutlineNode]) -> Option<ThreadMark> {
    let (place, how) = said.rsplit_once(':')?;
    let how = fold(how.trim().trim_end_matches('.'));
    let strength = words
        .outline
        .marks
        .iter()
        .position(|word| fold(word) == how)?;
    let target = outline_links(place, nodes).first()?.target;
    Some(ThreadMark {
        target,
        strength: u8::try_from(strength + 1).ok()?,
    })
}

/// Who a line's lead says tells it: «**8 (I) (Nora).**» and «**Víspera (Marta).**». The brackets that hold a part's
/// number («7 (II)», «10 (I y II)») say nobody.
#[must_use]
pub fn lead_narrator(lead: &str) -> Option<&str> {
    let text = lead.trim().trim_end_matches(['.', ':']).trim_end();
    let inside = text.strip_suffix(')')?;
    let (before, name) = inside.rsplit_once('(')?;
    let numeral = name
        .split_whitespace()
        .all(|word| word == "y" || word.chars().all(|c| "IVXLC0123456789".contains(c)));
    (!numeral && !before.trim().is_empty() && before.ends_with(' ')).then(|| name.trim())
}

/// The branch each block's section stands for, for the outline's text alone: what the Cronología and the plan's items
/// read the outline with. A block outside every section has none.
#[must_use]
pub fn outline_sections(blocks: &[ViewBlock], nodes: &[OutlineNode]) -> Vec<Option<usize>> {
    sections(blocks, nodes)
}

/// The branch each block's section stands for: a heading that names a branch opens its section, and the next heading
/// of the same level or above closes it.
fn sections(blocks: &[ViewBlock], nodes: &[OutlineNode]) -> Vec<Option<usize>> {
    let mut current: Option<(u8, usize)> = None;
    blocks
        .iter()
        .map(|block| {
            if let Shape::Heading(level) = block.shape {
                if current.is_some_and(|(open, _)| level <= open) {
                    current = None;
                }
                if let Some(target) = named_by_heading(&block.text, nodes) {
                    current = Some((level, target));
                }
            }
            current.map(|(_, target)| target)
        })
        .collect()
}

/// The branch a heading is about: the one it names at its start, or else the only one it names anywhere («Escaleta del
/// episodio 4: la carta perdida»). A heading that names two branches is about neither.
fn named_by_heading(text: &str, nodes: &[OutlineNode]) -> Option<usize> {
    named_at_start(text, nodes).or_else(|| {
        let links = outline_links(text, nodes);
        let first = links.first()?.target;
        links
            .iter()
            .all(|link| link.target == first)
            .then_some(first)
    })
}

/// The branch a text names at its very start.
fn named_at_start(text: &str, nodes: &[OutlineNode]) -> Option<usize> {
    outline_links(text, nodes)
        .first()
        .filter(|link| link.start == 0)
        .map(|link| link.target)
}

/// The paragraphs a block holds for the outline: itself, or the first paragraph of each item of a list.
fn pieces(document: &Document, block: &ViewBlock, words: &ViewWords) -> Vec<Piece> {
    match block.shape {
        Shape::Paragraph => vec![Piece {
            index: block.index,
            lead: block.lead.clone(),
            body: block.body.clone(),
        }],
        Shape::Other => list_items(document, block.index)
            .into_iter()
            .map(|runs| {
                let (lead, body) = match forms::split_lead(&runs) {
                    Some((lead, body)) => (forms::read_lead(&lead, words).0, body),
                    None => (None, runs),
                };
                Piece {
                    index: block.index,
                    lead,
                    body,
                }
            })
            .collect(),
        Shape::Heading(_) => Vec::new(),
    }
}

/// The runs of the first paragraph of each item, when the block is a list.
fn list_items(document: &Document, index: usize) -> Vec<Vec<Run>> {
    let Some(Node::List(list)) = document
        .blocks()
        .get(index)
        .and_then(|block| document.rich_of(block))
    else {
        return Vec::new();
    };
    list.items
        .iter()
        .filter_map(|item| match item.content.first() {
            Some(Node::Paragraph(text)) => Some(text.runs.clone()),
            _ => None,
        })
        .collect()
}

/// The work in one sentence: the first paragraph with no lead and no marker that stands before any section.
fn premise(blocks: &[ViewBlock]) -> Option<OutlinePremise> {
    for block in blocks {
        match block.shape {
            Shape::Heading(level) if level >= 2 => return None,
            Shape::Paragraph
                if block.lead.is_none()
                    && block.mark.is_none()
                    && !block.text.trim().is_empty() =>
            {
                return Some(OutlinePremise {
                    index: block.index,
                    runs: first_sentence(&block.body),
                });
            }
            _ => {}
        }
    }
    None
}

/// The reading rules: the items under the heading that opens with one of `rules`.
fn rules_of(
    document: &Document,
    blocks: &[ViewBlock],
    words: &ViewWords,
    rules: &[String],
    used: &mut BTreeSet<usize>,
) -> Option<OutlineRules> {
    let folded: Vec<String> = rules.iter().map(|rule| fold(rule)).collect();
    let (heading, level) = blocks.iter().find_map(|block| match block.shape {
        Shape::Heading(level)
            if folded
                .iter()
                .any(|rule| !rule.is_empty() && fold(&block.text).starts_with(rule.as_str())) =>
        {
            Some((block.index, level))
        }
        _ => None,
    })?;
    let mut items = Vec::new();
    used.insert(heading);
    for block in &blocks[heading + 1..] {
        if matches!(block.shape, Shape::Heading(next) if next <= level) {
            break;
        }
        let pieces = pieces(document, block, words);
        if pieces.is_empty() {
            continue;
        }
        used.insert(block.index);
        items.extend(pieces.into_iter().map(|piece| OutlineRule {
            index: piece.index,
            lead: piece.lead,
            body: piece.body,
        }));
    }
    Some(OutlineRules {
        heading,
        title: blocks[heading].text.clone(),
        items,
    })
}

/// The line a piece gives the branch its lead names: by a number («8 (II)», «Capítulo 4»), by a title, or, for a
/// branch its type does not number («Víspera»), by its type's noun inside the section's branch.
fn line_of(
    piece: &Piece,
    section: Option<usize>,
    names: &MentionNames,
    nodes: &[OutlineNode],
) -> Option<BranchLine> {
    let lead = piece.lead.as_deref()?;
    let target = named_at_start(lead, nodes)
        .or_else(|| unnumbered(lead, section?, nodes))
        .or_else(|| titled(lead, section?, nodes))?;
    let body = first_sentence(&piece.body);
    let text: String = body.iter().map(|run| run.text.as_str()).collect();
    Some(BranchLine {
        index: piece.index,
        target,
        lead: lead.to_owned(),
        roots: forms::mentions(&text, names),
        lead_roots: forms::mentions(lead, names),
        body,
    })
}

/// The one branch inside `section` whose type does not number it and whose noun the lead opens with.
fn unnumbered(lead: &str, section: usize, nodes: &[OutlineNode]) -> Option<usize> {
    let first = fold(lead.split(|c: char| !c.is_alphanumeric()).next()?);
    let found: Vec<usize> = (0..nodes.len())
        .filter(|&index| {
            let node = &nodes[index];
            node.number.is_none()
                && !node.noun.is_empty()
                && fold(&node.noun) == first
                && inside(nodes, index, section)
        })
        .collect();
    match found.as_slice() {
        [only] => Some(*only),
        _ => None,
    }
}

/// The one branch inside `section` whose whole title the lead is: a title of one word names its line too.
fn titled(lead: &str, section: usize, nodes: &[OutlineNode]) -> Option<usize> {
    let said = fold(lead.trim().trim_end_matches(['.', ':']));
    let found: Vec<usize> = (0..nodes.len())
        .filter(|&index| {
            let title = nodes[index].title.as_deref();
            title.is_some_and(|title| fold(title) == said) && inside(nodes, index, section)
        })
        .collect();
    match found.as_slice() {
        [only] => Some(*only),
        _ => None,
    }
}

/// Whether `index` sits inside `ancestor`.
fn inside(nodes: &[OutlineNode], index: usize, ancestor: usize) -> bool {
    let mut at = nodes[index].parent;
    while let Some(parent) = at {
        if parent == ancestor {
            return true;
        }
        at = nodes[parent].parent;
    }
    false
}

/// What a piece keeps for the end, with the roots it names.
fn kept_of(piece: &Piece, words: &ViewWords, names: &MentionNames) -> Option<KeptLine> {
    let body: String = piece.body.iter().map(|run| run.text.as_str()).collect();
    let text = forms::kept(piece.lead.as_deref(), &body, words)?;
    Some(KeptLine {
        index: piece.index,
        roots: forms::mentions(&text, names),
        text,
    })
}

/// The runs up to the end of their first sentence.
fn first_sentence(runs: &[Run]) -> Vec<Run> {
    let text: String = runs.iter().map(|run| run.text.as_str()).collect();
    let end = sentence_end(&text, 0);
    let mut kept = forms::cut(runs, &(end..text.len()));
    if let Some(last) = kept.last_mut() {
        let trimmed = last.text.trim_end().len();
        last.text.truncate(trimmed);
    }
    kept.retain(|run| !run.text.is_empty());
    kept
}

/// The turning points the reading rules name: a sentence of a rule that holds a word of the kit («giro») and names a
/// part of the work.
fn turns_of(
    rules: Option<&OutlineRules>,
    words: &ViewWords,
    names: &MentionNames,
    nodes: &[OutlineNode],
) -> Vec<TurningLine> {
    let keys: Vec<String> = words
        .outline
        .turning
        .iter()
        .map(|key| fold(key))
        .filter(|key| !key.is_empty())
        .collect();
    let said = |text: &str| keys.iter().any(|key| fold(text).contains(key.as_str()));
    let mut turns = Vec::new();
    for rule in rules.map_or(&[][..], |rules| rules.items.as_slice()) {
        let body: String = rule.body.iter().map(|run| run.text.as_str()).collect();
        let text = match &rule.lead {
            Some(lead) if said(lead) => format!("{lead}. {body}"),
            _ => body,
        };
        let lead_roots = rule
            .lead
            .as_deref()
            .map(|lead| forms::mentions(lead, names))
            .unwrap_or_default();
        let mut at = 0;
        while at < text.len() {
            let end = sentence_end(&text, at);
            let sentence = text[at..end].trim();
            at = end;
            if let Some(turn) = turn_of(sentence, said(sentence), &lead_roots, names, nodes) {
                turns.push(TurningLine {
                    index: rule.index,
                    ..turn
                });
            }
        }
    }
    turns
}

/// A sentence that says a turning point at a part of the work, for the roots of its rule's lead or, with none, the ones
/// it names itself.
fn turn_of(
    sentence: &str,
    turning: bool,
    lead_roots: &[String],
    names: &MentionNames,
    nodes: &[OutlineNode],
) -> Option<TurningLine> {
    if !turning {
        return None;
    }
    let target = outline_links(sentence, nodes).first()?.target;
    let roots = if lead_roots.is_empty() {
        forms::mentions(sentence, names)
    } else {
        lead_roots.to_vec()
    };
    (!roots.is_empty()).then(|| TurningLine {
        index: 0,
        target,
        roots,
        text: sentence.trim_end_matches('.').to_owned(),
    })
}

/// The item of a plan that opens with the name of the part `open`, as the outline's reader recognises it («18 (I)»,
/// «Parte (II)», «Capítulo 18, parte I»…), without its name: its text, with no marks. `holder` is the branch the plan
/// belongs to: a part named only by its own number («Parte (II)») is looked for inside it first.
#[must_use]
pub fn plan_item(
    document: &Document,
    words: &ViewWords,
    nodes: &[OutlineNode],
    holder: Option<usize>,
    open: usize,
) -> Option<String> {
    let blocks = super::view_blocks(document, words, &MentionNames::default());
    let in_plan = |nodes: &[OutlineNode], target: usize| -> Option<String> {
        blocks.iter().find_map(|block| {
            pieces(document, block, words)
                .into_iter()
                .find_map(|piece| {
                    let lead = piece.lead.as_deref()?;
                    let named = named_at_start(lead, nodes)?;
                    let text: String = piece.body.iter().map(|run| run.text.as_str()).collect();
                    (named == target && !text.trim().is_empty()).then(|| text.trim().to_owned())
                })
        })
    };
    if let Some(holder) = holder {
        let inside: Vec<usize> = (0..nodes.len())
            .filter(|&at| at == holder || descends(nodes, at, holder))
            .collect();
        if let Some(target) = inside.iter().position(|&at| at == open) {
            let scoped: Vec<OutlineNode> = inside
                .iter()
                .map(|&at| OutlineNode {
                    parent: nodes[at]
                        .parent
                        .and_then(|parent| inside.iter().position(|&kept| kept == parent)),
                    ..nodes[at].clone()
                })
                .collect();
            if let Some(found) = in_plan(&scoped, target) {
                return Some(found);
            }
        }
    }
    in_plan(nodes, open)
}

/// Whether `index` sits anywhere inside `ancestor`.
fn descends(nodes: &[OutlineNode], index: usize, ancestor: usize) -> bool {
    let mut at = nodes[index].parent;
    while let Some(parent) = at {
        if parent == ancestor {
            return true;
        }
        at = nodes[parent].parent;
    }
    false
}

#[cfg(test)]
mod tests;

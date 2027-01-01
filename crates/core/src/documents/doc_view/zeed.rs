//! The Semilla as its view draws it (DocSemilla): the work in one sentence, the question it asks, the people it
//! follows with what they want and fear, and its decisions as cards. Whatever is none of these is a note.

use std::collections::BTreeSet;

use super::forms::{self, capitalized, fold, sentence_end};
use super::{Day, Mark, Shape, ViewBlock, ViewWords, ZeedWords};
use crate::text::inline::Run;

/// What the Semilla's view shows, read from its blocks.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ZeedParts {
    /// The line above the title: the first heading's words before its colon («Temporada 2»).
    pub label: Option<String>,
    /// The work's title, from the paragraph whose lead names it.
    pub title: Option<String>,
    /// The work in one sentence.
    pub premise: Option<String>,
    /// The block the title and premise come from.
    pub premise_block: Option<usize>,
    /// The question the work asks.
    pub question: Option<ZeedQuestion>,
    /// The people the work follows.
    pub people: Vec<ZeedPerson>,
    /// The heading the people stand under, when they stand under one.
    pub people_heading: Option<String>,
    /// The sign between two people: how they stood in an earlier season.
    pub swap: Option<ZeedSwap>,
    /// The decisions, in the order the text has them.
    pub decisions: Vec<ZeedDecision>,
    /// The blocks that are none of these, by index, in order.
    pub notes: Vec<usize>,
}

/// The question the work asks, and where it is answered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZeedQuestion {
    /// The paragraph that asks it.
    pub index: usize,
    /// The question.
    pub text: String,
    /// The sentence that says where it is answered.
    pub answered: Option<String>,
}

/// One of the people the work follows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZeedPerson {
    /// The paragraph about them.
    pub index: usize,
    /// The root they are.
    pub root: Option<String>,
    /// Their name, as the lead writes it.
    pub name: String,
    /// What they are in the story, in a few words.
    pub role: Option<String>,
    /// What they want.
    pub wants: Option<Saying>,
    /// What they fear, or what is hard for them.
    pub fears: Option<Saying>,
}

/// How the people stood in an earlier season («En la temporada 1 era al revés»).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZeedSwap {
    /// The paragraph that says it.
    pub index: usize,
    /// Its first sentence, without its final point.
    pub text: String,
}

/// A sentence that opens with a word of the kit («Quiere», «Le cuesta»): the word as written, and what follows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Saying {
    /// The words it opens with, as the text writes them.
    pub label: String,
    /// What follows them.
    pub text: String,
}

/// A decision of the work.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZeedDecision {
    /// The paragraph it comes from.
    pub index: usize,
    /// Its name: the paragraph's lead, or the heading it stands under.
    pub title: String,
    /// What it says.
    pub body: Vec<Run>,
    /// Where it stands.
    pub state: DecisionState,
}

/// Where a decision stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecisionState {
    /// Decided, on a day when the text says it.
    Decided {
        /// The day.
        on: Option<Day>,
    },
    /// Proposed, for the author to decide or discard.
    Proposed,
    /// Kept for the end: the AI does not bring it forward.
    KeptForEnd,
}

/// Reads the Semilla's parts from its blocks.
#[must_use]
pub fn zeed_parts(blocks: &[ViewBlock], words: &ViewWords) -> ZeedParts {
    let zeed = &words.zeed;
    let mut used = BTreeSet::new();
    let mut parts = ZeedParts {
        label: label(blocks),
        ..ZeedParts::default()
    };
    if let Some(title) = blocks.iter().find(|block| leads_with(block, &zeed.title)) {
        used.insert(title.index);
        read_title(title, &mut parts);
    }
    if let Some(premise) = blocks.iter().find(|block| leads_with(block, &zeed.premise)) {
        used.insert(premise.index);
        parts.premise = Some(plain(&premise.body)).filter(|text| !text.is_empty());
        parts.premise_block = Some(premise.index);
    } else if let Some(premise) = under(blocks, &zeed.premise, &used).first() {
        used.insert(premise.index);
        parts.premise = Some(premise.text.trim().to_owned()).filter(|text| !text.is_empty());
        parts.premise_block = Some(premise.index);
    }
    parts.question = question(blocks, zeed, &used);
    used.extend(parts.question.iter().map(|question| question.index));
    parts.people = people(blocks, zeed, &used);
    used.extend(parts.people.iter().map(|person| person.index));
    parts.people_heading = parts
        .people
        .first()
        .filter(|_| zeed.audience.is_empty())
        .and_then(|person| heading_of(blocks, person.index));
    parts.swap = swap(blocks, zeed, &parts.people, &used);
    used.extend(parts.swap.iter().map(|swap| swap.index));
    parts.decisions = decisions(blocks, words, &used);
    used.extend(parts.decisions.iter().map(|decision| decision.index));
    parts.notes = super::notes_of(blocks, &used);
    parts
}

/// The titles of the decisions the text marks as decided: what the file's versions are asked about.
#[must_use]
pub fn decided_titles(blocks: &[ViewBlock], words: &ViewWords) -> Vec<String> {
    zeed_parts(blocks, words)
        .decisions
        .into_iter()
        .filter(|decision| matches!(decision.state, DecisionState::Decided { .. }))
        .map(|decision| decision.title)
        .filter(|title| !title.is_empty())
        .collect()
}

/// «En la temporada 1 era al revés.»: a paragraph in the people's section that opens with a word of the kit and a
/// number. It is the sign drawn between the two people.
fn swap(
    blocks: &[ViewBlock],
    zeed: &ZeedWords,
    people: &[ZeedPerson],
    used: &BTreeSet<usize>,
) -> Option<ZeedSwap> {
    // The sign stands between two people: with more or fewer, what it says is left as the author's note.
    let [first, _] = people else {
        return None;
    };
    let section = blocks.get(first.index)?.section;
    blocks
        .iter()
        .filter(|block| {
            block.shape == Shape::Paragraph
                && !used.contains(&block.index)
                && block.lead.is_none()
                && block.mark.is_none()
                && block.section == section
        })
        .find_map(|block| {
            let text = block.text.trim();
            let at = opens_with(text, &zeed.swap)?;
            let cut = text.char_indices().nth(at).map_or(text.len(), |(at, _)| at);
            text[cut..]
                .trim_start()
                .starts_with(|ch: char| ch.is_ascii_digit())
                .then(|| ZeedSwap {
                    index: block.index,
                    text: first_sentence(text).trim_end_matches('.').to_owned(),
                })
        })
}

fn plain(runs: &[Run]) -> String {
    runs.iter()
        .map(|run| run.text.as_str())
        .collect::<String>()
        .trim()
        .to_owned()
}

fn label(blocks: &[ViewBlock]) -> Option<String> {
    let first = blocks
        .iter()
        .find(|block| block.shape == Shape::Heading(1))?;
    let label = first.text.split(':').next().unwrap_or_default().trim();
    (!label.is_empty()).then(|| label.to_owned())
}

fn holds(text: &str, keys: &[String]) -> bool {
    let folded = fold(text);
    keys.iter()
        .map(|key| fold(key))
        .any(|key| !key.is_empty() && folded.contains(&key))
}

fn opens_with(text: &str, keys: &[String]) -> Option<usize> {
    let folded = fold(text.trim_start());
    keys.iter()
        .map(|key| fold(key))
        .filter(|key| !key.is_empty() && folded.starts_with(key.as_str()))
        .map(|key| key.chars().count())
        .max()
}

fn leads_with(block: &ViewBlock, keys: &[String]) -> bool {
    block
        .lead
        .as_deref()
        .is_some_and(|lead| opens_with(lead, keys).is_some())
}

/// «Título decidido: *Mareas de tinta*.»: the title after the colon, and the work in the first sentence after it.
fn read_title(block: &ViewBlock, parts: &mut ZeedParts) {
    let lead = block.lead.as_deref().unwrap_or_default();
    let body = plain(&block.body);
    let first = first_sentence(&body);
    match lead.split_once(':') {
        Some((_, title)) => {
            parts.title = Some(title.trim().to_owned()).filter(|title| !title.is_empty());
            parts.premise = Some(first).filter(|premise| !premise.is_empty());
        }
        None => {
            parts.title =
                Some(first.trim_end_matches('.').to_owned()).filter(|title| !title.is_empty());
            let rest = body[first.len().min(body.len())..].trim();
            parts.premise = Some(first_sentence(rest)).filter(|premise| !premise.is_empty());
        }
    }
    parts.premise_block = Some(block.index);
}

fn first_sentence(text: &str) -> String {
    text[..sentence_end(text, 0)].trim().to_owned()
}

/// Every sentence of a text, trimmed.
fn sentences(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut at = 0;
    while at < text.len() {
        let end = sentence_end(text, at);
        let sentence = text[at..end].trim();
        if !sentence.is_empty() {
            found.push(sentence.to_owned());
        }
        at = end;
    }
    found
}

/// A paragraph whose lead names the question, or the first paragraph under a heading that does.
fn question(
    blocks: &[ViewBlock],
    zeed: &ZeedWords,
    used: &BTreeSet<usize>,
) -> Option<ZeedQuestion> {
    let free = |block: &&ViewBlock| block.shape == Shape::Paragraph && !used.contains(&block.index);
    let by_lead = blocks.iter().filter(free).find(|block| {
        block
            .lead
            .as_deref()
            .is_some_and(|lead| holds(lead, &zeed.question))
    });
    let by_heading = || {
        let heading = blocks.iter().find(|block| {
            matches!(block.shape, Shape::Heading(_)) && holds(&block.text, &zeed.question)
        })?;
        blocks
            .iter()
            .filter(free)
            .find(|block| block.section == Some(heading.index))
    };
    let block = by_lead.or_else(by_heading)?;
    let text = if block
        .lead
        .as_deref()
        .is_some_and(|lead| holds(lead, &zeed.question))
    {
        plain(&block.body)
    } else {
        block.text.clone()
    };
    let said = sentences(&text);
    let answered = said
        .iter()
        .find(|sentence| opens_with(sentence, &zeed.answered).is_some())
        .cloned();
    let asked: Vec<&String> = said
        .iter()
        .filter(|sentence| sentence.ends_with('?'))
        .collect();
    let question = if asked.is_empty() {
        said.first().cloned().unwrap_or_default()
    } else {
        join(&asked)
    };
    Some(ZeedQuestion {
        index: block.index,
        text: question,
        answered,
    })
}

fn join(sentences: &[&String]) -> String {
    sentences
        .iter()
        .map(|sentence| sentence.as_str())
        .collect::<Vec<_>>()
        .join(" ")
}

/// The paragraphs whose lead is the name of a root and that say what that root wants or fears.
fn people(blocks: &[ViewBlock], zeed: &ZeedWords, used: &BTreeSet<usize>) -> Vec<ZeedPerson> {
    if !zeed.audience.is_empty() {
        return audience(blocks, zeed, used);
    }
    blocks
        .iter()
        .filter(|block| block.lead_root.is_some() && !used.contains(&block.index))
        .filter_map(|block| person(block, zeed))
        .collect()
}

/// The paragraphs under a heading that holds one of `keys`, in order.
fn under<'a>(
    blocks: &'a [ViewBlock],
    keys: &[String],
    used: &BTreeSet<usize>,
) -> Vec<&'a ViewBlock> {
    let headings: BTreeSet<usize> = blocks
        .iter()
        .filter(|block| matches!(block.shape, Shape::Heading(_)) && holds(&block.text, keys))
        .map(|block| block.index)
        .collect();
    blocks
        .iter()
        .filter(|block| {
            block.shape == Shape::Paragraph
                && !used.contains(&block.index)
                && block.section.is_some_and(|at| headings.contains(&at))
        })
        .collect()
}

/// Who the work is for: each paragraph under the heading, and any other that names someone and says what
/// they know or need.
fn audience(blocks: &[ViewBlock], zeed: &ZeedWords, used: &BTreeSet<usize>) -> Vec<ZeedPerson> {
    let headed: BTreeSet<usize> = under(blocks, &zeed.audience, used)
        .iter()
        .map(|block| block.index)
        .collect();
    blocks
        .iter()
        .filter(|block| !used.contains(&block.index))
        .filter_map(|block| {
            let said = person(block, zeed);
            if !headed.contains(&block.index) {
                return said.filter(|_| block.lead.is_some() && block.mark.is_none());
            }
            said.or_else(|| {
                Some(ZeedPerson {
                    index: block.index,
                    root: None,
                    name: block.lead.clone().unwrap_or_default(),
                    role: Some(plain(&block.body)).filter(|text| !text.is_empty()),
                    wants: None,
                    fears: None,
                })
            })
        })
        .collect()
}

fn person(block: &ViewBlock, zeed: &ZeedWords) -> Option<ZeedPerson> {
    let said = sentences(&plain(&block.body));
    let wants = said
        .iter()
        .find_map(|sentence| saying(sentence, &zeed.wants));
    let fears = said
        .iter()
        .find_map(|sentence| saying(sentence, &zeed.fears));
    if wants.is_none() && fears.is_none() {
        return None;
    }
    let keys = [zeed.wants.as_slice(), zeed.fears.as_slice()].concat();
    let role = said
        .iter()
        .find(|sentence| opens_with(sentence, &keys).is_none())
        .map(|sentence| sentence.trim_end_matches('.').to_owned());
    Some(ZeedPerson {
        index: block.index,
        root: block.lead_root.clone(),
        name: block.lead.clone().unwrap_or_default(),
        role,
        wants,
        fears,
    })
}

fn saying(sentence: &str, keys: &[String]) -> Option<Saying> {
    let chars = opens_with(sentence, keys)?;
    let sentence = sentence.trim_start();
    let cut = sentence
        .char_indices()
        .nth(chars)
        .map_or(sentence.len(), |(at, _)| at);
    let text = sentence[cut..].trim_start_matches([':', ',', ' ']);
    Some(Saying {
        label: sentence[..cut].to_owned(),
        text: capitalized(text),
    })
}

/// Every paragraph with a marker becomes a card, and a sentence that keeps something for the end becomes one more.
fn decisions(blocks: &[ViewBlock], words: &ViewWords, used: &BTreeSet<usize>) -> Vec<ZeedDecision> {
    let mut cards = Vec::new();
    for block in blocks
        .iter()
        .filter(|block| block.shape == Shape::Paragraph && !used.contains(&block.index))
    {
        let kept_lead = block
            .lead
            .as_deref()
            .is_some_and(|lead| holds(lead, &words.kept_for_end));
        if let (Some(mark), false) = (&block.mark, kept_lead) {
            let title = block
                .lead
                .clone()
                .filter(|lead| !lead.is_empty())
                .or_else(|| heading_of(blocks, block.index));
            let state = match mark {
                Mark::Decided { on, .. } => DecisionState::Decided { on: *on },
                Mark::Proposed => DecisionState::Proposed,
            };
            // What is kept for the end has a card of its own: the decision's card does not say it twice.
            let body = match (
                &block.kept,
                forms::kept_sentence(&plain(&block.body), words),
            ) {
                (Some(_), Some(range)) => forms::cut(&block.body, &range),
                _ => block.body.clone(),
            };
            cards.push(ZeedDecision {
                index: block.index,
                title: title.unwrap_or_default(),
                body,
                state,
            });
        }
        if let Some(kept) = &block.kept {
            cards.push(ZeedDecision {
                index: block.index,
                title: String::new(),
                body: vec![Run::plain(kept)],
                state: DecisionState::KeptForEnd,
            });
        }
    }
    cards
}

fn heading_of(blocks: &[ViewBlock], index: usize) -> Option<String> {
    let section = blocks.get(index)?.section?;
    blocks.get(section).map(|heading| heading.text.clone())
}

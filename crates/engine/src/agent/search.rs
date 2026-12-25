//! Full-text search over the author's memories and over Vivarium's own transcripts of her
//! conversations. It is deterministic code: what it returns is the words that were written, never a
//! summary, and accents and capitals do not matter (`año` finds `ANO`).

use serde::Serialize;
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};
use vivarium_core::split;

use super::layers::Layers;
use super::memory::{self, AgentLayer, MemoryKind, MemoryStatus};
use crate::ai::chat::{self, ChatStage};
use crate::store::Directory;

/// The most results one search gives.
const MAX_HITS: usize = 20;
/// The longest line of a memory shown as the reason it matched.
const SNIPPET: usize = 160;
/// The longest message returned whole; a longer one comes cut, and says so.
const MESSAGE_LIMIT: usize = 6_000;

/// Lower case and without marks, the way two spellings of a word compare.
fn fold(text: &str) -> String {
    text.nfd()
        .filter(|ch| !is_combining_mark(*ch))
        .flat_map(char::to_lowercase)
        .collect()
}

fn terms(query: &str) -> Vec<String> {
    fold(query).split_whitespace().map(str::to_owned).collect()
}

/// How many times the terms appear in `text`, or nothing when one of them does not.
fn score(terms: &[String], text: &str) -> Option<usize> {
    if terms.is_empty() {
        return None;
    }
    let folded = fold(text);
    terms
        .iter()
        .map(|term| Some(folded.matches(term.as_str()).count()).filter(|count| *count > 0))
        .sum()
}

/// One memory that matches a search.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MemoryHit {
    pub(crate) layer: AgentLayer,
    pub(crate) slug: String,
    pub(crate) kind: Option<MemoryKind>,
    pub(crate) status: Option<MemoryStatus>,
    pub(crate) title: String,
    pub(crate) snippet: String,
}

/// The memories of both layers that hold every word of `query`, the most mentioned first.
pub(crate) fn memory_hits(layers: &Layers, query: &str) -> Vec<MemoryHit> {
    let terms = terms(query);
    let mut found: Vec<(usize, MemoryHit)> = memory::entries(layers)
        .into_iter()
        .filter_map(|entry| {
            let text = memory::text_of(layers, entry.layer, &entry.slug).ok()?;
            let points = score(&terms, &text)?;
            let hit = MemoryHit {
                snippet: snippet(&terms, split(&text).body),
                layer: entry.layer,
                slug: entry.slug,
                kind: entry.kind,
                status: entry.status,
                title: entry.title,
            };
            Some((points, hit))
        })
        .collect();
    found.sort_by(|(left, _), (right, _)| right.cmp(left));
    found
        .into_iter()
        .map(|(_, hit)| hit)
        .take(MAX_HITS)
        .collect()
}

/// The first line of `body` that holds one of the terms, or else its first line.
fn snippet(terms: &[String], body: &str) -> String {
    let lines = || body.lines().map(str::trim).filter(|line| !line.is_empty());
    let line = lines()
        .find(|line| {
            let folded = fold(line);
            terms.iter().any(|term| folded.contains(term.as_str()))
        })
        .or_else(|| lines().next())
        .unwrap_or_default();
    let mut chars = line.chars();
    let mut kept: String = chars.by_ref().take(SNIPPET).collect();
    if chars.next().is_some() {
        kept.push('…');
    }
    kept
}

/// One message of a past conversation that matches a search, word for word.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ConversationHit {
    pub(crate) conversation: String,
    pub(crate) title: String,
    pub(crate) turn: String,
    /// The place of the turn in its conversation, from 1.
    pub(crate) number: usize,
    /// The branch the author had open in that turn.
    pub(crate) branch: String,
    /// `author` or `assistant`.
    pub(crate) role: &'static str,
    pub(crate) text: String,
    /// Whether the message is longer than what is returned here.
    pub(crate) truncated: bool,
}

/// The messages of the work's conversations that hold every word of `query`, the most mentioned
/// first and then the most recent. `current` is the turn being answered: it is not searched.
pub(crate) fn conversation_hits(
    work: &Directory,
    query: &str,
    current: &str,
) -> Vec<ConversationHit> {
    let terms = terms(query);
    let conversations = chat::list(work, None).unwrap_or_default();
    let mut found: Vec<(usize, ConversationHit)> = Vec::new();
    for conversation in &conversations {
        for (index, turn) in conversation.turns.iter().enumerate() {
            if turn.id == current || turn.stage == ChatStage::Thinking {
                continue;
            }
            let messages = [
                ("author", turn.question.as_str()),
                ("assistant", turn.answer.as_str()),
            ];
            for (role, text) in messages {
                let Some(points) = score(&terms, text) else {
                    continue;
                };
                let (text, truncated) = clip_message(text);
                found.push((
                    points,
                    ConversationHit {
                        conversation: conversation.id.clone(),
                        title: conversation.title.clone(),
                        turn: turn.id.clone(),
                        number: index + 1,
                        branch: turn
                            .branch
                            .as_ref()
                            .map_or_else(String::new, |part| part.label.clone()),
                        role,
                        text,
                        truncated,
                    },
                ));
            }
        }
    }
    found.sort_by(|(left, _), (right, _)| right.cmp(left));
    found
        .into_iter()
        .map(|(_, hit)| hit)
        .take(MAX_HITS)
        .collect()
}

fn clip_message(text: &str) -> (String, bool) {
    match text.char_indices().nth(MESSAGE_LIMIT) {
        Some((end, _)) => (text[..end].to_owned(), true),
        None => (text.to_owned(), false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accents_and_capitals_do_not_decide_a_match() {
        let terms = terms("AÑO nuevo");
        assert_eq!(score(&terms, "El ano empieza, nuevo y viejo."), Some(2));
        assert_eq!(score(&terms, "El año empieza."), None);
        assert_eq!(score(&[], "algo"), None);
    }
}

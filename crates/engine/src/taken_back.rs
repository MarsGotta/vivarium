//! Whether an acceptance still stands in the saved text. The author may accept a comment or a card and
//! then take it back in the editor, or press «Deshacer»: the decision journal keeps the acceptance, so
//! whoever reads it looks at the text before saying the change is in it. Nothing here writes.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::Value;
use vivarium_core::split;

use crate::store::{Directory, review};

/// The most of today's paragraph that is quoted.
const PASSAGE: usize = 240;
/// How much of the words around a comment must still be there for a match to be the same passage.
const CONTEXT: usize = 8;
/// The fewest words that tell a passage by themselves, when what stood around them is not known.
const TELLING: usize = 4;

/// What became of an acceptance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Standing {
    /// The original words are back where the accepted ones were: with today's paragraph.
    Undone(String),
    /// Neither the original nor the accepted words are there any more.
    Changed,
}

/// The acceptances of the journal that no longer stand, by the id of the comment or the card.
pub(crate) fn read(work: &Directory) -> BTreeMap<String, Standing> {
    let journal = work
        .read(Path::new(".vivarium/decisions.jsonl"))
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .unwrap_or_default();
    let mut texts: BTreeMap<String, Option<String>> = BTreeMap::new();
    let mut found = BTreeMap::new();
    for line in journal.lines() {
        let Ok(entry) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let Some(id) = id_of(&entry) else { continue };
        let standing = if entry["kind"] == "undoProposal" {
            Some(Standing::Undone(String::new()))
        } else {
            standing(work, &entry, &mut texts)
        };
        match standing {
            Some(standing) => found.insert(id.to_owned(), standing),
            None if entry["kind"] == "acceptDraft" => None,
            None => found.remove(id),
        };
    }
    found
}

/// The acceptances she took back. One whose passage was only written over was still hers.
pub(crate) fn undone(work: &Directory) -> BTreeSet<String> {
    read(work)
        .into_iter()
        .filter(|(_, standing)| matches!(standing, Standing::Undone(_)))
        .map(|(id, _)| id)
        .collect()
}

/// The id a journal entry is about.
pub(crate) fn id_of(entry: &Value) -> Option<&str> {
    entry["commentId"]
        .as_str()
        .or_else(|| entry["proposalId"].as_str())
}

/// What became of an accepted comment or card, from what its file holds now.
fn standing(
    work: &Directory,
    entry: &Value,
    texts: &mut BTreeMap<String, Option<String>>,
) -> Option<Standing> {
    let accepted = accepted(entry)?;
    let (quote, file) = (entry["quote"].as_str()?, entry["branch"].as_str()?);
    let text = texts
        .entry(file.to_owned())
        .or_insert_with(|| words_of(work, file))
        .as_deref()?;
    let around = id_of(entry).map_or_else(Default::default, |id| context(work, file, id));
    judge(text, &plain(quote), &plain(accepted), &around)
}

/// The words an entry says went into the text, when it is an acceptance.
fn accepted(entry: &Value) -> Option<&str> {
    let words = match entry["kind"].as_str()? {
        "acceptComment" => &entry["proposal"],
        "acceptChatProposal" => &entry["accepted"],
        _ => return None,
    };
    words.as_str()
}

/// The words of a file of the work, without its header.
fn words_of(work: &Directory, file: &str) -> Option<String> {
    let source = String::from_utf8(work.read(Path::new(file)).ok()?).ok()?;
    Some(plain(split(&source).body))
}

/// The words around the comment's quote, when the comment is still on the branch.
fn context(work: &Directory, branch: &str, id: &str) -> (String, String) {
    let leaves = review::leaves(work, &work.path().join(branch))
        .ok()
        .and_then(|file| file.decode::<Value>().ok().flatten())
        .unwrap_or_default();
    let comment = leaves["comments"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|comment| comment["id"] == id);
    let side = |key: &str| {
        comment
            .and_then(|found| found[key].as_str())
            .map_or_else(String::new, plain)
    };
    (side("prefix"), side("suffix"))
}

/// A text without the marks of Markdown and with its white space as single spaces.
fn plain(text: &str) -> String {
    let marked: String = text
        .chars()
        .filter(|c| !matches!(c, '*' | '_' | '`'))
        .collect();
    let paragraphs = marked
        .split("\n\n")
        .map(|part| part.split_whitespace().collect::<Vec<_>>().join(" "));
    paragraphs.collect::<Vec<_>>().join("\n")
}

/// The best place `words` are at, as how much of their surroundings agrees and where.
fn best(text: &str, words: &str, (prefix, suffix): &(String, String)) -> Option<(usize, usize)> {
    if words.is_empty() {
        return None;
    }
    let letter = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
    let same =
        |pairs: &mut dyn Iterator<Item = (char, char)>| pairs.take_while(|(a, b)| a == b).count();
    let needed = CONTEXT.min(prefix.chars().count() + suffix.chars().count());
    text.match_indices(words)
        .filter(|(at, _)| {
            let cut_before =
                letter(text[..*at].chars().next_back()) && letter(words.chars().next());
            let after = letter(text[at + words.len()..].chars().next());
            !cut_before && !(after && letter(words.chars().next_back()))
        })
        .map(|(at, _)| {
            let before = same(
                &mut text[..at]
                    .trim_end()
                    .chars()
                    .rev()
                    .zip(prefix.trim_end().chars().rev()),
            );
            let after = same(
                &mut text[at + words.len()..]
                    .trim_start()
                    .chars()
                    .zip(suffix.trim_start().chars()),
            );
            (before + after, at)
        })
        .filter(|(score, _)| *score >= needed)
        .max_by_key(|(score, at)| (*score, std::cmp::Reverse(*at)))
}

/// An acceptance undone, with what the paragraph at `at` says now.
fn undone_at(text: &str, at: usize) -> Standing {
    let start = text[..at].rfind('\n').map_or(0, |found| found + 1);
    let paragraph = text[start..].lines().next().unwrap_or_default();
    Standing::Undone(paragraph.chars().take(PASSAGE).collect())
}

/// Whether the original words are back where the accepted ones were, or the passage is another now. A
/// card keeps nothing of what stood around its words: a few that are common may be in another place, and
/// then nothing says that she took it back.
fn judge(text: &str, quote: &str, accepted: &str, around: &(String, String)) -> Option<Standing> {
    let old = best(text, quote, around);
    let sure = tells(quote, around);
    if accepted.is_empty() {
        // A deletion stands while the words it took away are not back.
        return old.filter(|_| sure).map(|(_, at)| undone_at(text, at));
    }
    match (old, best(text, accepted, around)) {
        (Some((score, at)), Some((other, _))) => {
            let back = score > other || (score == other && reads_longer(text, quote, accepted));
            back.then(|| undone_at(text, at))
        }
        (Some((_, at)), None) if sure => Some(undone_at(text, at)),
        (_, None) if !quote.is_empty() => Some(Standing::Changed),
        _ => None,
    }
}

/// Whether finding `quote` says which passage it is.
fn tells(quote: &str, (before, after): &(String, String)) -> bool {
    let known = !(before.is_empty() && after.is_empty());
    known || quote.split_whitespace().count() >= TELLING
}

/// Whether the accepted words are there only as part of the longer original ones.
fn reads_longer(text: &str, quote: &str, accepted: &str) -> bool {
    quote != accepted
        && quote.contains(accepted)
        && text.matches(accepted).count()
            <= text.matches(quote).count() * quote.matches(accepted).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(
        text: &str,
        quote: &str,
        accepted: &str,
        prefix: &str,
        suffix: &str,
    ) -> Option<Standing> {
        judge(
            text,
            quote,
            accepted,
            &(prefix.to_owned(), suffix.to_owned()),
        )
    }

    fn undone(text: &str) -> Option<Standing> {
        Some(Standing::Undone(text.to_owned()))
    }

    #[test]
    fn a_replaced_word_is_undone_when_the_old_one_is_back_where_it_was() {
        let back = "La barca roja esperaba. El cielo azul seguía.";
        assert_eq!(
            told(back, "roja", "azul", "La barca ", " esperaba."),
            undone(back)
        );
        let stands = "La barca azul esperaba. La casa roja seguía.";
        assert_eq!(
            told(stands, "roja", "azul", "La barca ", " esperaba."),
            None
        );
    }

    #[test]
    fn words_added_or_cut_are_told_apart_by_which_reads_there() {
        let longer = "Nora vio el faro viejo.";
        assert_eq!(
            told(longer, "el faro", "el faro viejo", "Nora vio ", "."),
            None
        );
        assert_eq!(
            told(longer, "el faro viejo", "el faro", "", ""),
            undone(longer)
        );
        assert_eq!(
            told("Nora vio el faro.", "el faro viejo", "el faro", "", ""),
            None
        );
    }

    #[test]
    fn a_common_word_elsewhere_does_not_take_back_a_card_with_nothing_around_it() {
        let rewritten = "La barca verde esperaba. La casa roja seguía.";
        assert_eq!(
            told(rewritten, "roja", "azul", "", ""),
            Some(Standing::Changed)
        );
        assert_eq!(told(rewritten, "roja", "", "", ""), None);
        let stands = "Nora vio el faro. Iris recordaba el faro viejo.";
        assert_eq!(told(stands, "el faro viejo", "el faro", "", ""), None);
        let back = "La casa roja seguía allí.";
        assert_eq!(
            told(back, "La casa roja seguía", "Nada", "", ""),
            undone(back)
        );
    }

    #[test]
    fn a_rewritten_passage_is_neither() {
        let text = "Otra cosa distinta.";
        assert_eq!(
            told(text, "roja", "azul", "La barca ", " esperaba."),
            Some(Standing::Changed)
        );
    }
}

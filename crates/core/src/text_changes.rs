//! What changed between two texts of the same file, as the author reads it: the fields of its front matter that say something else,
//! and the paragraphs that do, word by word, each with only the words around the change.

use crate::{split, voice_traits::shown_words, yaml_text};

/// Whether some words stay, go or come.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PieceKind {
    /// In both texts.
    Same,
    /// Only in the text from before.
    Removed,
    /// Only in the text there is now.
    Added,
}

/// Some words in a row that stay, go or come together.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangedPiece {
    /// What became of them.
    pub kind: PieceKind,
    /// The words, as they are read.
    pub text: String,
}

/// A field or a paragraph that says something else.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangedPassage {
    /// The key of the field in the front matter; none for a paragraph.
    pub key: Option<String>,
    /// Its words, in order.
    pub pieces: Vec<ChangedPiece>,
}

/// The most steps comparing two lists takes. Past it, one is told gone and the other come.
const STEPS: usize = 4_000_000;
/// How much of what stays is kept at each side of a change.
const AROUND: usize = 70;

/// What changed from `before` to `after`: the fields first, then the paragraphs, in their order. Empty when they say the same.
#[must_use]
pub fn changed_passages(before: &str, after: &str) -> Vec<ChangedPassage> {
    let (was, is) = (split(before), split(after));
    let mut passages = changed_fields(was.front, is.front);
    passages.extend(changed_paragraphs(was.body, is.body));
    passages
}

/// What changed in the prose from `before` to `after`, paragraph by paragraph: what their front matter says is left aside.
#[must_use]
pub fn changed_prose(before: &str, after: &str) -> Vec<ChangedPassage> {
    changed_paragraphs(split(before).body, split(after).body)
}

/// The words that are others from `before` to `after`, each beside the one now in its place, when nothing else changed: as many
/// words, in the same order, with the same signs and spaces between them. None when there is any other change.
#[must_use]
pub fn corrected_words(before: &str, after: &str) -> Option<Vec<(String, String)>> {
    let (was, is) = (words(split(before).body), words(split(after).body));
    if was.len() != is.len() {
        return None;
    }
    let word = |text: &str| text.chars().next().is_some_and(char::is_alphanumeric);
    was.into_iter()
        .zip(is)
        .filter(|(was, is)| was != is)
        .map(|(was, is)| (word(was) && word(is)).then(|| (was.to_owned(), is.to_owned())))
        .collect()
}

fn changed_fields(before: &str, after: &str) -> Vec<ChangedPassage> {
    let mut keys = keys_of(after);
    keys.extend(keys_of(before));
    let mut seen = Vec::new();
    let mut passages = Vec::new();
    for key in keys {
        if seen.contains(&key) {
            continue;
        }
        seen.push(key);
        let (was, is) = (value_of(before, key), value_of(after, key));
        if was != is {
            let whole = |kind, text| ChangedPiece { kind, text };
            let pieces = [whole(PieceKind::Removed, was), whole(PieceKind::Added, is)];
            passages.push(ChangedPassage {
                key: Some(key.to_owned()),
                pieces: pieces
                    .into_iter()
                    .filter(|piece| !piece.text.is_empty())
                    .collect(),
            });
        }
    }
    passages
}

/// The key a line of the front matter starts, when it starts one.
fn key_of(line: &str) -> Option<&str> {
    let (key, _) = line.split_once(':')?;
    let plain = !key.is_empty() && !key.starts_with([' ', '\t', '-', '#', '"', '\'']);
    plain.then(|| key.trim_end())
}

fn keys_of(front: &str) -> Vec<&str> {
    front
        .lines()
        .filter(|line| *line != "---")
        .filter_map(key_of)
        .collect()
}

/// What a field says, on one line: its words, or the lines it has under it.
fn value_of(front: &str, key: &str) -> String {
    if let Some(text) = yaml_text(front, key) {
        return text.split_whitespace().collect::<Vec<_>>().join(" ");
    }
    let mut lines = front.lines().skip_while(|line| key_of(line) != Some(key));
    let own = lines
        .next()
        .and_then(|line| line.split_once(':'))
        .map_or("", |(_, value)| value);
    let under = lines.take_while(|line| line.starts_with([' ', '\t', '-']) && *line != "---");
    std::iter::once(own)
        .chain(under)
        .map(|line| line.trim().trim_start_matches("- ").trim())
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
}

fn changed_paragraphs(before: &str, after: &str) -> Vec<ChangedPassage> {
    let (was, is) = (paragraphs(before), paragraphs(after));
    let mut passages = Vec::new();
    let (mut gone, mut come) = (Vec::new(), Vec::new());
    for step in steps(&was, &is) {
        match step {
            Step::Same(_) => settle(&mut gone, &mut come, &mut passages),
            Step::Gone(at) => gone.push(was[at]),
            Step::Come(at) => come.push(is[at]),
        }
    }
    settle(&mut gone, &mut come, &mut passages);
    passages
}

fn paragraphs(body: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let mut start = None;
    let mut at = 0;
    for line in body.split_inclusive('\n') {
        if line.trim().is_empty() {
            if let Some(from) = start.take() {
                found.push(body[from..at].trim_end());
            }
        } else if start.is_none() {
            start = Some(at);
        }
        at += line.len();
    }
    if let Some(from) = start {
        found.push(body[from..].trim_end());
    }
    found
}

/// Tells what a run of paragraphs became: each one gone beside the one that came in its place when they share words enough.
fn settle(gone: &mut Vec<&str>, come: &mut Vec<&str>, passages: &mut Vec<ChangedPassage>) {
    let pairs = gone.len().max(come.len());
    for at in 0..pairs {
        let (was, is) = (gone.get(at).copied(), come.get(at).copied());
        passages.extend(
            told(was, is)
                .into_iter()
                .map(|pieces| ChangedPassage { key: None, pieces }),
        );
    }
    gone.clear();
    come.clear();
}

fn told(was: Option<&str>, is: Option<&str>) -> Vec<Vec<ChangedPiece>> {
    let whole = |kind, text: &str| {
        vec![ChangedPiece {
            kind,
            text: as_read(text),
        }]
    };
    match (was, is) {
        (Some(was), Some(is)) => {
            let mut shown = (as_read(was), as_read(is));
            if shown.0 == shown.1 {
                // Only its marks changed: they are what there is to see.
                shown = (was.to_owned(), is.to_owned());
            }
            let pieces = word_by_word(&shown.0, &shown.1);
            if alike(&pieces, shown.0.len().max(shown.1.len())) {
                vec![trimmed(pieces)]
            } else {
                vec![whole(PieceKind::Removed, was), whole(PieceKind::Added, is)]
            }
        }
        (Some(was), None) => vec![whole(PieceKind::Removed, was)],
        (None, Some(is)) => vec![whole(PieceKind::Added, is)],
        (None, None) => Vec::new(),
    }
}

fn as_read(text: &str) -> String {
    let words = shown_words(text);
    if words.trim().is_empty() {
        text.to_owned()
    } else {
        words
    }
}

/// Whether two paragraphs are the same one with changes: a third of the longer stays.
fn alike(pieces: &[ChangedPiece], longest: usize) -> bool {
    let same: usize = pieces
        .iter()
        .filter(|piece| piece.kind == PieceKind::Same)
        .map(|piece| piece.text.trim().len())
        .sum();
    same * 3 >= longest
}

fn word_by_word(before: &str, after: &str) -> Vec<ChangedPiece> {
    let (was, is) = (words(before), words(after));
    let mut pieces: Vec<ChangedPiece> = Vec::new();
    for step in steps(&was, &is) {
        let (kind, text) = match step {
            Step::Same(at) => (PieceKind::Same, was[at]),
            Step::Gone(at) => (PieceKind::Removed, was[at]),
            Step::Come(at) => (PieceKind::Added, is[at]),
        };
        match pieces.last_mut() {
            Some(last) if last.kind == kind => last.text.push_str(text),
            _ => pieces.push(ChangedPiece {
                kind,
                text: text.to_owned(),
            }),
        }
    }
    pieces
}

/// The words, the spaces and the signs of a text, one by one.
fn words(text: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let mut start = 0;
    let mut in_word = false;
    for (at, character) in text.char_indices() {
        let word = character.is_alphanumeric();
        if at > start && !(word && in_word) {
            found.push(&text[start..at]);
            start = at;
        }
        in_word = word;
    }
    if start < text.len() {
        found.push(&text[start..]);
    }
    found
}

/// The pieces with what stays cut to the words near a change.
fn trimmed(pieces: Vec<ChangedPiece>) -> Vec<ChangedPiece> {
    let last = pieces.len().saturating_sub(1);
    pieces
        .into_iter()
        .enumerate()
        .map(|(at, piece)| {
            if piece.kind != PieceKind::Same {
                return piece;
            }
            let text = match (at == 0, at == last) {
                (true, true) => piece.text,
                (true, false) => ending(&piece.text),
                (false, true) => opening(&piece.text),
                (false, false) if piece.text.chars().count() > AROUND * 2 => {
                    format!(
                        "{} {}",
                        opening(&piece.text),
                        ending(&piece.text).trim_start_matches('…')
                    )
                }
                (false, false) => piece.text,
            };
            ChangedPiece {
                kind: PieceKind::Same,
                text,
            }
        })
        .collect()
}

/// The first words of a text, up to `AROUND` characters, with «…» when there are more.
fn opening(text: &str) -> String {
    let Some((end, _)) = text.char_indices().nth(AROUND) else {
        return text.to_owned();
    };
    let cut = text[..end].rfind(char::is_whitespace).unwrap_or(end);
    format!("{}…", text[..cut].trim_end())
}

/// The last words of a text, up to `AROUND` characters, with «…» when there are more.
fn ending(text: &str) -> String {
    let count = text.chars().count();
    if count <= AROUND {
        return text.to_owned();
    }
    let start = text
        .char_indices()
        .nth(count - AROUND)
        .map_or(0, |(at, _)| at);
    let cut = text[start..]
        .find(char::is_whitespace)
        .map_or(start, |at| start + at);
    format!("…{}", text[cut..].trim_start())
}

/// One step from a list to another.
enum Step {
    Same(usize),
    Gone(usize),
    Come(usize),
}

/// The shortest way from `was` to `is` that keeps what they share, in order; what goes is told before what comes in its place.
fn steps(was: &[&str], is: &[&str]) -> Vec<Step> {
    let start = was.iter().zip(is).take_while(|(a, b)| a == b).count();
    let end = was[start..]
        .iter()
        .rev()
        .zip(is[start..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    let (middle_was, middle_is) = (&was[start..was.len() - end], &is[start..is.len() - end]);
    let mut steps: Vec<Step> = (0..start).map(Step::Same).collect();
    steps.extend(between(middle_was, middle_is, start));
    steps.extend((was.len() - end..was.len()).map(Step::Same));
    steps
}

fn between(was: &[&str], is: &[&str], offset: usize) -> Vec<Step> {
    let gone = |at: usize| Step::Gone(offset + at);
    let come = |at: usize| Step::Come(offset + at);
    if was.len().saturating_mul(is.len()) > STEPS {
        return (0..was.len())
            .map(gone)
            .chain((0..is.len()).map(come))
            .collect();
    }
    let lengths = shared_lengths(was, is);
    let width = is.len() + 1;
    let (mut a, mut b) = (0, 0);
    let mut steps = Vec::new();
    while a < was.len() && b < is.len() {
        if was[a] == is[b] {
            steps.push(Step::Same(offset + a));
            a += 1;
            b += 1;
        } else if lengths[(a + 1) * width + b] >= lengths[a * width + b + 1] {
            steps.push(gone(a));
            a += 1;
        } else {
            steps.push(come(b));
            b += 1;
        }
    }
    steps.extend((a..was.len()).map(gone));
    steps.extend((b..is.len()).map(come));
    steps
}

/// How many items the rest of both lists share, from each pair of places.
fn shared_lengths(was: &[&str], is: &[&str]) -> Vec<u32> {
    let width = is.len() + 1;
    let mut lengths = vec![0_u32; (was.len() + 1) * width];
    for a in (0..was.len()).rev() {
        for b in (0..is.len()).rev() {
            lengths[a * width + b] = if was[a] == is[b] {
                lengths[(a + 1) * width + b + 1] + 1
            } else {
                lengths[(a + 1) * width + b].max(lengths[a * width + b + 1])
            };
        }
    }
    lengths
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told_as(before: &str, after: &str) -> Vec<String> {
        changed_passages(before, after)
            .iter()
            .map(|passage| {
                let words = passage.pieces.iter().map(|piece| match piece.kind {
                    PieceKind::Same => piece.text.clone(),
                    PieceKind::Removed => format!("[-{}-]", piece.text),
                    PieceKind::Added => format!("[+{}+]", piece.text),
                });
                let words: String = words.collect();
                match &passage.key {
                    Some(key) => format!("{key}: {words}"),
                    None => words,
                }
            })
            .collect()
    }

    #[test]
    fn the_same_text_has_no_changes() {
        let text = "---\ntype: Branch\n---\nNora esperó.\n\nLlovía.\n";
        assert!(changed_passages(text, text).is_empty());
    }

    #[test]
    fn words_put_in_the_place_of_others_are_told_in_pairs() {
        let pairs = |before: &str, after: &str| corrected_words(before, after);
        let head = "---\ntype: Branch\nstatus: draft\n---\n";
        assert_eq!(
            pairs("Nora esperó.\n\nLlovia.\n", "Nora esperó.\n\nLlovía.\n"),
            Some(vec![("Llovia".to_owned(), "Llovía".to_owned())])
        );
        assert_eq!(
            pairs(&format!("{head}Nora.\n"), "Nora.\n"),
            Some(Vec::new()),
            "the front matter is not prose"
        );
        for (before, after) in [
            ("Nora esperó.\n", "Nora esperó sola.\n"),
            ("Nora esperó.\n", "Nora esperó…\n"),
            ("Nora esperó.\n\nLlovía.\n", "Nora esperó.\nLlovía.\n"),
            ("Nora, Iris.\n", "Nora; Iris.\n"),
        ] {
            assert_eq!(pairs(before, after), None, "{after}");
        }
    }

    #[test]
    fn what_changed_in_the_prose_leaves_the_front_matter_aside() {
        let before = "---\nstatus: approved\n---\nNora esperó.\n";
        let after = "---\nstatus: draft\n---\nNora esperó sola.\n";
        let told = changed_prose(before, after);
        assert_eq!(told.len(), 1);
        assert_eq!(told[0].key, None);
    }

    #[test]
    fn words_that_go_are_told_inside_their_sentence() {
        assert_eq!(
            told_as(
                "Llovía.\n\nTheo dejó sitio en el muelle, sin mirarla.\n",
                "Llovía.\n\nTheo dejó sitio en el muelle.\n"
            ),
            ["Theo dejó sitio en el muelle[-, sin mirarla-]."]
        );
    }

    #[test]
    fn a_field_tells_what_it_said_and_what_it_says() {
        assert_eq!(
            told_as(
                "---\ntype: character\ncar: azul\naliases:\n  - Nor\n---\n",
                "---\ntype: character\ncar: gris\naliases:\n  - Nor\n  - Norita\n---\n"
            ),
            ["car: [-azul-][+gris+]", "aliases: [-Nor-][+Nor, Norita+]"]
        );
    }

    #[test]
    fn a_paragraph_that_shares_nothing_is_told_apart_from_the_one_in_its_place() {
        assert_eq!(
            told_as(
                "La marea subía.\n",
                "Nadie contestó al teléfono aquella noche.\n"
            ),
            [
                "[-La marea subía.-]",
                "[+Nadie contestó al teléfono aquella noche.+]"
            ]
        );
    }

    #[test]
    fn only_the_words_near_the_change_are_kept_of_a_long_paragraph() {
        let long = "una palabra detrás de otra ".repeat(20);
        let told = told_as(
            &format!("{long}fin. Se fue."),
            &format!("{long}fin. Se quedó."),
        );
        assert_eq!(told.len(), 1);
        assert!(told[0].starts_with('…'), "{told:?}");
        assert!(told[0].ends_with("fin. Se [-fue-][+quedó+]."), "{told:?}");
        assert!(told[0].chars().count() < 120, "{told:?}");
    }

    #[test]
    fn a_change_of_marks_alone_shows_the_marks() {
        assert_eq!(
            told_as(
                "Era la *Mareas* de siempre.\n",
                "Era la Mareas de siempre.\n"
            ),
            ["Era la [-*-]Mareas[-*-] de siempre."]
        );
    }
}

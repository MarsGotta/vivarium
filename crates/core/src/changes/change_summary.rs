//! What changed between two states of a text, told in one count, for a line of a list: «2 párrafos nuevos», «1 frase menos»,
//! «cambia un dato».

use std::collections::BTreeMap;

use crate::changes::text_changes::changed_fields;
use crate::front::frontmatter::split;

/// The one thing a list says of a change to a text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeSummary {
    NewParagraphs(u32),
    FewerParagraphs(u32),
    NewSentences(u32),
    FewerSentences(u32),
    /// Paragraphs that say something else in as many sentences.
    Rewritten(u32),
    /// Only its data at the top changed.
    Data(u32),
}

/// What `of` holds and `against` does not, counting repeats.
fn only<'a>(of: &[&'a str], against: &[&str]) -> Vec<&'a str> {
    let mut taken: BTreeMap<&str, usize> = BTreeMap::new();
    for item in against {
        *taken.entry(item).or_default() += 1;
    }
    of.iter()
        .copied()
        .filter(|item| match taken.get_mut(item) {
            Some(left) if *left > 0 => {
                *left -= 1;
                false
            }
            _ => true,
        })
        .collect()
}

fn paragraphs(body: &str) -> Vec<&str> {
    body.split("\n\n")
        .map(str::trim)
        .filter(|paragraph| !paragraph.is_empty())
        .collect()
}

/// How many sentences a paragraph has: its ends of sentence, and what is left after the last.
fn sentences(paragraph: &str) -> usize {
    let mut ends = 0;
    let mut open = false;
    let mut letters = paragraph.chars().peekable();
    while let Some(letter) = letters.next() {
        let ends_here = matches!(letter, '.' | '?' | '!' | '…')
            && letters.peek().is_none_or(|next| {
                !next.is_alphanumeric() && !matches!(next, '.' | '?' | '!' | '…')
            });
        if ends_here && open {
            ends += 1;
            open = false;
        } else if letter.is_alphanumeric() {
            open = true;
        }
    }
    ends + usize::from(open)
}

fn count(of: usize) -> u32 {
    u32::try_from(of).unwrap_or(u32::MAX)
}

/// How what was rewritten reads: in fewer sentences, in more, or in as many.
fn rewritten(gone: &[&str], came: &[&str]) -> ChangeSummary {
    let was: usize = gone.iter().map(|text| sentences(text)).sum();
    let is: usize = came.iter().map(|text| sentences(text)).sum();
    match is.cmp(&was) {
        std::cmp::Ordering::Less => ChangeSummary::FewerSentences(count(was - is)),
        std::cmp::Ordering::Greater => ChangeSummary::NewSentences(count(is - was)),
        std::cmp::Ordering::Equal => ChangeSummary::Rewritten(count(came.len())),
    }
}

/// What to say of the change from `before` to `after`; none when neither its text nor its data changed.
#[must_use]
pub fn change_summary(before: &str, after: &str) -> Option<ChangeSummary> {
    let (old, new) = (split(before), split(after));
    let (was, is) = (paragraphs(old.body), paragraphs(new.body));
    let (gone, came) = (only(&was, &is), only(&is, &was));
    if came.len() > gone.len() {
        return Some(ChangeSummary::NewParagraphs(count(came.len() - gone.len())));
    }
    if gone.len() > came.len() {
        return Some(ChangeSummary::FewerParagraphs(count(
            gone.len() - came.len(),
        )));
    }
    if !came.is_empty() {
        return Some(rewritten(&gone, &came));
    }
    let data = changed_fields(old.front, new.front).len();
    (data > 0).then(|| ChangeSummary::Data(count(data)))
}

/// The new paragraphs of a text two devices changed in different places, each with whether it came from the other side.
#[must_use]
pub fn joined_paragraphs<'a>(
    base: &str,
    ours: &str,
    theirs: &str,
    joined: &'a str,
) -> Vec<(bool, &'a str)> {
    let body = |text| paragraphs(split(text).body);
    let (mine, yours) = (body(ours), body(theirs));
    only(
        &paragraphs(split(joined).body),
        &paragraphs(split(base).body),
    )
    .into_iter()
    .filter_map(
        |paragraph| match (mine.contains(&paragraph), yours.contains(&paragraph)) {
            (false, true) => Some((true, paragraph)),
            (true, false) => Some((false, paragraph)),
            _ => None,
        },
    )
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str =
        "---\ncolour: blue\n---\n\nIris waits. Nora does not.\n\nThe lamp stays off.\n";

    fn after(from: &str, to: &str) -> Option<ChangeSummary> {
        change_summary(TEXT, &TEXT.replace(from, to))
    }

    #[test]
    fn e126_a_change_says_what_it_added_or_took() {
        let added = "off.\n\nA boat.\n\nAnother.\n";
        assert_eq!(
            after("off.\n", added),
            Some(ChangeSummary::NewParagraphs(2))
        );
        assert_eq!(
            after("\n\nThe lamp stays off.", ""),
            Some(ChangeSummary::FewerParagraphs(1))
        );
        assert_eq!(
            after(" Nora does not.", ""),
            Some(ChangeSummary::FewerSentences(1))
        );
        assert_eq!(
            after("waits.", "waits. Theo too."),
            Some(ChangeSummary::NewSentences(1))
        );
        assert_eq!(after("off.", "on."), Some(ChangeSummary::Rewritten(1)));
        assert_eq!(after("blue", "grey"), Some(ChangeSummary::Data(1)));
        assert_eq!(
            after("colour: blue", "colours:\n  - blue\n  - grey"),
            Some(ChangeSummary::Data(2)),
            "one that went and one that came, whatever lines they take"
        );
        assert_eq!(change_summary(TEXT, TEXT), None);
    }

    #[test]
    fn e126_a_mark_that_ends_no_sentence_is_not_counted() {
        assert_eq!(sentences("Version 3.5 is here... Is it?! Yes"), 3);
        assert_eq!(sentences(""), 0);
    }

    #[test]
    fn e123_each_joined_paragraph_says_which_side_it_came_from() {
        let base = "One.\n\nTwo.\n";
        let joined = joined_paragraphs(
            base,
            "Mine.\n\nTwo.\n",
            "One.\n\nTheirs.\n",
            "Mine.\n\nTheirs.\n",
        );
        assert_eq!(joined, [(false, "Mine."), (true, "Theirs.")]);
    }
}

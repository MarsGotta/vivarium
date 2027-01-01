//! Where the parts of a text begin and end.

use super::{Marked, Place, Run, marked_chars, run_of};
use crate::base::lines::BLANKS;

/// Whether a text says nothing: it is empty, or all of it is blanks and line breaks that neither link
/// anywhere nor are code.
pub(crate) fn is_silent(runs: &[Run]) -> bool {
    let is_silent = |ch: char| BLANKS.contains(&ch) || matches!(ch, '\n' | '\r');
    runs.iter().all(|run| {
        run.text.is_empty() || (run.link.is_none() && !run.code && run.text.chars().all(is_silent))
    })
}

/// The text with the spaces every file gives back in `place`: none at its ends nor before a line break, which outside
/// verse is one. In verse no line at its ends is empty, and the spaces that indent the first one stay.
pub(crate) fn settled(runs: &[Run], place: Place) -> Vec<Run> {
    let mut chars: Vec<Marked> = Vec::new();
    for (ch, marks) in marked_chars(runs) {
        let ch = match ch {
            '\n' if place.is_verse() => {
                while chars.pop_if(|last| is_space(last)).is_some() {}
                ch
            }
            '\n' | '\r' => ' ',
            _ => ch,
        };
        chars.push((ch, marks));
    }
    let is_edge = |ch: &Marked| is_space(ch) || is_break(ch);
    while chars.pop_if(|last| is_edge(last)).is_some() {}
    let edge = chars.iter().take_while(|ch| is_edge(ch)).count();
    let start = if place.is_verse() {
        chars[..edge]
            .iter()
            .rposition(is_break)
            .map_or(0, |at| at + 1)
    } else {
        edge
    };
    runs_from(&chars[start..])
}

fn is_space((ch, _): &Marked) -> bool {
    BLANKS.contains(ch)
}

/// The stanzas a verse paragraph's text holds: the parts a blank line separates, each with the line
/// breaks at its ends taken off but the spaces that indent its first line kept. Text with no line
/// break is the one stanza it is, as it stands.
pub(crate) fn stanzas(runs: &[Run]) -> Vec<Vec<Run>> {
    let chars = marked_chars(runs);
    if !chars.iter().any(is_break) {
        return vec![runs.to_vec()];
    }
    let lines: Vec<&[Marked]> = chars.split_inclusive(is_break).collect();
    lines
        .split(|line| line.iter().all(|ch| is_space(ch) || is_break(ch)))
        .filter(|stanza| !stanza.is_empty())
        .map(|stanza| {
            let mut chars = stanza.concat();
            chars.pop_if(|last| is_break(last));
            runs_from(&chars)
        })
        .collect()
}

fn is_break((ch, _): &Marked) -> bool {
    *ch == '\n'
}

fn runs_from(chars: &[Marked]) -> Vec<Run> {
    chars
        .chunk_by(|a, b| a.1 == b.1)
        .map(|group| run_of(group.iter().map(|(ch, _)| *ch).collect(), &group[0].1))
        .collect()
}

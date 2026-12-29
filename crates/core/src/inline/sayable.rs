//! The marks Markdown can say. The editor lets a mark begin and end anywhere, on a space or on a comma glued to the word before,
//! and Markdown does not. What the author wrote is saved all the same: every word, with its marks where they can be.

use super::{Run, is_space, left_flanking, normalize, right_flanking};
use crate::error::EditError;

/// Writes `wanted` as it is or, when that does not read back, with the marks it can carry.
pub(super) fn written(
    wanted: &[Run],
    write: impl Fn(&[Run]) -> Result<String, EditError>,
) -> Result<String, EditError> {
    let wanted = normalize(wanted);
    write(&wanted).or_else(|_| {
        let said = sayable(&wanted);
        write(&said)
            .or_else(|_| write(&joined(&said)))
            .or_else(|_| write(&unmarked(&said)))
    })
}

/// The runs with their emphasis only where Markdown can put it: not on a space at its edge, nor on a sign at its edge that is
/// glued to a letter outside.
fn sayable(runs: &[Run]) -> Vec<Run> {
    let mut out = Vec::new();
    for (at, run) in runs.iter().enumerate() {
        let before = at.checked_sub(1).and_then(|before| runs.get(before));
        let before = beside(before, |text| text.chars().next_back());
        let after = beside(runs.get(at + 1), |text| text.chars().next());
        out.extend(freed(run, before, after));
    }
    normalize(&out)
}

/// The character a neighbour puts beside a mark: its own, or the sign of its mark.
fn beside(run: Option<&Run>, edge: fn(&str) -> Option<char>) -> Option<char> {
    let found = run.and_then(|run| edge(&run.text));
    let marked = run.is_some_and(|run| !run.marks().is_plain());
    if marked && !is_space(found) {
        Some('*')
    } else {
        found
    }
}

/// One run in up to three: what its emphasis cannot open on, what it holds, and what it cannot close on.
fn freed(run: &Run, before: Option<char>, after: Option<char>) -> [Run; 3] {
    let whole = |run: Run| [Run::plain(""), run, Run::plain("")];
    if run.text.trim().is_empty() {
        return whole(Run::plain(&run.text));
    }
    if !(emphasized(run) || run.code) {
        return whole(run.clone());
    }
    // Inside a link the marks stand against its brackets.
    let (before, after) = match run.link {
        Some(_) => (Some('['), Some(']')),
        None => (before, after),
    };
    let opens = opening(&run.text, run.code, before);
    let closes = opens + closing(&run.text[opens..], run.code, after);
    let held = Run {
        text: run.text[opens..closes].to_owned(),
        ..run.clone()
    };
    [
        Run::plain(&run.text[..opens]),
        held,
        Run::plain(&run.text[closes..]),
    ]
}

/// The first byte of `text` a mark can open on, with `before` outside it.
fn opening(text: &str, code: bool, mut before: Option<char>) -> usize {
    for (at, ch) in text.char_indices() {
        if left_flanking(before, Some(shown(ch, code))) {
            return at;
        }
        before = Some(ch);
    }
    text.len()
}

/// The byte of `text` a mark can close at, with `after` outside it.
fn closing(text: &str, code: bool, mut after: Option<char>) -> usize {
    for (at, ch) in text.char_indices().rev() {
        if right_flanking(Some(shown(ch, code)), after) {
            return at + ch.len_utf8();
        }
        after = Some(ch);
    }
    0
}

/// What stands against the mark: the character, or the tick of the code it is in.
fn shown(ch: char, code: bool) -> char {
    if code && !ch.is_whitespace() { '`' } else { ch }
}

fn emphasized(run: &Run) -> bool {
    run.bold || run.italic || run.strike
}

/// The runs with one emphasis for those that touch: two that differ, one right after the other, read as one or as none.
fn joined(runs: &[Run]) -> Vec<Run> {
    let mut out: Vec<Run> = Vec::new();
    for run in runs {
        let mut run = run.clone();
        if let Some(last) = out
            .last()
            .filter(|last| emphasized(last) && emphasized(&run))
        {
            (run.bold, run.italic, run.strike) = (last.bold, last.italic, last.strike);
        }
        out.push(run);
    }
    normalize(&out)
}

/// The words with their links and their code, and no emphasis.
fn unmarked(runs: &[Run]) -> Vec<Run> {
    let quiet = |run: &Run| Run {
        code: run.code,
        link: run.link.clone(),
        ..Run::plain(&run.text)
    };
    normalize(&runs.iter().map(quiet).collect::<Vec<_>>())
}

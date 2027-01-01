//! The marks Markdown can say. The editor lets a mark begin and end anywhere, on a space or on a comma glued to the word before,
//! and Markdown does not. What the author wrote is saved all the same: every word, with its marks where they can be.

use super::{Breaks, serialize};
use crate::text::inline::{
    Place, Run, is_space, left_flanking, normalize, right_flanking, settled,
};

/// Writes `wanted` as it is or, when that does not read back, in the nearest way that does.
///
/// A save of the same again writes over what this one gave, and writing over a text can say marks that writing it afresh
/// cannot. `over` does that now: the next save moves nothing, and fewer marks are lost.
pub(super) fn written(
    wanted: &[Run],
    place: Place,
    write: impl Fn(&[Run]) -> Option<String>,
    over: impl Fn(&str, &[Run]) -> Option<String>,
) -> String {
    let wanted = normalize(wanted);
    write(&wanted).unwrap_or_else(|| {
        let near = nearest(&wanted, place, write);
        over(&near, &wanted).unwrap_or(near)
    })
}

/// `wanted` with the marks it can carry, then with the spaces it can, and at the last with its words alone.
fn nearest(wanted: &[Run], place: Place, write: impl Fn(&[Run]) -> Option<String>) -> String {
    write(&sayable(wanted, SIGN)).unwrap_or_else(|| {
        let settled = settled(wanted, place);
        let words: String = settled.iter().map(|run| run.text.as_str()).collect();
        let said = sayable(&settled, SIGN);
        let parted = sayable(&settled, None);
        let (joined, unmarked) = (joined(&said), unmarked(&said));
        [settled, said, parted, joined, unmarked]
            .iter()
            .find_map(|runs| write(runs))
            .unwrap_or_else(|| serialize(&[Run::plain(&words)], &Breaks::new(), place))
    })
}

/// What stands for the sign of a mark.
const SIGN: Option<char> = Some('*');

/// The runs with their emphasis only where Markdown can put it: not on a space at its edge, nor on a sign at its edge that is
/// glued to a letter outside. And with each link to an address it can hold. `touching` is what an emphasis puts beside the one
/// that touches it: its sign, or nothing when both are read as one sign and what counts is the letter beyond.
fn sayable(runs: &[Run], touching: Option<char>) -> Vec<Run> {
    let runs: Vec<Run> = runs.iter().map(addressed).collect();
    let mut out = Vec::new();
    for (at, run) in runs.iter().enumerate() {
        let before = at.checked_sub(1).and_then(|before| runs.get(before));
        let before = beside(before, |text| text.chars().next_back(), touching);
        let after = beside(runs.get(at + 1), |text| text.chars().next(), touching);
        out.extend(freed(run, before, after));
    }
    normalize(&out)
}

/// The run with its link to the same address in signs a link can hold, or without it when the address is empty.
fn addressed(run: &Run) -> Run {
    let written = |url: &String| {
        let signs = url.chars().map(|ch| match ch {
            '<' | '>' => format!("%{:02X}", u32::from(ch)),
            _ if ch.is_control() => String::new(),
            _ => ch.to_string(),
        });
        signs.collect::<String>()
    };
    Run {
        link: run.link.as_ref().map(written).filter(|url| !url.is_empty()),
        ..run.clone()
    }
}

/// The character a neighbour puts beside a mark: its own, or the sign of its mark.
fn beside(
    run: Option<&Run>,
    edge: fn(&str) -> Option<char>,
    touching: Option<char>,
) -> Option<char> {
    let run = run?;
    let found = edge(&run.text);
    if run.code || (run.link.is_some() && !is_space(found)) {
        SIGN
    } else if emphasized(run) && !is_space(found) {
        touching.or(found)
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
    if !emphasized(run) {
        return whole(run.clone());
    }
    // Inside a link the marks stand against its brackets.
    let (before, after) = match run.link {
        Some(_) => (Some('['), Some(']')),
        None => (before, after),
    };
    if run.code {
        // The ticks stand against the mark, whatever the code says.
        let tick = Some('`');
        let holds = left_flanking(before, tick) && right_flanking(tick, after);
        return whole(if holds { run.clone() } else { quiet(run) });
    }
    let opens = opening(&run.text, before);
    let closes = opens + closing(&run.text[opens..], after);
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
fn opening(text: &str, mut before: Option<char>) -> usize {
    for (at, ch) in text.char_indices() {
        if left_flanking(before, Some(ch)) {
            return at;
        }
        before = Some(ch);
    }
    text.len()
}

/// The byte of `text` a mark can close at, with `after` outside it.
fn closing(text: &str, mut after: Option<char>) -> usize {
    for (at, ch) in text.char_indices().rev() {
        if right_flanking(Some(ch), after) {
            return at + ch.len_utf8();
        }
        after = Some(ch);
    }
    0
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
    normalize(&runs.iter().map(quiet).collect::<Vec<_>>())
}

/// The run without its emphasis.
fn quiet(run: &Run) -> Run {
    Run {
        code: run.code,
        link: run.link.clone(),
        ..Run::plain(&run.text)
    }
}

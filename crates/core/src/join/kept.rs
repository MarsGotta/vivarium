//! The last look at a joined body: no word a side has leaves that side's way out of the join unless the other side took it out
//! where this one changed nothing.

use std::collections::BTreeMap;

use super::{JoinSide, Piece};

/// How many times each word is written.
type Words<'a> = BTreeMap<&'a str, usize>;

fn add<'a>(words: &mut Words<'a>, text: &'a str) {
    for word in text.split(|ch: char| !ch.is_alphanumeric()) {
        if !word.is_empty() {
            *words.entry(word).or_default() += 1;
        }
    }
}

fn of<'a>(lines: &[&'a str]) -> Words<'a> {
    let mut words = Words::new();
    for &line in lines {
        add(&mut words, line);
    }
    words
}

/// Whether the joined pieces hold, for each side, every word that side has but for the ones the other took out of the text. A word
/// the other side still writes, though somewhere else or in other company, has not been taken out.
pub(super) fn holds_both(base: &[&str], sides: [&[&str]; 2], pieces: &[Piece]) -> bool {
    let was = of(base);
    let words = sides.map(of);
    [JoinSide::Ours, JoinSide::Theirs]
        .into_iter()
        .enumerate()
        .all(|(at, side)| {
            let kept = settled(pieces, side);
            words[at].iter().all(|(word, &count)| {
                let has = |words: &Words<'_>| words.get(word).copied().unwrap_or_default();
                let taken_out = has(&was).saturating_sub(has(&words[1 - at]));
                has(&kept) >= count.saturating_sub(taken_out)
            })
        })
}

/// The words of the joined pieces with what `side` says in the passages.
fn settled(pieces: &[Piece], side: JoinSide) -> Words<'_> {
    let mut words = Words::new();
    for piece in pieces {
        let text = match (piece, side) {
            (Piece::Same(text), _) => text,
            (Piece::Both(passage), JoinSide::Ours) => &passage.ours,
            (Piece::Both(passage), JoinSide::Theirs) => &passage.theirs,
        };
        add(&mut words, text);
    }
    words
}

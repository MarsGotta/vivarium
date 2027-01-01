//! Where each passage that waits for a choice stands in the file as it is now, which may have been written in since the question.

use std::ops::Range;

use super::{JoinSide, Joined, Piece, line_changes, lines_of};
use crate::base::diff::Change;

/// One passage in the file as it is now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placed {
    /// Its lines, in bytes of that text.
    pub range: Range<usize>,
    /// Whether those lines say something else than the version the file held when it was asked.
    pub written: bool,
}

impl Joined {
    /// Where each passage stands in `current`, the file that held the first side of each when the question was asked. What was
    /// written over a passage since is part of it; what was written beside it is not.
    #[must_use]
    pub fn places_in(&self, current: &str) -> Vec<Placed> {
        let asked = self.settled(JoinSide::Ours);
        let (old, new) = (lines_of(&asked), lines_of(current));
        let changes = line_changes(&old, &new);
        let starts = starts_of(&new);
        self.ranges(asked.len())
            .into_iter()
            .map(|range| {
                let lines = lines_between(&old, &range);
                let found = moved(&changes, lines.clone());
                Placed {
                    written: old[lines].concat() != new[found.clone()].concat(),
                    range: starts[found.start]..starts[found.end],
                }
            })
            .collect()
    }

    /// The bytes of each passage in the text that holds the first side of all of them.
    fn ranges(&self, length: usize) -> Vec<Range<usize>> {
        let mut at = 0;
        let mut found = Vec::new();
        for piece in &self.pieces {
            match piece {
                Piece::Same(text) => at += text.len(),
                Piece::Both(passage) => {
                    let end = at + passage.ours.len();
                    found.push(at.min(length)..end.min(length));
                    at = end;
                }
            }
        }
        found
    }
}

/// Where each line starts, and where the last one ends.
fn starts_of(lines: &[&str]) -> Vec<usize> {
    let mut at = 0;
    let mut starts = vec![0];
    for line in lines {
        at += line.len();
        starts.push(at);
    }
    starts
}

/// The lines that hold the bytes of `range`, which begins and ends with a line.
fn lines_between(lines: &[&str], range: &Range<usize>) -> Range<usize> {
    let starts = starts_of(lines);
    let at = |byte: usize| {
        starts
            .partition_point(|&start| start < byte)
            .min(lines.len())
    };
    at(range.start)..at(range.end)
}

/// The lines of the new text that stand where `lines` of the old one did, with all of every change that reaches into them.
fn moved(changes: &[Change], lines: Range<usize>) -> Range<usize> {
    let reaches = |change: &Change| change.old.start < lines.end && change.old.end > lines.start;
    let (mut start, mut end) = (lines.start, lines.end);
    for change in changes.iter().filter(|change| reaches(change)) {
        start = start.min(change.old.start);
        end = end.max(change.old.end);
    }
    // Lines added at the very start or end of the passage stand beside it.
    let before = changes.iter().take_while(|change| change.old.end <= start);
    let through = changes
        .iter()
        .take_while(|change| change.old.start < end && change.old.end <= end);
    let from = before
        .last()
        .map_or(start, |last| last.new.end + (start - last.old.end));
    let to = through
        .last()
        .map_or(end, |last| last.new.end + (end - last.old.end));
    from..to.max(from)
}

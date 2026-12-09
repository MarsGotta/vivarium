//! Where two sequences differ, as the few stretches that changed and not as one stretch from the
//! first difference to the last. Everything between two stretches is the same in both, so a caller
//! that keeps the original bytes of what is the same keeps them between two edits too.

use std::ops::Range;

/// One stretch that changed: the items `old` of the first sequence became the items `new` of the
/// second. Either may be empty (an insertion or a deletion).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Change {
    pub(crate) old: Range<usize>,
    pub(crate) new: Range<usize>,
}

/// The stretches that changed between `old` and `new`, in order, or nothing when they differ by
/// more than `limit` insertions and deletions (a text rewritten from end to end has no use for them).
///
/// This is the shortest-edit-script search of Myers: its cost grows with the number of differences,
/// not with the length of the text.
pub(crate) fn changes<T: PartialEq>(old: &[T], new: &[T], limit: usize) -> Option<Vec<Change>> {
    let prefix = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    let suffix = old[prefix..]
        .iter()
        .rev()
        .zip(new[prefix..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    let (old_mid, new_mid) = (
        &old[prefix..old.len() - suffix],
        &new[prefix..new.len() - suffix],
    );
    let trace = search(old_mid, new_mid, limit)?;
    let matches = matched(&trace, old_mid.len(), new_mid.len());
    Some(gaps(&matches, old_mid.len(), new_mid.len(), prefix))
}

/// For each number of differences `d`, how far along each diagonal the search had got before step `d`.
fn search<T: PartialEq>(old: &[T], new: &[T], limit: usize) -> Option<Vec<Vec<isize>>> {
    let max = (old.len() + new.len()).min(limit);
    let reach = to_isize(max);
    let mut furthest = vec![0_isize; 2 * max + 2];
    let mut trace = Vec::new();
    for d in 0..=reach {
        trace.push(furthest.clone());
        for k in (-d..=d).step_by(2) {
            let (x, y) = follow(old, new, start(&furthest, k, d, reach), k);
            furthest[slot(k, reach)] = x;
            if index(x) >= old.len() && index(y) >= new.len() {
                return Some(trace);
            }
        }
    }
    None
}

/// Whether the shortest script reaches diagonal `k` in step `d` by an insertion (moving down) and not a deletion.
fn goes_down(furthest: &[isize], k: isize, d: isize, reach: isize) -> bool {
    k == -d || (k != d && furthest[slot(k - 1, reach)] < furthest[slot(k + 1, reach)])
}

/// How far along the old sequence diagonal `k` starts in step `d`.
fn start(furthest: &[isize], k: isize, d: isize, reach: isize) -> isize {
    if goes_down(furthest, k, d, reach) {
        furthest[slot(k + 1, reach)]
    } else {
        furthest[slot(k - 1, reach)] + 1
    }
}

/// Follows the run of equal items that begins at `x` on diagonal `k`, and returns where it ends.
fn follow<T: PartialEq>(old: &[T], new: &[T], mut x: isize, k: isize) -> (isize, isize) {
    let mut y = x - k;
    while index(x) < old.len() && index(y) < new.len() && old[index(x)] == new[index(y)] {
        x += 1;
        y += 1;
    }
    (x, y)
}

/// The pairs `(i, j)` with `old[i] == new[j]` that the shortest script keeps, in order.
fn matched(trace: &[Vec<isize>], n: usize, m: usize) -> Vec<(usize, usize)> {
    let reach = to_isize((trace[0].len() - 2) / 2);
    let (mut x, mut y) = (to_isize(n), to_isize(m));
    let mut pairs = Vec::new();
    for (d, furthest) in trace.iter().enumerate().rev() {
        let d = to_isize(d);
        let k = x - y;
        let down =
            k == -d || (k != d && furthest[slot(k - 1, reach)] < furthest[slot(k + 1, reach)]);
        let previous = if down { k + 1 } else { k - 1 };
        let (before_x, before_y) = (
            furthest[slot(previous, reach)],
            furthest[slot(previous, reach)] - previous,
        );
        while x > before_x && y > before_y {
            x -= 1;
            y -= 1;
            pairs.push((index(x), index(y)));
        }
        (x, y) = (before_x, before_y);
    }
    pairs.reverse();
    pairs
}

/// What lies between the matches, and before the first and after the last, as changes.
fn gaps(matches: &[(usize, usize)], n: usize, m: usize, shift: usize) -> Vec<Change> {
    let mut out = Vec::new();
    let (mut at_old, mut at_new) = (0, 0);
    for &(i, j) in matches.iter().chain(std::iter::once(&(n, m))) {
        if i > at_old || j > at_new {
            out.push(Change {
                old: shift + at_old..shift + i,
                new: shift + at_new..shift + j,
            });
        }
        (at_old, at_new) = (i + 1, j + 1);
    }
    out
}

fn to_isize(n: usize) -> isize {
    isize::try_from(n).unwrap_or(isize::MAX)
}

fn index(n: isize) -> usize {
    usize::try_from(n).unwrap_or(0)
}

fn slot(k: isize, reach: isize) -> usize {
    index(k + reach)
}

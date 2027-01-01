//! Joining two texts that were changed apart, over the one both started from: what a phone and its Mac do with a part she wrote in on
//! both. Changes to different paragraphs always join, whatever lies between them. Inside one paragraph (a stanza, a list, a table)
//! changes to its lines join when a line neither side touched keeps them apart. The front matter joins by its keys. What is
//! left is a passage both sides changed, and only that is for the author to choose.
//!
//! Every byte neither side changed stays as it was: the line endings, the spaces at the end of a line, the blank lines and a last
//! line that does not end. Swapping the two sides gives the same text.

mod blocks;
mod front;
mod items;
mod kept;
mod place;
pub(crate) mod similar;

pub use place::Placed;

use std::ops::Range;

use crate::base::diff::{Change, changes};
use crate::front::frontmatter::split;

/// How many lines two texts may differ by before the stretch between their first and last difference counts as one change.
const MOST_DIFFERENCES: usize = 1_500;

/// One of the two texts joined.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JoinSide {
    /// The first one given.
    Ours,
    /// The second one given.
    Theirs,
}

/// A stretch of the joined text.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Piece {
    /// What both sides agree on, or only one of them changed.
    Same(String),
    /// What both changed, each in its own way.
    Both(Contested),
}

/// A passage both sides changed, each in its own way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Contested {
    /// What it said where both started; empty when each side added its own.
    pub base: String,
    /// What the first side says.
    pub ours: String,
    /// What the second side says.
    pub theirs: String,
}

/// Two texts joined: the text with the changes of both, but for the passages both changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Joined {
    pieces: Vec<Piece>,
    /// The last line of the text does not end, as neither side's change says otherwise.
    open_end: bool,
    /// How many of the passages are in the front matter, which holds one value of each.
    in_front: usize,
}

impl Joined {
    /// The joined text, when no passage waits for a choice.
    #[must_use]
    pub fn whole(&self) -> Option<String> {
        self.passages()
            .is_empty()
            .then(|| self.settled(JoinSide::Ours))
    }

    /// Whether taking both sides really keeps both: the front matter holds one value of each property.
    #[must_use]
    pub fn keeps_both(&self) -> bool {
        self.in_front == 0
    }

    /// The passages both sides changed, in the order of the text.
    #[must_use]
    pub fn passages(&self) -> Vec<&Contested> {
        self.pieces
            .iter()
            .filter_map(|piece| match piece {
                Piece::Both(passage) => Some(passage),
                Piece::Same(_) => None,
            })
            .collect()
    }

    /// The joined text with what `side` says in the passages both changed. Everything else stays from both.
    #[must_use]
    pub fn settled(&self, side: JoinSide) -> String {
        let text: String = self
            .pieces
            .iter()
            .map(|piece| match (piece, side) {
                (Piece::Same(text), _) => text.as_str(),
                (Piece::Both(passage), JoinSide::Ours) => &passage.ours,
                (Piece::Both(passage), JoinSide::Theirs) => &passage.theirs,
            })
            .collect();
        self.ended(text)
    }

    /// The joined text with both versions of each passage, the first side's and then the other's. The front matter holds one value
    /// of each thing, so there the first side's stays.
    #[must_use]
    pub fn settled_both(&self) -> String {
        let mut passage_at = 0;
        let mut text = String::new();
        for piece in &self.pieces {
            match piece {
                Piece::Same(same) => text.push_str(same),
                Piece::Both(passage) => {
                    text.push_str(&passage.ours);
                    if passage_at >= self.in_front {
                        push_after(&mut text, &passage.theirs);
                    }
                    passage_at += 1;
                }
            }
        }
        self.ended(text)
    }

    fn ended(&self, mut text: String) -> String {
        if self.open_end {
            let kept = without_line_end(&text).len();
            text.truncate(kept);
        }
        text
    }
}

/// Puts `next` after what is there, with a blank line between.
fn push_after(text: &mut String, next: &str) {
    if next.trim().is_empty() {
        return;
    }
    if !text.is_empty() && !text.ends_with("\n\n") {
        text.push_str(line_end(text));
    }
    text.push_str(next);
}

/// Joins `ours` and `theirs`, both changed from `base`.
#[must_use]
pub fn join_texts(base: &str, ours: &str, theirs: &str) -> Joined {
    join(base, ours, theirs, false)
}

/// As [`join_texts`], with the lists of the front matter joined thing by thing: a root's or a template's properties, its
/// connections and its sources.
#[must_use]
pub fn join_by_property(base: &str, ours: &str, theirs: &str) -> Joined {
    join(base, ours, theirs, true)
}

/// What one version of a file said, under the name its history knows it by.
pub type Past = (String, String);

/// The version two sides really start from, when one of them already holds a later one of the other's than `base`: what a device
/// took in by another way is not its own news again. Each side gives its text and what the file said in its versions since
/// `base`, newest first. None when neither holds anything of the other's.
#[must_use]
pub fn later_base<'a>(base: &str, [a, b]: [(&str, &'a [Past]); 2]) -> Option<&'a Past> {
    let held = |text: &str, past: &str| {
        let whole = || join_by_property(base, text, past).whole();
        past != base && (text == past || whole().as_deref() == Some(text))
    };
    let of_b = b.1.iter().find(|(_, past)| held(a.0, past));
    of_b.or_else(|| a.1.iter().find(|(_, past)| held(b.0, past)))
}

fn join(base: &str, ours: &str, theirs: &str, by_items: bool) -> Joined {
    let open_end =
        pick(ends(base), ends(ours), ends(theirs)).is_some_and(|ends| ends == Some(false));
    let (base, ours, theirs) = (closed(base), closed(ours), closed(theirs));
    let (b, o, t) = (split(&base), split(&ours), split(&theirs));
    let mut pieces = front::join(
        (b.bom, b.front),
        (o.bom, o.front),
        (t.bom, t.front),
        by_items,
    );
    let in_front = pieces
        .iter()
        .filter(|piece| matches!(piece, Piece::Both(_)))
        .count();
    pieces.extend(join_body([
        &lines_of(b.body),
        &lines_of(o.body),
        &lines_of(t.body),
    ]));
    Joined {
        pieces: tidy(pieces),
        open_end,
        in_front,
    }
}

/// Lays two texts side by side when nobody knows what both started from: what they share stays, and each place where they differ is a
/// passage to choose.
#[must_use]
pub fn compare_texts(ours: &str, theirs: &str) -> Joined {
    let open_end = [ours, theirs].iter().all(|text| ends(text) == Some(false));
    let (ours, theirs) = (closed(ours), closed(theirs));
    let (o, t) = (lines_of(&ours), lines_of(&theirs));
    let mut pieces = Vec::new();
    let mut at = 0;
    for change in line_changes(&o, &t) {
        pieces.push(Piece::Same(o[at..change.old.start].concat()));
        at = change.old.end;
        pieces.push(both(
            String::new(),
            o[change.old].concat(),
            t[change.new].concat(),
        ));
    }
    pieces.push(Piece::Same(o[at..].concat()));
    Joined {
        pieces: tidy(pieces),
        open_end,
        in_front: 0,
    }
}

fn both(base: String, ours: String, theirs: String) -> Piece {
    Piece::Both(Contested { base, ours, theirs })
}

/// Of a value both sides may have changed, the one to keep; none when each changed it in its own way.
fn pick<T: PartialEq>(base: T, ours: T, theirs: T) -> Option<T> {
    if ours == theirs || theirs == base {
        Some(ours)
    } else if ours == base {
        Some(theirs)
    } else {
        None
    }
}

/// Whether the last line of a text ends; none for an empty text, which has no last line.
fn ends(text: &str) -> Option<bool> {
    (!text.is_empty()).then(|| text.ends_with('\n'))
}

/// The text with its last line ended, so that a line is the same line wherever it stands.
fn closed(text: &str) -> String {
    let mut text = text.to_owned();
    if ends(&text) == Some(false) {
        text.push_str(line_end(&text));
    }
    text
}

fn line_end(text: &str) -> &'static str {
    if text.contains("\r\n") { "\r\n" } else { "\n" }
}

fn without_line_end(text: &str) -> &str {
    text.strip_suffix("\r\n")
        .or_else(|| text.strip_suffix('\n'))
        .unwrap_or(text)
}

fn lines_of(text: &str) -> Vec<&str> {
    text.split_inclusive('\n').collect()
}

fn blank(line: &str) -> bool {
    line.trim().is_empty()
}

/// The pieces with the empty ones gone and what follows itself in one.
fn tidy(pieces: Vec<Piece>) -> Vec<Piece> {
    let mut out: Vec<Piece> = Vec::new();
    for piece in pieces {
        match (out.last_mut(), piece) {
            (_, Piece::Same(text)) if text.is_empty() => {}
            (Some(Piece::Same(before)), Piece::Same(text)) => before.push_str(&text),
            (_, piece) => out.push(piece),
        }
    }
    out
}

/// The stretches of lines that changed, as few as they can be. A stretch that was only added or only taken out is as far down as it can
/// be, so that both sides place the same change at the same place.
fn line_changes<T: PartialEq>(old: &[T], new: &[T]) -> Vec<Change> {
    let found = changes(old, new, MOST_DIFFERENCES).unwrap_or_else(|| one_change(old, new));
    let mut out: Vec<Change> = Vec::new();
    for change in found {
        let from = out.last().map_or(0, |last| last.old.end);
        let change = slid_up(old, new, change, from);
        put(&mut out, change);
    }
    let mut down: Vec<Change> = Vec::new();
    while let Some(change) = out.pop() {
        let to = down.last().map_or(old.len(), |next| next.old.start);
        let mut change = slid_down(old, new, change, to);
        if let Some(next) = down.pop_if(|next| next.old.start == change.old.end) {
            change = Change {
                old: change.old.start..next.old.end,
                new: change.new.start..next.new.end,
            };
        }
        down.push(change);
    }
    down.reverse();
    down
}

/// Adds a change after the others, in one with the last when nothing lies between them.
fn put(out: &mut Vec<Change>, change: Change) {
    match out.last_mut() {
        Some(last) if last.old.end == change.old.start => {
            last.old.end = change.old.end;
            last.new.end = change.new.end;
        }
        _ => out.push(change),
    }
}

/// The items a change only added or only took out; nothing when it did both.
fn alone<'a, T>(old: &'a [T], new: &'a [T], change: &Change) -> &'a [T] {
    match (change.old.is_empty(), change.new.is_empty()) {
        (true, false) => &new[change.new.clone()],
        (false, true) => &old[change.old.clone()],
        _ => &[],
    }
}

fn slid_up<T: PartialEq>(old: &[T], new: &[T], mut change: Change, from: usize) -> Change {
    while change.old.start > from
        && alone(old, new, &change).last() == Some(&old[change.old.start - 1])
    {
        change.old = change.old.start - 1..change.old.end - 1;
        change.new = change.new.start - 1..change.new.end - 1;
    }
    change
}

fn slid_down<T: PartialEq>(old: &[T], new: &[T], mut change: Change, to: usize) -> Change {
    while change.old.end < to && alone(old, new, &change).first() == Some(&old[change.old.end]) {
        change.old = change.old.start + 1..change.old.end + 1;
        change.new = change.new.start + 1..change.new.end + 1;
    }
    change
}

/// Two sequences too different to compare: everything between their first and their last difference.
fn one_change<T: PartialEq>(old: &[T], new: &[T]) -> Vec<Change> {
    let head = old.iter().zip(new).take_while(|(a, b)| a == b).count();
    let tail = old[head..]
        .iter()
        .rev()
        .zip(new[head..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    vec![Change {
        old: head..old.len() - tail,
        new: head..new.len() - tail,
    }]
}

/// A stretch of the base that one side or both changed, with the same stretch of each side.
struct Stretch {
    base: Range<usize>,
    ours: Range<usize>,
    theirs: Range<usize>,
    by_ours: bool,
    by_theirs: bool,
}

/// One side's changes, read in order, with how far its lines have moved from the base's.
struct Reader<'a> {
    changes: &'a [Change],
    at: usize,
    /// Where the base's next line is in this side.
    old: usize,
    new: usize,
}

impl<'a> Reader<'a> {
    fn new(changes: &'a [Change]) -> Self {
        Self {
            changes,
            at: 0,
            old: 0,
            new: 0,
        }
    }

    fn next(&self) -> Option<&'a Change> {
        self.changes.get(self.at)
    }

    /// Where the base's line `line` is in this side, when nothing changed between the last change read and it.
    fn place(&self, line: usize) -> usize {
        self.new + (line - self.old)
    }

    fn pass(&mut self) {
        if let Some(change) = self.changes.get(self.at) {
            (self.old, self.new) = (change.old.end, change.new.end);
            self.at += 1;
        }
    }
}

/// The stretches that changed on either side; changes that touch or cross are one stretch.
fn stretches(ours: &[Change], theirs: &[Change]) -> Vec<Stretch> {
    let (mut o, mut t) = (Reader::new(ours), Reader::new(theirs));
    let mut out = Vec::new();
    while let Some(start) = [o.next(), t.next()]
        .into_iter()
        .flatten()
        .map(|change| change.old.start)
        .min()
    {
        let (from_ours, from_theirs) = (o.place(start), t.place(start));
        let (first_ours, first_theirs) = (o.at, t.at);
        let mut end = start;
        while let Some(reader) = [&mut o, &mut t]
            .into_iter()
            .find(|side| side.next().is_some_and(|change| change.old.start <= end))
        {
            end = end.max(reader.next().map_or(end, |change| change.old.end));
            reader.pass();
        }
        out.push(Stretch {
            base: start..end,
            ours: from_ours..o.place(end),
            theirs: from_theirs..t.place(end),
            by_ours: o.at > first_ours,
            by_theirs: t.at > first_theirs,
        });
    }
    out
}

/// Joins the lines of three texts: line by line when a line neither side touched lies between every two changes, as git does, and by
/// their paragraphs when some have none between them.
fn join_body(texts: [&[&str]; 3]) -> Vec<Piece> {
    let by_lines = join_lines(texts);
    if all_joined(&by_lines) {
        by_lines
    } else {
        blocks::join(texts)
    }
}

fn all_joined(pieces: &[Piece]) -> bool {
    pieces.iter().all(|piece| matches!(piece, Piece::Same(_)))
}

/// Joins lines as git joins them: each stretch only one side changed is that side's, and one both changed is a passage.
fn join_lines([base, ours, theirs]: [&[&str]; 3]) -> Vec<Piece> {
    let (o, t) = (line_changes(base, ours), line_changes(base, theirs));
    let mut pieces = Vec::new();
    let mut at = 0;
    for stretch in stretches(&o, &t) {
        pieces.push(Piece::Same(base[at..stretch.base.start].concat()));
        at = stretch.base.end;
        let (ours, theirs) = (&ours[stretch.ours], &theirs[stretch.theirs]);
        pieces.push(if !stretch.by_theirs || ours == theirs {
            Piece::Same(ours.concat())
        } else if !stretch.by_ours {
            Piece::Same(theirs.concat())
        } else {
            both(base[stretch.base].concat(), ours.concat(), theirs.concat())
        });
    }
    pieces.push(Piece::Same(base[at..].concat()));
    pieces
}

#[cfg(test)]
mod tests;

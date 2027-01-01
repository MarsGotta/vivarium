//! Texts joined by their paragraphs: a paragraph is a run of lines with something in them, and the
//! blank lines between two are kept apart from both, so that taking one out or adding another says nothing of its neighbours.

use std::collections::BTreeMap;
use std::ops::Range;

use super::{Piece, all_joined, blank, both, join_lines, kept, line_changes, line_end, pick};
use crate::base::diff::Change;
use crate::join::similar::{shared_pairs, word_pairs};

/// The most pairs of paragraphs compared word by word in one stretch.
const MOST_PAIRS: usize = 4_096;

const BASE: usize = 0;
const OURS: usize = 1;
const THEIRS: usize = 2;

/// The lines of one text with its paragraphs told apart.
struct Laid<'a> {
    lines: &'a [&'a str],
    blocks: Vec<Range<usize>>,
}

impl<'a> Laid<'a> {
    fn of(lines: &'a [&'a str]) -> Self {
        let mut blocks: Vec<Range<usize>> = Vec::new();
        for (at, line) in lines.iter().enumerate() {
            if blank(line) {
                continue;
            }
            match blocks.last_mut() {
                Some(last) if last.end == at => last.end = at + 1,
                _ => blocks.push(at..at + 1),
            }
        }
        Self { lines, blocks }
    }

    fn block(&self, at: usize) -> &'a [&'a str] {
        &self.lines[self.blocks[at].clone()]
    }

    /// The lines from the first of some paragraphs to the last, with the blank ones between them.
    fn content(&self, blocks: &Range<usize>) -> &'a [&'a str] {
        if blocks.is_empty() {
            return &[];
        }
        &self.lines[self.blocks[blocks.start].start..self.blocks[blocks.end - 1].end]
    }

    /// The lines of some paragraphs that may not follow one another, each with the blank ones after it but for the last.
    fn text(&self, blocks: &[usize]) -> Vec<&'a str> {
        let last = blocks.last();
        let with_gap = blocks.iter().map(|at| {
            let next = self.blocks.get(at + 1).filter(|_| last != Some(at));
            self.blocks[*at].start..next.map_or(self.blocks[*at].end, |next| next.start)
        });
        with_gap
            .flat_map(|lines| self.lines[lines].iter().copied())
            .collect()
    }

    /// The blank lines after paragraph number `seat`, counting from one; zero is the start of the text.
    fn gap(&self, seat: usize) -> String {
        let from = seat.checked_sub(1).map_or(0, |at| self.blocks[at].end);
        let to = self
            .blocks
            .get(seat)
            .map_or(self.lines.len(), |block| block.start);
        self.lines[from..to].concat()
    }
}

/// Which paragraph of each text stands at one end of a piece, counting from one; none where that text has none there.
type Seats = [Option<usize>; 3];

/// Paragraphs of the joined text that are there whatever she chooses, with the paragraph each text has at either end.
struct Fixed {
    pieces: Vec<Piece>,
    left: Seats,
    right: Seats,
}

/// What comes next in the joined text.
enum Slot {
    Fixed(Fixed),
    /// Paragraphs one side changed and the other took out.
    Choice {
        base: String,
        sides: [Vec<Fixed>; 2],
    },
}

/// One side's changes to the paragraphs of the base, read in order.
struct Units {
    changes: Vec<Change>,
    /// The paragraphs it took to another place.
    from: Moves,
    at: usize,
    old: usize,
    new: usize,
}

impl Units {
    fn place(&self, block: usize) -> usize {
        self.new + (block - self.old)
    }

    /// Takes in the changes that start before `end`, and says how far they reach.
    fn reach(&mut self, end: usize) -> Option<usize> {
        let change = self.changes.get(self.at)?;
        if change.old.start >= end {
            return None;
        }
        (self.old, self.new) = (change.old.end, change.new.end);
        self.at += 1;
        Some(change.old.end)
    }

    /// The paragraphs added right before `block`.
    fn added(&mut self, block: usize) -> Range<usize> {
        let from = self.place(block);
        if let Some(change) = self.changes.get(self.at)
            && change.old == (block..block)
        {
            (self.old, self.new) = (block, change.new.end);
            self.at += 1;
        }
        from..self.place(block)
    }
}

/// Joins the lines of the base and of the two sides by their paragraphs. A join that would leave out of one side's way a word that
/// side has is not one: the whole text is then one passage to choose.
pub(super) fn join(texts: [&[&str]; 3]) -> Vec<Piece> {
    let pieces = by_paragraphs(texts);
    let [base, ours, theirs] = texts;
    if kept::holds_both(base, [ours, theirs], &pieces) {
        return pieces;
    }
    passage(base.concat(), &ours.concat(), &theirs.concat())
}

fn by_paragraphs(texts: [&[&str]; 3]) -> Vec<Piece> {
    let laid = texts.map(Laid::of);
    let mut run = Joining {
        ours: units(&laid[BASE], &laid[OURS]),
        theirs: units(&laid[BASE], &laid[THEIRS]),
        laid,
        slots: Vec::new(),
    };
    let count = run.laid[BASE].blocks.len();
    let mut at = 0;
    while at <= count {
        let added = [run.ours.added(at), run.theirs.added(at)];
        run.both_added(added);
        if at == count {
            break;
        }
        at = run.block(at);
    }
    run.write()
}

struct Joining<'a> {
    laid: [Laid<'a>; 3],
    ours: Units,
    theirs: Units,
    slots: Vec<Slot>,
}

/// A paragraph that came to a passage from another place, with its number in the base and in each side that brought it there.
struct Brought {
    was: usize,
    at: [Option<usize>; 2],
}

/// What stands in a passage: what came from another place before the rest of it, the paragraphs of each side that did not, and what
/// came after them.
type Apart = ([Vec<Brought>; 2], [Vec<usize>; 2]);

/// The seats of a range of paragraphs at its first or its last one.
fn seats(ranges: [Option<&Range<usize>>; 3], last: bool) -> Seats {
    ranges.map(|range| {
        range
            .filter(|range| !range.is_empty())
            .map(|range| if last { range.end } else { range.start + 1 })
    })
}

/// The seat of one paragraph of one side.
fn seat_of(side: usize, at: Option<&usize>) -> Seats {
    let mut only = [None; 3];
    only[side] = at.map(|at| at + 1);
    only
}

fn same(lines: &[&str]) -> Vec<Piece> {
    vec![Piece::Same(lines.concat())]
}

/// How many paragraphs two lists share at their start, and then at their end.
fn shared(ours: &[&[&str]], theirs: &[&[&str]]) -> (usize, usize) {
    let head = ours.iter().zip(theirs).take_while(|(a, b)| a == b).count();
    let tail = ours[head..]
        .iter()
        .rev()
        .zip(theirs[head..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    (head, tail)
}

impl Joining<'_> {
    fn fix(&mut self, pieces: Vec<Piece>, ranges: [Option<&Range<usize>>; 3]) {
        self.slots.push(Slot::Fixed(Fixed {
            pieces,
            left: seats(ranges, false),
            right: seats(ranges, true),
        }));
    }

    /// Paragraphs only one side has there, each on its own: one of them may be a paragraph that side took from another place.
    fn fix_alone(&mut self, side: usize, range: &Range<usize>) {
        for at in range.clone() {
            let one = at..at + 1;
            let mut only = [None; 3];
            only[side] = Some(&one);
            self.fix(same(self.laid[side].block(at)), only);
        }
    }

    fn shared(&self, ours: &Range<usize>, theirs: &Range<usize>) -> (usize, usize) {
        let list = |side: usize, range: &Range<usize>| -> Vec<&[&str]> {
            range.clone().map(|at| self.laid[side].block(at)).collect()
        };
        shared(&list(OURS, ours), &list(THEIRS, theirs))
    }

    /// Paragraphs each side added at the same place: the ones both added are there once, and the rest one after the other. Two that say
    /// the same thing in different words are one paragraph written twice, and she chooses.
    fn both_added(&mut self, [ours, theirs]: [Range<usize>; 2]) {
        let (head, tail) = self.shared(&ours, &theirs);
        let cut = |range: &Range<usize>| {
            [
                range.start..range.start + head,
                range.start + head..range.end - tail,
                range.end - tail..range.end,
            ]
        };
        for (ours, theirs) in cut(&ours).into_iter().zip(cut(&theirs)) {
            let (o, t) = (
                self.laid[OURS].content(&ours),
                self.laid[THEIRS].content(&theirs),
            );
            match (o.is_empty(), t.is_empty()) {
                (true, true) => {}
                (false, true) => self.fix_alone(OURS, &ours),
                (true, false) => self.fix_alone(THEIRS, &theirs),
                (false, false) if o == t => {
                    self.fix(same(o), [None, Some(&ours), Some(&theirs)]);
                }
                (false, false) if self.alike(&ours, &theirs) => {
                    self.apart_from_what_came(&(0..0), [&ours, &theirs]);
                }
                (false, false) => {
                    self.fix_alone(OURS, &ours);
                    self.fix_alone(THEIRS, &theirs);
                }
            }
        }
    }

    fn alike(&self, ours: &Range<usize>, theirs: &Range<usize>) -> bool {
        let words = |side: usize, range: &Range<usize>| -> Vec<Vec<String>> {
            let block = |at| word_pairs(&self.laid[side].block(at).concat());
            range.clone().map(block).collect()
        };
        !alike(&words(OURS, ours), &words(THEIRS, theirs)).is_empty()
    }

    /// The base's paragraph `at`, with every other one that a change to it reaches; says the next one.
    fn block(&mut self, at: usize) -> usize {
        let (from_ours, from_theirs) = (self.ours.place(at), self.theirs.place(at));
        let (mut by_ours, mut by_theirs, mut end) = (false, false, at + 1);
        loop {
            if let Some(reached) = self.ours.reach(end) {
                (by_ours, end) = (true, end.max(reached));
            } else if let Some(reached) = self.theirs.reach(end) {
                (by_theirs, end) = (true, end.max(reached));
            } else {
                break;
            }
        }
        let ranges = [
            at..end,
            from_ours..self.ours.place(end),
            from_theirs..self.theirs.place(end),
        ];
        let kept = match (by_ours, by_theirs) {
            (_, false) => Some(OURS),
            (false, true) => Some(THEIRS),
            (true, true) => self.agreed(&ranges),
        };
        match kept {
            Some(side) => self.keep(side, &ranges),
            None => self.contested(&ranges),
        }
        end
    }

    /// The side whose text holds what both did to some paragraphs: both did the same, or one did that and added something.
    fn agreed(&self, ranges: &[Range<usize>; 3]) -> Option<usize> {
        let (ours, theirs) = (&ranges[OURS], &ranges[THEIRS]);
        if self.laid[OURS].content(ours) == self.laid[THEIRS].content(theirs) {
            return Some(OURS);
        }
        let (head, tail) = self.shared(ours, theirs);
        match head + tail {
            0 => None,
            common if common == theirs.len() => Some(OURS),
            common if common == ours.len() => Some(THEIRS),
            _ => None,
        }
    }

    fn keep(&mut self, side: usize, ranges: &[Range<usize>; 3]) {
        if ranges[side].is_empty() {
            return;
        }
        let pieces = same(self.laid[side].content(&ranges[side]));
        self.fix(pieces, ranges.each_ref().map(Some));
    }

    /// Paragraphs each side changed in its own way: joined by their lines when they fit, and what does not for her to choose.
    fn contested(&mut self, ranges: &[Range<usize>; 3]) {
        let texts = [BASE, OURS, THEIRS].map(|side| self.laid[side].content(&ranges[side]));
        if !texts[OURS].is_empty() && !texts[THEIRS].is_empty() {
            let pieces = join_lines(texts);
            if all_joined(&pieces) || ranges.iter().all(|range| range.len() == 1) {
                self.fix(pieces, ranges.each_ref().map(Some));
                return;
            }
        }
        self.apart_from_what_came(&ranges[BASE], [&ranges[OURS], &ranges[THEIRS]]);
    }

    /// A passage for her to choose, but for the paragraphs a side only brought there from another place: those are not hers to choose,
    /// and stay beside it.
    fn apart_from_what_came(&mut self, base: &Range<usize>, sides: [&Range<usize>; 2]) {
        let ([before, after], rest) = self.what_came(base, sides);
        self.bring(before);
        self.waits(base, &rest);
        self.bring(after);
    }

    fn what_came(&self, base: &Range<usize>, [ours, theirs]: [&Range<usize>; 2]) -> Apart {
        let origin =
            |from: &Moves, at: &usize| from.get(at).copied().filter(|was| !base.contains(was));
        let rest = |from: &Moves, range: &Range<usize>| -> Vec<usize> {
            range
                .clone()
                .filter(|at| origin(from, at).is_none())
                .collect()
        };
        let rest = [rest(&self.ours.from, ours), rest(&self.theirs.from, theirs)];
        let mut came: Vec<Brought> = Vec::new();
        for at in ours.clone() {
            came.extend(origin(&self.ours.from, &at).map(|was| Brought {
                was,
                at: [Some(at), None],
            }));
        }
        for at in theirs.clone() {
            let Some(was) = origin(&self.theirs.from, &at) else {
                continue;
            };
            match came.iter_mut().find(|one| one.was == was) {
                Some(both) => both.at[1] = Some(at),
                None => came.push(Brought {
                    was,
                    at: [None, Some(at)],
                }),
            }
        }
        let is_before = |one: &Brought| {
            let side = usize::from(one.at[0].is_none());
            rest[side]
                .first()
                .is_none_or(|first| one.at[side] < Some(*first))
        };
        let (before, after) = came.into_iter().partition(is_before);
        ([before, after], rest)
    }

    /// Paragraphs that came from another place, each on its own; one that both sides brought there is there once, with what each did.
    fn bring(&mut self, came: Vec<Brought>) {
        for Brought { was, at } in came {
            match at {
                [Some(ours), Some(theirs)] => {
                    let texts = [(BASE, was), (OURS, ours), (THEIRS, theirs)];
                    let pieces = join_lines(texts.map(|(side, at)| self.laid[side].block(at)));
                    let (ours, theirs) = (ours..ours + 1, theirs..theirs + 1);
                    self.fix(pieces, [None, Some(&ours), Some(&theirs)]);
                }
                [ours, theirs] => {
                    for (side, at) in [(OURS, ours), (THEIRS, theirs)] {
                        if let Some(at) = at {
                            self.fix_alone(side, &(at..at + 1));
                        }
                    }
                }
            }
        }
    }

    /// What each side made of some paragraphs, for her to choose where it does not fit.
    fn waits(&mut self, base: &Range<usize>, rest: &[Vec<usize>; 2]) {
        let was = self.laid[BASE].content(base);
        let texts = [
            self.laid[OURS].text(&rest[0]),
            self.laid[THEIRS].text(&rest[1]),
        ];
        let [ours, theirs] = texts.each_ref().map(Vec::as_slice);
        let alone = |side: usize| {
            let (text, at) = (&texts[side - 1], &rest[side - 1]);
            (!text.is_empty()).then(|| Fixed {
                pieces: same(text),
                left: seat_of(side, at.first()),
                right: seat_of(side, at.last()),
            })
        };
        let slot = if ours == theirs || theirs == was {
            alone(OURS).map(Slot::Fixed)
        } else if ours == was {
            // What came from another place was all our side did here.
            alone(THEIRS).map(Slot::Fixed)
        } else if let (Some(one), Some(other)) = (alone(OURS), alone(THEIRS)) {
            let seats =
                |at: Option<usize>, one: Seats, other: Seats| [at, one[OURS], other[THEIRS]];
            let edges = (!base.is_empty()).then_some((base.start + 1, base.end));
            Some(Slot::Fixed(Fixed {
                pieces: vec![both(was.concat(), ours.concat(), theirs.concat())],
                left: seats(edges.map(|edges| edges.0), one.left, other.left),
                right: seats(edges.map(|edges| edges.1), one.right, other.right),
            }))
        } else {
            Some(Slot::Choice {
                base: was.concat(),
                sides: [OURS, THEIRS].map(|side| alone(side).into_iter().collect()),
            })
        };
        self.slots.extend(slot);
    }

    // ---- The blank lines ----

    /// The start of the text and its end, as pieces with nothing in them.
    fn ends(&self) -> (Fixed, Fixed) {
        let edge = |seats: Seats| Fixed {
            pieces: Vec::new(),
            left: seats,
            right: seats,
        };
        (
            edge([Some(0); 3]),
            edge(self.laid.each_ref().map(|laid| Some(laid.blocks.len() + 1))),
        )
    }

    /// The blank lines between two pieces of the joined text: what a side that has the one after the other has between them.
    fn gap(&self, before: &Fixed, after: &Fixed) -> String {
        let between = |side: usize| match (before.right[side], after.left[side]) {
            (Some(one), Some(next)) if next == one + 1 => Some(self.laid[side].gap(one)),
            _ => None,
        };
        three_ways([BASE, OURS, THEIRS].map(between)).unwrap_or_else(|| self.new_gap(before, after))
    }

    /// The blank lines between two pieces no side has together: at least one between two paragraphs, and at the edges of the text what
    /// the sides have there.
    fn new_gap(&self, before: &Fixed, after: &Fixed) -> String {
        let (start, finish) = (
            before.right == [Some(0); 3],
            self.ends().1.left == after.left,
        );
        if !start && !finish {
            return self.inner_gap(before, after);
        }
        let edge = |side: usize| {
            let laid = &self.laid[side];
            (!laid.blocks.is_empty()).then(|| laid.gap(if finish { laid.blocks.len() } else { 0 }))
        };
        if start && finish {
            return String::new();
        }
        three_ways([BASE, OURS, THEIRS].map(edge)).unwrap_or_default()
    }

    /// The blank lines a side has after the one piece or before the other, between paragraphs of its own; one, when none has any.
    fn inner_gap(&self, before: &Fixed, after: &Fixed) -> String {
        [OURS, THEIRS]
            .into_iter()
            .flat_map(|side| {
                [before.right[side], after.left[side].map(|seat| seat - 1)]
                    .into_iter()
                    .flatten()
                    .filter(move |seat| (1..self.laid[side].blocks.len()).contains(seat))
                    .map(move |seat| self.laid[side].gap(seat))
            })
            .reduce(wider)
            .unwrap_or_else(|| {
                let first = self.laid.iter().find_map(|laid| laid.lines.first());
                line_end(first.copied().unwrap_or_default()).to_owned()
            })
    }

    fn write(mut self) -> Vec<Piece> {
        let slots = follow_moves(std::mem::take(&mut self.slots));
        let (mut before, finish) = self.ends();
        let mut out = Vec::new();
        let mut choice: Option<(String, [Vec<Fixed>; 2])> = None;
        for slot in slots.into_iter().chain([Slot::Fixed(finish)]) {
            match slot {
                Slot::Choice { base, sides } => {
                    let (text, waiting) = choice.get_or_insert_default();
                    text.push_str(&base);
                    for (waiting, side) in waiting.iter_mut().zip(sides) {
                        waiting.extend(side);
                    }
                }
                Slot::Fixed(mut next) => {
                    match choice.take() {
                        Some((base, sides)) => {
                            let [ours, theirs] = sides.map(|side| self.with(&before, &side, &next));
                            out.extend(passage(base, &ours, &theirs));
                        }
                        None => out.push(Piece::Same(self.gap(&before, &next))),
                    }
                    out.append(&mut next.pieces);
                    before = next;
                }
            }
        }
        out
    }

    /// What stands between two pieces when some paragraphs of one side are there: them, with the blank lines around them.
    fn with(&self, before: &Fixed, between: &[Fixed], after: &Fixed) -> String {
        let mut text = String::new();
        let mut last = before;
        for piece in between {
            text.push_str(&self.gap(last, piece));
            for part in &piece.pieces {
                if let Piece::Same(part) = part {
                    text.push_str(part);
                }
            }
            last = piece;
        }
        text.push_str(&self.gap(last, after));
        text
    }
}

impl Fixed {
    /// The text, when only `side` has it.
    fn only(&self, side: usize) -> Option<&str> {
        let alone = (0..3).all(|other| self.left[other].is_some() == (other == side));
        match self.pieces.as_slice() {
            [Piece::Same(text)] if alone => Some(text),
            _ => None,
        }
    }
}

/// A paragraph one side changed, and the other took out from there and has at another place, goes to that place with what each did to
/// it, and is there once.
fn follow_moves(mut slots: Vec<Slot>) -> Vec<Slot> {
    let mut at = 0;
    while at < slots.len() {
        match moved_to(&slots, at) {
            Some((to, pieces)) => {
                if let Slot::Fixed(there) = &mut slots[to] {
                    there.pieces = pieces;
                }
                slots.remove(at);
            }
            None => at += 1,
        }
    }
    slots
}

/// Where the paragraph that waits at `at` is now on the side that took it out from there, when no other could be it, and what the two
/// sides make of it.
fn moved_to(slots: &[Slot], at: usize) -> Option<(usize, Vec<Piece>)> {
    let Slot::Choice { base, sides } = &slots[at] else {
        return None;
    };
    let (mover, changed) = match sides {
        [ours, theirs] if ours.is_empty() => (OURS, theirs),
        [ours, theirs] if theirs.is_empty() => (THEIRS, ours),
        _ => return None,
    };
    let added = |slot: &Slot| match slot {
        Slot::Fixed(one) => one.only(mover).map(str::to_owned),
        Slot::Choice { .. } => None,
    };
    let added: Vec<(usize, String)> = (0..slots.len())
        .filter_map(|to| Some((to, added(&slots[to])?)))
        .collect();
    let words = word_pairs(base);
    let the_only = |is_it: &dyn Fn(&str) -> bool| {
        let mut found = added.iter().filter(|(_, text)| is_it(text));
        found.next().filter(|_| found.next().is_none())
    };
    let (to, moved) = the_only(&|text| text == base)
        .or_else(|| the_only(&|text| linked(&words, &word_pairs(text)).is_some()))?;
    let kept: String = changed
        .iter()
        .filter_map(|one| one.only(3 - mover))
        .collect();
    let sides = if mover == OURS {
        [moved.as_str(), &kept]
    } else {
        [&kept, moved.as_str()]
    };
    let texts = [base, sides[0], sides[1]].map(super::lines_of);
    Some((*to, join_lines(texts.each_ref().map(Vec::as_slice))))
}

/// A passage with the blank lines both sides have around it left out of it.
fn passage(base: String, ours: &str, theirs: &str) -> Vec<Piece> {
    let (o, t) = (super::lines_of(ours), super::lines_of(theirs));
    let same = |(a, b): &(&&str, &&str)| a == b && blank(a);
    let head = o.iter().zip(&t).take_while(same).count();
    let tail = o[head..]
        .iter()
        .rev()
        .zip(t[head..].iter().rev())
        .take_while(same)
        .count();
    vec![
        Piece::Same(o[..head].concat()),
        both(
            base,
            o[head..o.len() - tail].concat(),
            t[head..t.len() - tail].concat(),
        ),
        Piece::Same(o[o.len() - tail..].concat()),
    ]
}

/// The value two sides leave of one they started from; the wider when each changed it, and the only one when one side has none.
fn three_ways([base, ours, theirs]: [Option<String>; 3]) -> Option<String> {
    match (ours, theirs) {
        (Some(ours), Some(theirs)) => {
            let kept = base.and_then(|base| pick(&base, &ours, &theirs).cloned());
            Some(kept.unwrap_or_else(|| wider(ours, theirs)))
        }
        (one, other) => one.or(other),
    }
}

fn wider(one: String, other: String) -> String {
    let key = |text: &String| (text.matches('\n').count(), text.clone());
    if key(&one) >= key(&other) { one } else { other }
}

// ---- What one side did to the paragraphs ----

/// One side's changes to the base's paragraphs, each as small as it can be told: a paragraph taken out, one changed, some added
/// between two, and the ones split or joined with what they became.
fn units(base: &Laid<'_>, side: &Laid<'_>) -> Units {
    let list = |laid: &Laid<'_>| -> Vec<Vec<String>> {
        (0..laid.blocks.len())
            .map(|at| {
                laid.block(at)
                    .iter()
                    .map(|line| (*line).to_owned())
                    .collect()
            })
            .collect()
    };
    let (old, new) = (list(base), list(side));
    let found: Vec<(Change, Vec<Change>)> = line_changes(&old, &new)
        .into_iter()
        .map(|change| {
            let pairs = rewritten((&old, &new), &change);
            (change, pairs)
        })
        .collect();
    let from = moved((&old, &new), &found);
    let changes = found
        .iter()
        .flat_map(|(change, pairs)| told_apart(change, pairs, &from))
        .collect();
    Units {
        changes,
        from,
        at: 0,
        old: 0,
        new: 0,
    }
}

/// The paragraphs of one change that are still there, reworded, split or joined, with what they became.
fn rewritten((old, new): (&[Vec<String>], &[Vec<String>]), change: &Change) -> Vec<Change> {
    if change.old.len() * change.new.len() > MOST_PAIRS {
        return Vec::new();
    }
    let words = |text: &[Vec<String>]| -> Vec<Vec<String>> {
        text.iter()
            .map(|lines| word_pairs(&lines.concat()))
            .collect()
    };
    let groups = alike(
        &words(&old[change.old.clone()]),
        &words(&new[change.new.clone()]),
    );
    groups
        .into_iter()
        .map(|group| Change {
            old: shifted(&group.old, change.old.start),
            new: shifted(&group.new, change.new.start),
        })
        .collect()
}

/// The paragraphs that one side took to another place, as they were or reworded: the number each has there, with the one it had.
type Moves = BTreeMap<usize, usize>;

/// Finds each paragraph that is gone from its place among the ones that are new at another.
fn moved((old, new): (&[Vec<String>], &[Vec<String>]), found: &[(Change, Vec<Change>)]) -> Moves {
    let rest = |range: fn(&Change) -> &Range<usize>| -> Vec<usize> {
        let all = found.iter().flat_map(|(change, pairs)| {
            let paired = move |at: &usize| pairs.iter().any(|pair| range(pair).contains(at));
            range(change).clone().filter(move |at| !paired(at))
        });
        all.collect()
    };
    let (mut gone, came) = (rest(|change| &change.old), rest(|change| &change.new));
    let mut from = Moves::new();
    for at in &came {
        if let Some(same) = gone.iter().position(|was| old[*was] == new[*at]) {
            from.insert(*at, gone.remove(same));
        }
    }
    let came: Vec<usize> = came
        .into_iter()
        .filter(|at| !from.contains_key(at))
        .collect();
    if gone.len() * came.len() > MOST_PAIRS {
        return from;
    }
    let words = |text: &[Vec<String>], at: usize| word_pairs(&text[at].concat());
    let gone: Vec<(usize, Vec<String>)> = gone.iter().map(|at| (*at, words(old, *at))).collect();
    let came: Vec<(usize, Vec<String>)> = came.iter().map(|at| (*at, words(new, *at))).collect();
    for (at, text) in &came {
        let mut like = gone.iter().filter(|(_, was)| linked(was, text).is_some());
        if let (Some((was, had)), None) = (like.next(), like.next())
            && came
                .iter()
                .all(|(other, text)| other == at || linked(had, text).is_none())
        {
            from.insert(*at, *was);
        }
    }
    from
}

/// A change of some paragraphs to others, told apart: the ones that are still there with what they became, and what stands between them.
fn told_apart(change: &Change, pairs: &[Change], from: &Moves) -> Vec<Change> {
    let mut out = Vec::new();
    let (mut at_old, mut at_new) = (change.old.start, change.new.start);
    for pair in pairs {
        out.extend(unlike(at_old..pair.old.start, at_new..pair.new.start, from));
        (at_old, at_new) = (pair.old.end, pair.new.end);
        out.push(Change {
            old: pair.old.clone(),
            new: pair.new.clone(),
        });
    }
    out.extend(unlike(at_old..change.old.end, at_new..change.new.end, from));
    out
}

fn shifted(range: &Range<usize>, by: usize) -> Range<usize> {
    range.start + by..range.end + by
}

/// The first of these paragraphs that are together and `ours` says yes to.
fn first_run(range: &Range<usize>, ours: impl Fn(&usize) -> bool) -> Range<usize> {
    let start = range.clone().find(&ours).unwrap_or(range.end);
    let end = (start..range.end).find(|at| !ours(at));
    start..end.unwrap_or(range.end)
}

/// Paragraphs that share no words with what took their place. One that went to another place was not rewritten into what is here now,
/// and one that came from another place is not what became of the ones that were here.
fn unlike(old: Range<usize>, new: Range<usize>, from: &Moves) -> Vec<Change> {
    let went = |at: &usize| from.values().any(|was| was == at);
    let stayed = first_run(&old, |at| !went(at));
    let written = first_run(&new, |at| !from.contains_key(at));
    if stayed.is_empty() {
        let added = replaced(old.start..old.start, new.clone());
        return added
            .into_iter()
            .chain(replaced(old, new.end..new.end))
            .collect();
    }
    [
        replaced(old.start..old.start, new.start..written.start),
        replaced(old.start..stayed.start, written.start..written.start),
        replaced(stayed.clone(), written.clone()),
        replaced(stayed.end..old.end, written.end..written.end),
        replaced(old.end..old.end, written.end..new.end),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// Paragraphs written over others: one by one when there are as many, or when they were only taken out, and otherwise all together.
fn replaced(old: Range<usize>, new: Range<usize>) -> Vec<Change> {
    if old.is_empty() && new.is_empty() {
        return Vec::new();
    }
    if !new.is_empty() && old.len() != new.len() {
        return vec![Change { old, new }];
    }
    old.clone()
        .map(|at| {
            let to = new.start + if new.is_empty() { 0 } else { at - old.start };
            Change {
                old: at..at + 1,
                new: to..to + usize::from(!new.is_empty()),
            }
        })
        .collect()
}

/// How much two paragraphs share, when they are the same one rewritten or one is a piece of the other.
fn linked(one: &[String], other: &[String]) -> Option<usize> {
    let common = shared_pairs(one, other);
    (common > 0 && common * 2 >= one.len().min(other.len())).then_some(common)
}

/// What each paragraph of one list shares with each of another, but for the pairs in which both have a better match.
fn links(old: &[Vec<String>], new: &[Vec<String>]) -> Vec<Vec<Option<usize>>> {
    let found: Vec<Vec<Option<usize>>> = old
        .iter()
        .map(|one| new.iter().map(|other| linked(one, other)).collect())
        .collect();
    let of_old: Vec<Option<usize>> = found
        .iter()
        .map(|row| row.iter().copied().max().flatten())
        .collect();
    let of_new: Vec<Option<usize>> = (0..new.len())
        .map(|j| found.iter().map(|row| row[j]).max().flatten())
        .collect();
    let best = |i: usize, j: usize, link: Option<usize>| {
        link.filter(|_| link == of_old[i] || link == of_new[j])
    };
    found
        .iter()
        .enumerate()
        .map(|(i, row)| {
            row.iter()
                .enumerate()
                .map(|(j, link)| best(i, j, *link))
                .collect()
        })
        .collect()
}

/// The paragraphs of two lists that go together, in order, by the words they share: the pairing that shares the most.
fn alike(old: &[Vec<String>], new: &[Vec<String>]) -> Vec<Change> {
    let link = links(old, new);
    let mut best = vec![vec![0_usize; new.len() + 1]; old.len() + 1];
    for (i, row) in link.iter().enumerate() {
        for (j, link) in row.iter().enumerate() {
            let without = best[i][j + 1].max(best[i + 1][j]);
            best[i + 1][j + 1] = without + link.unwrap_or_default();
        }
    }
    let (mut i, mut j) = (old.len(), new.len());
    let mut groups: Vec<Change> = Vec::new();
    while i > 0 && j > 0 {
        if link[i - 1][j - 1].is_some() {
            match groups.last_mut() {
                Some(next) if next.old.start < i || next.new.start < j => {
                    next.old.start = next.old.start.min(i - 1);
                    next.new.start = next.new.start.min(j - 1);
                }
                _ => groups.push(Change {
                    old: i - 1..i,
                    new: j - 1..j,
                }),
            }
        }
        if best[i - 1][j] >= best[i][j - 1] {
            i -= 1;
        } else {
            j -= 1;
        }
    }
    groups.reverse();
    groups
}

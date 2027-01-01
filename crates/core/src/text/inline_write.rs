//! The text of one paragraph written back: the original bytes with only what the author changed
//! spliced in, or the text written afresh. It stands above the blocks, which say whether what it
//! wrote reads back as one paragraph.

mod sayable;

use std::collections::BTreeMap;
use std::ops::Range;

use crate::base::diff::{Change, changes};
use crate::base::lines::{BLANKS, is_blank, is_setext, is_table_row, starts_block};
use crate::text::blocks::{Kind, classify_in};
use crate::text::inline::{
    Atom, Marked, Marks, Place, Run, atoms_in, marked_chars, parse_runs, parse_runs_in, run_of,
    runs_of, settled,
};

/// The source of a text after the author's edit: the original bytes with only the changed characters
/// spliced in, or, when that cannot read back as typed, the text written afresh.
///
/// Whatever is returned has been read back: it shows exactly `wanted`, but for the marks and the spaces Markdown cannot
/// say ([`sayable`]).
pub(crate) fn apply_in(source: &str, wanted: &[Run], place: Place) -> String {
    sayable::written(
        wanted,
        place,
        |runs| apply_runs(source, runs, place),
        |near, runs| apply_runs(near, runs, place),
    )
}

fn apply_runs(source: &str, wanted: &[Run], place: Place) -> Option<String> {
    let old = atoms_in(source, place);
    if runs_of(&old) == wanted {
        return Some(source.to_owned());
    }
    let marked = marked_chars(wanted);
    // Each stretch the author changed is spliced on its own, so what lies between two of them keeps
    // its bytes, line endings included. When that cannot be written, the one stretch from the first
    // change to the last is tried, and then the paragraph is written afresh, keeping the line
    // endings that stood where the text did not change.
    let spliced = [
        splice_changes(source, &old, &marked, place),
        splice_span(source, &old, &marked, place),
    ];
    spliced
        .into_iter()
        .flatten()
        .find(|candidate| reads_back(candidate, wanted, place))
        .or_else(|| rewrite(wanted, &kept_breaks(source, &old, &marked), place))
}

/// The source of a text in `place` that has none yet.
pub(crate) fn write_new_in(wanted: &[Run], place: Place) -> String {
    sayable::written(
        wanted,
        place,
        |runs| rewrite(runs, &Breaks::new(), place),
        |near, runs| apply_runs(near, runs, place),
    )
}

/// The text a file gives back for `wanted` inside a block, where no line begins or ends with a space.
pub(crate) fn given_back(wanted: &[Run], place: Place) -> Vec<Run> {
    let source = write_new_in(&settled(wanted, place), place);
    parse_runs_in(&source, place)
}

/// The paragraph written afresh from its runs, with `breaks` for the line endings it keeps. When
/// that does not read back, the line endings are written as the spaces they show as.
fn rewrite(wanted: &[Run], breaks: &Breaks, place: Place) -> Option<String> {
    [breaks, &Breaks::new()]
        .into_iter()
        .map(|kept| serialize(wanted, kept, place))
        .find(|candidate| reads_back(candidate, wanted, place))
}

/// The line endings of a paragraph that an edit leaves where they were: for the index of a shown
/// space in the new text, the source bytes of the line ending that stood there.
type Breaks = BTreeMap<usize, String>;

fn kept_breaks(source: &str, old: &[Atom], wanted: &[Marked]) -> Breaks {
    // The characters are compared without their marks: a line ending stays where it was when the
    // author only formats the text around it or across it.
    let before: Vec<char> = old.iter().map(|atom| atom.ch).collect();
    let after: Vec<char> = wanted.iter().map(|(ch, _)| *ch).collect();
    let Some(found) = changes(&before, &after, MAX_DIFFERENCES) else {
        return Breaks::new();
    };
    let mut kept = Breaks::new();
    let (mut at_old, mut at_new) = (0, 0);
    let ends = std::iter::once((old.len(), wanted.len(), old.len(), wanted.len()));
    for (old_start, new_start, old_end, new_end) in found
        .iter()
        .map(|c| (c.old.start, c.new.start, c.old.end, c.new.end))
        .chain(ends)
    {
        for (i, j) in (at_old..old_start).zip(at_new..new_start) {
            let bytes = &source[old[i].src.clone()];
            if bytes.contains('\n') {
                kept.insert(j, bytes.to_owned());
            }
        }
        (at_old, at_new) = (old_end, new_end);
    }
    kept
}

/// Whether `candidate` is one paragraph that shows exactly `wanted`.
///
/// A paragraph the author hard-wrapped keeps its line endings: an edit never types one (a typed line
/// break is written as a space), so the only ones a candidate can hold are the file's own. What must
/// not happen is that the edit turns them into something else: a blank line that splits the
/// paragraph in two, or a line that starts a list, a heading or a quote.
fn reads_back(candidate: &str, wanted: &[Run], place: Place) -> bool {
    if place == Place::Line {
        return !candidate.contains('\n') && parse_runs(candidate) == wanted;
    }
    one_block(candidate)
        && classify_in(candidate, place.is_verse()) == Kind::Paragraph
        && parse_runs_in(candidate, place) == wanted
}

/// Whether the text is lines of prose with no blank line and no line break at either end.
fn one_block(candidate: &str) -> bool {
    !candidate.starts_with(['\n', '\r'])
        && !candidate.ends_with(['\n', '\r'])
        && candidate
            .split('\n')
            .all(|line| !is_blank(line.trim_end_matches('\r')))
}

/// The most insertions and deletions between the old text and the new one that are still told apart
/// stretch by stretch; a paragraph rewritten beyond that is one change.
const MAX_DIFFERENCES: usize = 600;

fn splice_changes(source: &str, old: &[Atom], wanted: &[Marked], place: Place) -> Option<String> {
    let before: Vec<Marked> = old.iter().map(Atom::marked).collect();
    write_changes(
        source,
        old,
        wanted,
        &changes(&before, wanted, MAX_DIFFERENCES)?,
        place,
    )
}

fn splice_span(source: &str, old: &[Atom], wanted: &[Marked], place: Place) -> Option<String> {
    let before: Vec<Marked> = old.iter().map(Atom::marked).collect();
    let prefix = before
        .iter()
        .zip(wanted)
        .take_while(|(a, b)| a == b)
        .count();
    let suffix = before[prefix..]
        .iter()
        .rev()
        .zip(wanted[prefix..].iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    let span = Change {
        old: prefix..before.len() - suffix,
        new: prefix..wanted.len() - suffix,
    };
    write_changes(source, old, wanted, &[span], place)
}

/// The source with each change written in place of the bytes it replaces and every other byte as it was.
fn write_changes(
    source: &str,
    old: &[Atom],
    wanted: &[Marked],
    changes: &[Change],
    place: Place,
) -> Option<String> {
    let mut out = String::new();
    let mut done = 0;
    for change in changes {
        let (range, text) = piece(source, old, &wanted[change.new.clone()], change, place)?;
        out.push_str(source.get(done..range.start)?);
        out.push_str(&text);
        done = range.end;
    }
    out.push_str(&source[done..]);
    Some(out)
}

/// The bytes a change replaces, and the text that goes there instead.
fn piece(
    source: &str,
    old: &[Atom],
    inserted: &[Marked],
    change: &Change,
    place: Place,
) -> Option<(Range<usize>, String)> {
    let Some(marks) = uniform(inserted) else {
        return mixed_insertion(source, old, inserted, change, place);
    };
    let text = written(inserted, marks.as_ref(), place)?;
    if let Some(range) = source_range(source, old, &change.old, marks.as_ref()) {
        return Some((range, text));
    }
    let marks = marks?;
    if change.old.is_empty() {
        let at = plain_boundary(source, old, change.old.start)?;
        return Some((at..at, insertion(inserted, &marks, place)));
    }
    if marks.has_extras() {
        return None;
    }
    marking(source, &old[change.old.clone()], inserted, &marks, place)
}

/// New text that carries more than one set of marks, written where no mark is open: each stretch
/// with its own.
fn mixed_insertion(
    source: &str,
    old: &[Atom],
    inserted: &[Marked],
    change: &Change,
    place: Place,
) -> Option<(Range<usize>, String)> {
    if !change.old.is_empty() {
        return None;
    }
    let at = plain_boundary(source, old, change.old.start)?;
    let mut text = String::new();
    for group in inserted.chunk_by(|a, b| a.1 == b.1) {
        text.push_str(&insertion(group, &group[0].1, place));
    }
    Some((at..at, text))
}

/// New text with marks, written where no mark is open: the marks around it.
fn insertion(inserted: &[Marked], marks: &Marks, place: Place) -> String {
    let run = run_of(inserted.iter().map(|(ch, _)| *ch).collect(), marks);
    let guard = guard_of(std::slice::from_ref(&run), place);
    marked(&run, 0, &Breaks::new(), guard)
}

/// The inserted characters as source: escaped, except inside a code span, where nothing is and a
/// tick or a line ending cannot be written at all.
fn written(inserted: &[Marked], marks: Option<&Marks>, place: Place) -> Option<String> {
    if marks.is_some_and(|m| m.code) {
        let raw = inserted
            .iter()
            .all(|(ch, _)| !matches!(ch, '`' | '\n' | '\r'));
        return raw.then(|| inserted.iter().map(|(ch, _)| *ch).collect());
    }
    Some(
        inserted
            .iter()
            .map(|(ch, _)| escaped_in(*ch, place))
            .collect(),
    )
}

/// A stretch that gains or loses bold or italic: the marks go around it, or the marks around it go,
/// and its own bytes, line endings included, stay as they were when its text did not change.
fn marking(
    source: &str,
    removed: &[Atom],
    inserted: &[Marked],
    marks: &Marks,
    place: Place,
) -> Option<(Range<usize>, String)> {
    let (first, last) = (removed.first()?, removed.last()?);
    let have = first.marks.emphasis();
    if !removed
        .iter()
        .all(|atom| atom.marks == first.marks && !atom.marks.has_extras())
    {
        return None;
    }
    let range = first.src.start..last.src.end;
    let inner = inner_source(source, &range, removed, inserted, place);
    let now = marks.emphasis();
    if let Some(extra) = added(have, now) {
        let edges = [first.ch, last.ch, inserted.first()?.0, inserted.last()?.0];
        let spaced = edges.iter().any(|ch| ch.is_whitespace());
        let (open, close) = emphasis_marks([false, extra.0, extra.1]);
        return (!spaced).then(|| (range, format!("{open}{inner}{close}")));
    }
    if now != (false, false) {
        return None;
    }
    let around = around(source, &range, have)?;
    Some((around, inner))
}

/// What goes between the marks of a stretch: its own bytes when its text did not change.
fn inner_source(
    source: &str,
    range: &Range<usize>,
    removed: &[Atom],
    inserted: &[Marked],
    place: Place,
) -> String {
    let unchanged = removed
        .iter()
        .map(|atom| atom.ch)
        .eq(inserted.iter().map(|(ch, _)| *ch));
    if unchanged {
        source[range.clone()].to_owned()
    } else {
        inserted
            .iter()
            .map(|(ch, _)| escaped_in(*ch, place))
            .collect()
    }
}

/// The bytes from the mark before a stretch to the mark after it, when the stretch is all that the
/// marks of `have` enclose: those are the ones to take off.
fn around(source: &str, range: &Range<usize>, have: (bool, bool)) -> Option<Range<usize>> {
    let candidates: &[&str] = match have {
        (true, true) => &["***", "___"],
        (true, false) => &["**", "__"],
        (false, true) => &["*", "_"],
        (false, false) => return None,
    };
    candidates.iter().find_map(|mark| {
        let (before, after) = (&source[..range.start], &source[range.end..]);
        (before.ends_with(mark) && after.starts_with(mark))
            .then(|| range.start - mark.len()..range.end + mark.len())
    })
}

/// The marks a stretch gains when it goes from `have` to `now`, or nothing when it loses one or none changes.
fn added(have: (bool, bool), now: (bool, bool)) -> Option<(bool, bool)> {
    if (have.0 && !now.0) || (have.1 && !now.1) {
        return None;
    }
    let extra = (now.0 && !have.0, now.1 && !have.1);
    (extra != (false, false)).then_some(extra)
}

/// Where text with marks may be written in the source before atom `at`: outside any emphasis.
fn plain_boundary(source: &str, old: &[Atom], at: usize) -> Option<usize> {
    let plain = |atom: &&Atom| atom.marks.is_plain();
    let before = at.checked_sub(1).map(|k| &old[k]).filter(plain);
    let after = old.get(at).filter(plain);
    if let Some(atom) = before {
        Some(atom.src.end)
    } else if let Some(atom) = after {
        Some(atom.src.start)
    } else if at == 0 {
        Some(0)
    } else {
        (at == old.len()).then_some(source.len())
    }
}

fn uniform(inserted: &[Marked]) -> Option<Option<Marks>> {
    let Some((_, first)) = inserted.first() else {
        return Some(None);
    };
    inserted
        .iter()
        .all(|(_, marks)| marks == first)
        .then(|| Some(first.clone()))
}

fn source_range(
    source: &str,
    old: &[Atom],
    removed: &Range<usize>,
    marks: Option<&Marks>,
) -> Option<Range<usize>> {
    if !removed.is_empty() {
        let (first, last) = (&old[removed.start], &old[removed.end - 1]);
        let same = marks.is_none_or(|m| *m == first.marks);
        return same.then_some(first.src.start..last.src.end);
    }
    let marks = marks?;
    let prev = removed.start.checked_sub(1).map(|k| &old[k]);
    let next = old.get(removed.start);
    let at = if let Some(prev) = prev.filter(|p| p.marks == *marks) {
        prev.src.end
    } else if let Some(next) = next.filter(|n| n.marks == *marks) {
        next.src.start
    } else if old.is_empty() && marks.is_plain() {
        source.len()
    } else {
        return None;
    };
    Some(at..at)
}

pub(crate) fn escaped(ch: char) -> String {
    escaped_in(ch, Place::Paragraph)
}

/// A character as source: escaped when it would read as a mark, and a line break written as a space,
/// except in verse, where it is written as the line ending of the file.
fn escaped_in(ch: char, place: Place) -> String {
    match (ch, place) {
        ('\\' | '*' | '_' | '`', _) => format!("\\{ch}"),
        ('\n', Place::Verse(eol)) => eol.to_owned(),
        ('\n' | '\r', _) => " ".to_owned(),
        _ => ch.to_string(),
    }
}

/// What typed text needs escaping beyond the usual so that it does not read back as a mark: `~~`
/// as strike-through, and `](`, or a bracket in the words of a link, as the end of one.
#[derive(Clone, Copy)]
struct Guard {
    tildes: bool,
    brackets: bool,
    place: Place,
}

fn guard_of(runs: &[Run], place: Place) -> Guard {
    let text: String = runs
        .iter()
        .filter(|run| !run.code)
        .map(|run| run.text.as_str())
        .collect();
    let bracket = |run: &Run| run.link.is_some() && run.text.contains(['[', ']']);
    Guard {
        tildes: text.contains("~~"),
        brackets: text.contains("](") || runs.iter().any(bracket),
        place,
    }
}

fn escaped_with(ch: char, guard: Guard) -> String {
    match ch {
        '~' if guard.tildes => "\\~".to_owned(),
        '[' | ']' if guard.brackets => format!("\\{ch}"),
        _ => escaped_in(ch, guard.place),
    }
}

/// The runs as source. Those that touch and share an emphasis stand inside it, each with the rest of its own.
fn serialize(runs: &[Run], breaks: &Breaks, place: Place) -> String {
    let guard = guard_of(runs, place);
    let mut offset = 0;
    let mut text = String::new();
    let share = |a: &Run, b: &Run| common(emphasis_of(a), emphasis_of(b)) != Emphasised::default();
    for touching in runs.chunk_by(share) {
        let shared = match touching {
            [_] => Emphasised::default(),
            _ => touching
                .iter()
                .map(emphasis_of)
                .reduce(common)
                .unwrap_or_default(),
        };
        let (open, close) = emphasis_marks(shared);
        text.push_str(&open);
        for run in touching {
            // A `!` right before a link would make a picture of it.
            if run.link.is_some() && text.ends_with('!') {
                text.insert(text.len() - 1, '\\');
            }
            text.push_str(&marked(&without(run, shared), offset, breaks, guard));
            offset += run.text.chars().count();
        }
        text.push_str(&close);
    }
    match place {
        Place::Line => text,
        Place::Paragraph => protected(&text, true),
        Place::Verse(_) => text
            .split('\n')
            .enumerate()
            .map(|(at, line)| protected(line, at == 0))
            .collect::<Vec<_>>()
            .join("\n"),
    }
}

/// The emphasis of a run: strike-through, bold and italic.
type Emphasised = [bool; 3];

fn emphasis_of(run: &Run) -> Emphasised {
    [run.strike, run.bold, run.italic]
}

fn common(a: Emphasised, b: Emphasised) -> Emphasised {
    [a[0] && b[0], a[1] && b[1], a[2] && b[2]]
}

fn without(run: &Run, [strike, bold, italic]: Emphasised) -> Run {
    Run {
        strike: run.strike && !strike,
        bold: run.bold && !bold,
        italic: run.italic && !italic,
        ..run.clone()
    }
}

/// What opens an emphasis and what closes it.
fn emphasis_marks([strike, bold, italic]: Emphasised) -> (String, String) {
    let stars = "*".repeat(2 * usize::from(bold) + usize::from(italic));
    let tildes = if strike { "~~" } else { "" };
    (format!("{tildes}{stars}"), format!("{stars}{tildes}"))
}

fn marked(run: &Run, offset: usize, breaks: &Breaks, guard: Guard) -> String {
    if run.text.trim().is_empty() || run.marks().is_plain() {
        return spelled(&run.text, offset, breaks, guard);
    }
    // The spaces at the ends of a mark stand outside it, but those of code are code.
    let core = if run.code { &run.text } else { run.text.trim() };
    let start = run.text.find(core).unwrap_or_default();
    let (lead, tail) = (&run.text[..start], &run.text[start + core.len()..]);
    let at_core = offset + lead.chars().count();
    let at_tail = at_core + core.chars().count();
    let inner = if run.code {
        code_text(core)
    } else {
        spelled(core, at_core, breaks, guard)
    };
    let (open, close) = emphasis_marks(emphasis_of(run));
    let wrapped = format!("{open}{inner}{close}");
    let (lead, tail) = (
        spelled(lead, offset, breaks, guard),
        spelled(tail, at_tail, breaks, guard),
    );
    match &run.link {
        Some(url) => format!("[{lead}{wrapped}{tail}]({})", destination_text(url)),
        None => format!("{lead}{wrapped}{tail}"),
    }
}

/// A code span around `core`: ticks one longer than the longest run inside, and a space on each side
/// when the text begins or ends with a tick, or has a space at both ends that would be taken for those.
fn code_text(core: &str) -> String {
    let longest = core
        .split(|c| c != '`')
        .map(str::len)
        .max()
        .unwrap_or_default();
    let ticks = "`".repeat(longest + 1);
    let spaced = core.starts_with(' ') && core.ends_with(' ');
    let pad = spaced || core.starts_with('`') || core.ends_with('`');
    let space = if pad { " " } else { "" };
    format!("{ticks}{space}{core}{space}{ticks}")
}

/// A link destination as written: bare when it can be, between angle brackets when it has spaces or
/// unbalanced parentheses.
fn destination_text(url: &str) -> String {
    let mut depth = 0_i32;
    let balanced = url.chars().all(|c| {
        depth += i32::from(c == '(') - i32::from(c == ')');
        depth >= 0
    }) && depth == 0;
    let bare = balanced
        && !url.starts_with('<')
        && !url.chars().any(|c| c.is_whitespace() || c.is_control());
    if bare {
        url.to_owned()
    } else {
        format!("<{url}>")
    }
}

/// The text as source: each character escaped, and each space that stands for a line ending the
/// paragraph keeps written as that line ending.
fn spelled(text: &str, offset: usize, breaks: &Breaks, guard: Guard) -> String {
    text.chars()
        .enumerate()
        .map(|(n, ch)| {
            breaks
                .get(&(offset + n))
                .map_or_else(|| escaped_with(ch, guard), Clone::clone)
        })
        .collect()
}

/// A line with a backslash before what would open another block or, under another line, draw a title or a table.
fn protected(line: &str, first: bool) -> String {
    let words = line.trim_start_matches(BLANKS);
    let lead = line.len() - words.len();
    let words = words.trim_end_matches('\r');
    let draws = !first && (is_setext(words) || is_table_row(words));
    if !draws && !starts_block(words, first) {
        return line.to_owned();
    }
    let at = lead + words.chars().take_while(char::is_ascii_digit).count();
    format!("{}\\{}", &line[..at], &line[at..])
}

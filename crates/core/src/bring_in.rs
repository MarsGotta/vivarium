//! Reading the author's existing folder as plain functions over text: a manuscript kept in one file
//! per episode, split by its headings into branches; the status table of a guide; the sections of a
//! file. Nothing here reads a file, and no function gives back text it changed: every result is made of
//! byte ranges of the text it was given, so nothing the author wrote can be altered or lost.

use crate::frontmatter::{field, leading_len, split};
use crate::kit::Kit;

/// One range of the text: where it starts and where it ends, in bytes.
pub type Span = (usize, usize);

/// A heading of the manuscript that opens a branch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Heading {
    /// The level of the branch it opens.
    pub level: String,
    /// The start of the file name, when an opening word (not a level's label) opened it.
    pub opening: Option<String>,
    /// Its number, when the heading gives one.
    pub number: Option<u32>,
    /// Its title: what follows the dot in the middle.
    pub title: Option<String>,
}

/// A branch found in a manuscript file, with the ranges of the file that are its own text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    /// What its heading says.
    pub heading: Heading,
    /// The ranges of the file that are the text of the branch itself: what follows its heading up to
    /// the next heading, without the editorial notes when the branch is a part.
    pub body: Vec<Span>,
    /// The editorial notes found in the text of a branch: the blockquotes that open it, right after its
    /// heading, and those that open with a bold label of the kit, and comments of the form
    /// `<!-- nota: … -->`.
    pub notes: Vec<Span>,
    /// Who tells it, when the author said so under its heading: `<!-- vivarium: punto de vista = X -->`.
    pub point_of_view: Option<String>,
    /// The branches inside it.
    pub children: Vec<Node>,
}

/// The text of some ranges, in order.
#[must_use]
pub fn text_of(text: &str, spans: &[Span]) -> String {
    spans.iter().map(|&(from, to)| &text[from..to]).collect()
}

struct Line {
    start: usize,
    end: usize,
}

fn lines_of(text: &str) -> Vec<Line> {
    let mut at = 0;
    text.split_inclusive('\n')
        .map(|line| {
            let start = at;
            at += line.len();
            Line { start, end: at }
        })
        .collect()
}

fn content<'a>(text: &'a str, line: &Line) -> &'a str {
    text[line.start..line.end].trim_end_matches(['\n', '\r'])
}

/// Whether a line opens or closes a fenced block of code.
pub(crate) fn is_fence(line: &str) -> bool {
    let line = line.trim_start();
    line.starts_with("```") || line.starts_with("~~~")
}

/// How many `#` open a line, when it is a heading.
pub(crate) fn heading_depth(line: &str) -> Option<usize> {
    let hashes = line.len() - line.trim_start_matches('#').len();
    (hashes > 0 && hashes <= 6 && line[hashes..].starts_with(' ')).then_some(hashes)
}

/// The lines of a text with a mark of whether each one is inside a fenced block of code.
fn fenced(text: &str, lines: &[Line]) -> Vec<bool> {
    let mut inside = false;
    lines
        .iter()
        .map(|line| {
            if is_fence(content(text, line)) {
                inside = !inside;
                return true;
            }
            inside
        })
        .collect()
}

fn roman_value(text: &str) -> Option<u32> {
    let mut total = 0;
    let mut previous = 0;
    for c in text.chars().rev() {
        let value = match c.to_ascii_uppercase() {
            'I' => 1,
            'V' => 5,
            'X' => 10,
            'L' => 50,
            'C' => 100,
            _ => return None,
        };
        if value < previous {
            total -= value;
        } else {
            total += value;
            previous = value;
        }
    }
    (total > 0).then_some(total)
}

fn number_of(text: &str) -> Option<u32> {
    let text = text.trim().trim_start_matches('(').trim_end_matches(')');
    if text.is_empty() {
        return None;
    }
    if text.chars().all(|c| c.is_ascii_digit()) {
        return text.parse().ok();
    }
    roman_value(text)
}

/// The word, the number and the title a heading line gives, when it has the shape of one.
fn heading_parts(line: &str) -> Option<(String, Option<&str>, Option<String>)> {
    let rest = line.trim_start_matches('#');
    let depth = line.len() - rest.len();
    if depth == 0 || depth > 6 || !rest.starts_with(' ') {
        return None;
    }
    let rest = rest.trim();
    let (left, title) = match rest.split_once('·') {
        Some((left, right)) => (left.trim(), Some(right.trim().to_owned())),
        None => (rest, None),
    };
    let mut words = left.split_whitespace();
    let word = words.next()?.to_lowercase();
    let number = words.next();
    words
        .next()
        .is_none()
        .then(|| (word, number, title.filter(|title| !title.is_empty())))
}

/// What a heading line opens, in the words of the kit: `Episodio 1 · La noche`, `Capítulo 2 · Aida`,
/// `Parte I`, or a word a type brings in with, such as `Víspera · Lev`.
#[must_use]
pub fn parse_heading(line: &str, kit: &Kit) -> Option<Heading> {
    let (word, number, title) = heading_parts(line)?;
    match kit.types.iter().find(|kind| {
        kind.numbered() && kind.label.to_lowercase() == word || kind.id == word && kind.numbered()
    }) {
        Some(kind) => Some(Heading {
            level: kind.id.clone(),
            opening: None,
            number: Some(number_of(number?)?),
            title,
        }),
        None => opening_heading(kit, &word, number, title),
    }
}

/// A word that opens a branch without a number, as a type says it brings in with: the branch is of
/// that type and its file starts with the type's id.
fn opening_heading(
    kit: &Kit,
    word: &str,
    number: Option<&str>,
    title: Option<String>,
) -> Option<Heading> {
    let (kind, said) = kit.types.iter().find_map(|kind| {
        let said = kind
            .bring_in_words
            .iter()
            .find(|said| said.to_lowercase() == word)?;
        Some((kind, said))
    })?;
    number.is_none().then(|| Heading {
        level: kind.id.clone(),
        opening: Some(kind.id.clone()),
        number: None,
        title: Some(title.map_or_else(|| said.clone(), |title| format!("{said} · {title}"))),
    })
}

/// The depth of the type in the kit's catalogue, which lists them outermost first: the first is 0.
fn depth_of(kit: &Kit, level: &str) -> usize {
    kit.types
        .iter()
        .position(|known| known.id == level)
        .unwrap_or(usize::MAX)
}

/// The depth of the type whose nodes are the leaves a manuscript is cut into: the last type that holds
/// scenes, or the last one.
fn leaf_depth(kit: &Kit) -> usize {
    kit.types
        .iter()
        .rposition(|kind| kind.has_scenes)
        .unwrap_or_else(|| kit.types.len().saturating_sub(1))
}

fn quotes(text: &str, line: &Line) -> bool {
    content(text, line).trim_start().starts_with('>')
}

fn blank(text: &str, line: &Line) -> bool {
    content(text, line).trim().is_empty()
}

/// Whether a line opens an editorial note: a quotation whose first words are in bold and are one of the
/// labels the kit says the author's notes open with. Any other quotation, a line of dialogue or an epigraph
/// in bold, is the author's text.
fn opens_note(text: &str, line: &Line, labels: &[String]) -> bool {
    let Some(rest) = content(text, line).trim_start().strip_prefix('>') else {
        return false;
    };
    let Some(bold) = rest.trim_start().strip_prefix("**") else {
        return false;
    };
    let label = bold
        .split("**")
        .next()
        .unwrap_or_default()
        .trim()
        .to_lowercase();
    labels
        .iter()
        .any(|word| label.starts_with(&word.to_lowercase()))
}

/// Whether a line opens a note written as a comment: `<!-- nota: … -->`.
fn opens_comment_note(text: &str, line: &Line) -> bool {
    content(text, line)
        .trim_start()
        .strip_prefix("<!--")
        .is_some_and(|rest| rest.trim_start().to_lowercase().starts_with("nota:"))
}

/// The last line of the note that opens at `first`, and where it ends: a blank line on both sides goes
/// with the note, so the prose is not left with a double gap.
fn note_block(text: &str, inside: &[&Line], first: usize) -> (usize, usize) {
    let mut last = first;
    if opens_comment_note(text, inside[first]) {
        // A comment ends on the line that closes it.
        last = (first..inside.len())
            .find(|&n| content(text, inside[n]).contains("-->"))
            .unwrap_or(first);
    } else {
        while last + 1 < inside.len() && quotes(text, inside[last + 1]) {
            last += 1;
        }
    }
    let blank_before = first == 0 || blank(text, inside[first - 1]);
    let blank_after = inside.get(last + 1).is_some_and(|line| blank(text, line));
    let end = if blank_before && blank_after {
        inside[last + 1].end
    } else {
        inside[last].end
    };
    (last, end)
}

/// The last line of the comment that opens at `first`, when the line opens one.
fn comment_end(text: &str, inside: &[&Line], first: usize) -> Option<usize> {
    content(text, inside[first])
        .trim_start()
        .starts_with("<!--")
        .then(|| {
            (first..inside.len())
                .find(|&n| content(text, inside[n]).contains("-->"))
                .unwrap_or(first)
        })
}

/// The editorial notes of a stretch of text, and the ranges left once they are out. A note is:
/// - a blockquote that opens the stretch, right after its heading (blank lines and comments may come in
///   between), whatever its first words, and every blockquote that directly follows it;
/// - a blockquote anywhere whose first line opens with a bold label of the kit, such as `> **Guía.** …`;
/// - a comment of the form `<!-- nota: … -->`, anywhere.
///
/// Any other quotation, later in the prose, is the author's text and stays.
fn without_notes(
    text: &str,
    from: usize,
    to: usize,
    lines: &[Line],
    kit: &Kit,
) -> (Vec<Span>, Vec<Span>) {
    let (inside, inside_fence) = lines_within(lines, &fenced(text, lines), from, to);
    let mut kept = Vec::new();
    let mut notes = Vec::new();
    let mut open = from;
    let mut i = 0;
    // Whether nothing but blank lines, comments and notes has come since the heading.
    let mut opening = true;
    while i < inside.len() {
        if inside_fence[i] {
            opening = false;
            i += 1;
        } else if !is_note_line(text, inside[i], opening, kit) {
            (i, opening) = pass_line(text, &inside, i, opening);
        } else {
            let (last, end) = note_block(text, &inside, i);
            if inside[i].start > open {
                kept.push((open, inside[i].start));
            }
            notes.push((inside[i].start, end));
            open = end;
            i = last + 1 + usize::from(end > inside[last].end);
        }
    }
    if open < to {
        kept.push((open, to));
    }
    (kept, notes)
}

/// The lines between `from` and `to`, each with whether it is inside a fenced block.
fn lines_within<'a>(
    lines: &'a [Line],
    fence: &[bool],
    from: usize,
    to: usize,
) -> (Vec<&'a Line>, Vec<bool>) {
    lines
        .iter()
        .zip(fence)
        .filter(|(line, _)| line.start >= from && line.end <= to)
        .map(|(line, fence)| (line, *fence))
        .unzip()
}

/// Whether a line opens an editorial note, given whether the branch is still at its opening.
fn is_note_line(text: &str, line: &Line, opening: bool, kit: &Kit) -> bool {
    opens_comment_note(text, line)
        || opens_note(text, line, &kit.bring_in.note_labels)
        || (opening && quotes(text, line))
}

/// Past a line that is no note: where the next one is, and whether the branch is still at its opening.
/// A comment that is not a note leaves the opening as it is.
fn pass_line(text: &str, inside: &[&Line], i: usize, opening: bool) -> (usize, bool) {
    if !opening || blank(text, inside[i]) {
        return (i + 1, opening);
    }
    match comment_end(text, inside, i) {
        Some(last) => (last + 1, true),
        None => (i + 1, false),
    }
}

struct Found {
    heading: Heading,
    at: Line,
}

fn headings(text: &str, kit: &Kit, lines: &[Line], from: usize) -> Vec<Found> {
    let inside = fenced(text, lines);
    lines
        .iter()
        .zip(inside)
        .filter(|(line, inside)| !inside && line.start >= from)
        .filter_map(|(line, _)| {
            parse_heading(content(text, line), kit).map(|heading| Found {
                heading,
                at: Line {
                    start: line.start,
                    end: line.end,
                },
            })
        })
        .collect()
}

/// Closes the branches still open from the innermost out until `keep` remain, each inside the one before.
fn close(stack: &mut Vec<(usize, Node)>, out: &mut Vec<Node>, keep: usize) {
    while stack.len() > keep {
        let Some((_, node)) = stack.pop() else { break };
        match stack.last_mut() {
            Some((_, parent)) => parent.children.push(node),
            None => out.push(node),
        }
    }
}

/// The branches the headings open, nested by level, each with the text that follows its heading.
fn nest(text: &str, kit: &Kit, found: &[Found], lines: &[Line]) -> Vec<Node> {
    let mut out: Vec<Node> = Vec::new();
    let mut stack: Vec<(usize, Node)> = Vec::new();
    for (n, current) in found.iter().enumerate() {
        let to = found.get(n + 1).map_or(text.len(), |next| next.at.start);
        // A piece that opens without a number sits as deep as the leaves: it never closes a chapter.
        let depth = if current.heading.opening.is_some() {
            leaf_depth(kit)
        } else {
            depth_of(kit, &current.heading.level)
        };
        let keep = stack
            .iter()
            .position(|(open, _)| *open >= depth)
            .unwrap_or(stack.len());
        close(&mut stack, &mut out, keep);
        let mut node = Node {
            heading: current.heading.clone(),
            body: vec![(current.at.end, to)],
            notes: Vec::new(),
            point_of_view: match crate::labels::marker_after(text, current.at.end, to) {
                Some((crate::labels::Marker::PointOfView(who), _)) => Some(who),
                _ => None,
            },
            children: Vec::new(),
        };
        (node.body, node.notes) = without_notes(text, current.at.end, to, lines, kit);
        stack.push((depth, node));
    }
    close(&mut stack, &mut out, 0);
    out
}

/// Splits a file of the manuscript by its headings into the branches it holds, or none when it holds
/// no episode or chapter heading and is not such a file. The first branches are the outermost ones.
#[must_use]
pub fn split_manuscript(text: &str, kit: &Kit) -> Option<Vec<Node>> {
    let lines = lines_of(text);
    let start = leading_len(text);
    let found = headings(text, kit, &lines, start);
    let part_depth = leaf_depth(kit);
    found.iter().find(|found| {
        found.heading.opening.is_none() && depth_of(kit, &found.heading.level) < part_depth
    })?;
    let mut out = nest(text, kit, &found, &lines);
    let preface = (start, found.first().map_or(start, |first| first.at.start));
    if !text[preface.0..preface.1].trim().is_empty() {
        out.first_mut()?.body.insert(0, preface);
    }
    Some(out)
}

/// Where a part stands, as the status table of a guide says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartState {
    /// Still being written: `borrador`, or nothing the kit recognizes.
    Draft,
    /// The author approved its text: `aprobada`.
    Approved,
    /// Approved and given a day: `programada`.
    Scheduled,
    /// Published: `publicada`.
    Published,
}

/// A row of the status table of a guide.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusRow {
    /// The chapter's number; for a row about a piece that opens with a word of its own («Víspera 2»), the
    /// number that word gives.
    pub chapter: u32,
    /// The type of the piece, when its cell opens with a word that brings a type in without a number of
    /// its own in the tree («Víspera»): the row is about the nth piece of that type, not about a chapter.
    pub opening: Option<String>,
    /// The part of the chapter it is about, when the row names one: a `Parte` column, or «7 (II)».
    pub part: Option<u32>,
    /// What the state column says, as it is.
    pub text: String,
    /// Whether the state starts with a word the kit says is published.
    pub published: bool,
    /// Where the part stands: the state starts with a word of the kit for it.
    pub state: PartState,
    /// The day the row gives, when it gives one as `YYYY-MM-DD`, or as «15 nov 2026»: in its date column
    /// or in the state.
    pub date: Option<String>,
    /// Who tells the part, when the table has a point-of-view column.
    pub point_of_view: Option<String>,
    /// Whether the row says what piece it is about with a label («Capítulo 3 (I)», «Víspera 1»): one row
    /// for each part, which counts for more than a row about a whole chapter.
    pub labelled: bool,
}

fn cells(line: &str) -> Vec<String> {
    line.trim()
        .trim_matches('|')
        .split('|')
        .map(|cell| cell.trim().to_owned())
        .collect()
}

/// A word without case or accents, to compare what the author wrote with what the kit says.
pub(crate) fn fold(word: &str) -> String {
    word.trim()
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' => 'a',
            'é' | 'è' | 'ë' => 'e',
            'í' | 'ì' | 'ï' => 'i',
            'ó' | 'ò' | 'ö' => 'o',
            'ú' | 'ù' | 'ü' => 'u',
            other => other,
        })
        .collect()
}

fn first_date(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    (0..bytes.len().saturating_sub(9)).find_map(|at| {
        let candidate = text.get(at..at + 10)?;
        crate::planned::is_iso_date(candidate).then(|| candidate.to_owned())
    })
}

/// The first day a text says as «15 nov 2026», «1 de enero de 2027» or «1 enero 2027»: the month by its
/// name or by three or more of its first letters.
fn day_in_words(text: &str, months: &[String]) -> Option<String> {
    let words: Vec<String> = text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty() && *word != "de" && *word != "del")
        .map(fold)
        .collect();
    words.windows(3).find_map(|window| {
        let [day, month, year] = window else {
            return None;
        };
        let month = months.iter().position(|name| {
            let name = fold(name);
            month.len() >= 3 && name.starts_with(month.as_str())
        })? + 1;
        let (day, year) = (day.parse::<u32>().ok()?, year.parse::<u32>().ok()?);
        let found = format!("{year:04}-{month:02}-{day:02}");
        ((1..=31).contains(&day) && year >= 1000 && crate::planned::is_iso_date(&found))
            .then_some(found)
    })
}

/// The day a cell gives, written as `YYYY-MM-DD` or in words.
fn day_of(text: &str, kit: &Kit) -> Option<String> {
    first_date(text).or_else(|| day_in_words(text, &kit.bring_in.retired.months))
}

/// What a cell that names a piece says: the type it opens with, the number and the part. «7», «7 (II)»,
/// «7 · II» and «7.2» are chapter 7; «Capítulo 3 (I)» is chapter 3; «Víspera 1» is the first piece that
/// opens with the word «Víspera». A cell that opens with the word of another level («Episodio 2») names
/// no piece of the tree.
fn piece_of(cell: &str, kit: &Kit) -> Option<(Option<String>, u32, Option<u32>)> {
    let cell = cell.trim().trim_matches('*').trim();
    let word = fold(
        cell.split(|c: char| !c.is_alphabetic())
            .find(|word| !word.is_empty())
            .unwrap_or_default(),
    );
    let said = (!word.is_empty() && cell.starts_with(|c: char| c.is_alphabetic()))
        .then(|| {
            kit.types.iter().find(|kind| {
                fold(&kind.label) == word
                    || fold(&kind.noun) == word
                    || kind.bring_in_words.iter().any(|said| fold(said) == word)
            })
        })
        .flatten();
    let (chapter, part) = chapter_and_part(cell)?;
    match said {
        None => Some((None, chapter, part)),
        Some(kind) if !kind.numbered() => Some((Some(kind.id.clone()), chapter, part)),
        Some(kind) if depth_of(kit, &kind.id) + 1 == leaf_depth(kit) => Some((None, chapter, part)),
        Some(_) => None,
    }
}

/// The chapter a cell numbers and the part it names after it: «7», «7 (II)», «7 · II», «7.2».
fn chapter_and_part(cell: &str) -> Option<(u32, Option<u32>)> {
    let start = cell.find(|c: char| c.is_ascii_digit())?;
    let digits: String = cell[start..]
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    let chapter = digits.parse().ok()?;
    let rest = cell[start + digits.len()..]
        .trim()
        .trim_start_matches(['.', '·', '-', ' '])
        .trim_matches(['(', ')', ' '])
        .to_lowercase();
    let rest = rest.strip_prefix("parte").unwrap_or(&rest).trim();
    Some((
        chapter,
        (!rest.is_empty()).then(|| number_of(rest)).flatten(),
    ))
}

/// The number a part column cell gives: «2», «II», «(II)», «Parte II».
fn part_number(cell: &str) -> Option<u32> {
    let lower = cell.trim().to_lowercase();
    number_of(lower.strip_prefix("parte").unwrap_or(&lower).trim())
}

/// Whether the state starts with one of the words.
fn starts_with_any(lower: &str, words: &[String]) -> bool {
    let lower = fold(lower);
    words.iter().any(|word| lower.starts_with(&fold(word)))
}

/// One row of a table of states: the piece it is about and what the state column says of it.
fn status_row(row: &[String], columns: &Columns, kit: &Kit) -> Option<StatusRow> {
    let cell = row.get(columns.piece)?;
    let (opening, chapter, named) = piece_of(cell, kit)?;
    let part = columns
        .part
        .and_then(|at| row.get(at))
        .and_then(|cell| part_number(cell))
        .or(named);
    let text = row.get(columns.state)?;
    let lower = text.to_lowercase();
    let words = &kit.bring_in;
    let state = if starts_with_any(&lower, &words.published_words) {
        PartState::Published
    } else if starts_with_any(&lower, &words.scheduled_words) {
        PartState::Scheduled
    } else if starts_with_any(&lower, &words.approved_words) {
        PartState::Approved
    } else {
        PartState::Draft
    };
    let dated = columns
        .date
        .and_then(|at| row.get(at))
        .and_then(|cell| day_of(cell, kit));
    let who = columns
        .point_of_view
        .and_then(|at| row.get(at))
        .map(|cell| cell.trim().trim_matches('*').trim().to_owned())
        .filter(|cell| !cell.is_empty());
    Some(StatusRow {
        chapter,
        opening,
        part,
        published: state == PartState::Published,
        state,
        date: dated.or_else(|| day_of(text, kit)),
        text: text.clone(),
        point_of_view: who,
        labelled: columns.labelled,
    })
}

/// The position of the first column whose name is one of `wanted`, ignoring case and accents.
fn column_of(names: &[String], wanted: &[String]) -> Option<usize> {
    names
        .iter()
        .position(|name| wanted.iter().any(|word| fold(word) == *name))
}

/// Where each column of a status table is.
struct Columns {
    /// The column that says which piece a row is about.
    piece: usize,
    /// Whether that column is the one that holds labels («Capítulo 3 (I)») and not plain numbers.
    labelled: bool,
    state: usize,
    part: Option<usize>,
    date: Option<usize>,
    point_of_view: Option<usize>,
}

impl Columns {
    /// The columns of a table whose header says them with the words of the kit: a column that numbers the
    /// chapters, or else one that names each part («Parte», «Pieza»); and the one that says the state.
    fn of(names: &[String], kit: &Kit) -> Option<Self> {
        let words = &kit.bring_in;
        let state = column_of(names, &words.status_columns)?;
        let chapter = column_of(names, &words.chapter_columns);
        let part = column_of(names, &words.part_columns);
        let (piece, labelled, part) = match (chapter, part) {
            (Some(chapter), part) => (chapter, false, part),
            (None, Some(part)) => (part, true, None),
            (None, None) => return None,
        };
        Some(Columns {
            piece,
            labelled,
            state,
            part,
            date: column_of(names, &words.date_columns),
            point_of_view: column_of(names, &words.point_of_view_columns),
        })
    }
}

/// The state of each chapter, from the table of a guide whose header names a chapter column and a state
/// column the way the kit says; or one whose part column names each piece («Capítulo 3 (I)», «Víspera 1»).
/// A part column, a date column and a chapter written «7 (II)» say which part of the chapter a row is
/// about; a point-of-view column says who tells it. Columns are found by their header, ignoring case and
/// accents; no file name matters.
#[must_use]
pub fn status_table(text: &str, kit: &Kit) -> Vec<StatusRow> {
    let all = lines_of(text);
    let inside = fenced(text, &all);
    let mut rows = Vec::new();
    let mut i = 0;
    while i + 1 < all.len() {
        let header = content(text, &all[i]);
        if inside[i]
            || !header.trim_start().starts_with('|')
            || !content(text, &all[i + 1]).contains("---")
        {
            i += 1;
            continue;
        }
        let names: Vec<String> = cells(header).iter().map(|cell| fold(cell)).collect();
        let columns = Columns::of(&names, kit);
        i += 2;
        let Some(columns) = columns else {
            continue;
        };
        while i < all.len() && quotes_row(content(text, &all[i])) {
            let row = cells(content(text, &all[i]));
            rows.extend(status_row(&row, &columns, kit));
            i += 1;
        }
    }
    rows
}

fn quotes_row(line: &str) -> bool {
    line.trim_start().starts_with('|')
}

/// A section of a file: a heading and what follows it up to the next heading as high or higher.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    /// The heading's text.
    pub title: String,
    /// How many `#` the heading has.
    pub depth: usize,
    /// The heading line.
    pub heading: Span,
    /// What follows the heading line, to the end of the section.
    pub body: Span,
}

/// The sections of a file whose headings have `depth` marks, or fewer when `depth` is zero.
#[must_use]
pub fn sections(text: &str, depth: usize) -> Vec<Section> {
    let from = leading_len(text);
    let lines: Vec<Line> = lines_of(text)
        .into_iter()
        .filter(|line| line.start >= from)
        .collect();
    let inside = fenced(text, &lines);
    let marks = |line: &Line| {
        let line = content(text, line);
        heading_depth(line).map(|hashes| {
            (
                hashes,
                line[hashes..]
                    .trim()
                    .trim_end_matches('#')
                    .trim()
                    .to_owned(),
            )
        })
    };
    let all: Vec<(usize, usize, String)> = lines
        .iter()
        .zip(&inside)
        .enumerate()
        .filter(|(_, (_, inside))| !**inside)
        .filter_map(|(n, (line, _))| marks(line).map(|(marks, title)| (n, marks, title)))
        .collect();
    let mut out = Vec::new();
    for (position, (n, marks, title)) in all.iter().enumerate() {
        if depth != 0 && *marks != depth {
            continue;
        }
        let end = all[position + 1..]
            .iter()
            .find(|(_, next, _)| next <= marks)
            .map_or(text.len(), |(next, _, _)| lines[*next].start);
        out.push(Section {
            title: title.clone(),
            depth: *marks,
            heading: (lines[*n].start, lines[*n].end),
            body: (lines[*n].end, end),
        });
    }
    out
}

/// The first section whose title is one of `titles`, ignoring case, at any depth.
#[must_use]
pub fn section_named(text: &str, titles: &[String]) -> Option<Section> {
    sections(text, 0).into_iter().find(|section| {
        titles
            .iter()
            .any(|title| title.to_lowercase() == section.title.to_lowercase())
    })
}

/// The `type` the front matter of a file gives it.
#[must_use]
pub fn type_of(text: &str) -> Option<String> {
    field(split(text).front, "type").filter(|kind| !kind.trim().is_empty())
}

/// The value of any top-level scalar of the front matter of a file.
#[must_use]
pub fn front_field(text: &str, key: &str) -> Option<String> {
    field(split(text).front, key).filter(|value| !value.trim().is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::{BringIn, Gender, NodeType, Numbering, NumberingMode, Numerals};

    fn level(id: &str, label: &str) -> NodeType {
        NodeType {
            label: label.to_owned(),
            noun: label.to_lowercase(),
            plural: label.to_lowercase(),
            gender: Gender::Masculine,
            numbering: Numbering {
                mode: NumberingMode::Work,
                numerals: Numerals::Arabic,
            },
            has_scenes: id == "part",
            ..NodeType::generic(id)
        }
    }

    const MONTHS: [&str; 12] = [
        "enero",
        "febrero",
        "marzo",
        "abril",
        "mayo",
        "junio",
        "julio",
        "agosto",
        "septiembre",
        "octubre",
        "noviembre",
        "diciembre",
    ];

    fn kit() -> Kit {
        let eve = NodeType {
            label: "Víspera".to_owned(),
            bring_in_words: vec!["Víspera".to_owned()],
            ..NodeType::generic("eve")
        };
        Kit {
            id: "k".to_owned(),
            name: "K".to_owned(),
            types: vec![
                level("episode", "Episodio"),
                level("chapter", "Capítulo"),
                level("part", "Parte"),
                eve,
            ],
            top_types: Vec::new(),
            publishes: true,
            bring_in: BringIn {
                status_columns: vec!["Estado".to_owned()],
                chapter_columns: vec!["Cap.".to_owned()],
                published_words: vec!["publicad".to_owned()],
                approved_words: vec!["aprobad".to_owned()],
                scheduled_words: vec!["programad".to_owned()],
                part_columns: vec!["Parte".to_owned(), "Pieza".to_owned()],
                date_columns: vec!["Fecha".to_owned()],
                point_of_view_columns: vec!["Punto de vista".to_owned()],
                retired: crate::RetiredWords {
                    months: MONTHS.map(str::to_owned).to_vec(),
                    ..crate::RetiredWords::default()
                },
                note_labels: vec![
                    "Guía".to_owned(),
                    "Propuesta".to_owned(),
                    "Retocado".to_owned(),
                ],
                ..BringIn::default()
            },
        }
    }

    const EPISODE: &str = "# Episodio 2 · La marea\n\nPlan del episodio.\n\n## Víspera · Lev\n\nLev mira el mar.\n\n> **Guía.** Que no se note el truco.\n\n## Capítulo 3 · Edith\n\nEdith llega.\n\n### Parte I\n\nPrimera.\n\n> **Propuesta.** Cortar aquí.\n\nSegunda frase.\n\n### Parte II\n\nSegunda parte.\n\n## Capítulo 4 · Aida\n\nAida espera.\n";

    #[test]
    fn a_heading_is_read_with_the_words_of_the_kit() {
        let kit = kit();
        let episode = parse_heading("# Episodio 2 · La marea", &kit);
        assert_eq!(
            episode.map(|h| (h.level, h.number, h.title)),
            Some(("episode".to_owned(), Some(2), Some("La marea".to_owned())))
        );
        let part = parse_heading("### Parte (II)", &kit);
        assert_eq!(part.and_then(|h| h.number), Some(2));
        let eve = parse_heading("## Víspera · Lev", &kit);
        assert_eq!(
            eve.as_ref().and_then(|h| h.opening.clone()),
            Some("eve".to_owned())
        );
        assert_eq!(eve.and_then(|h| h.title), Some("Víspera · Lev".to_owned()));
        assert_eq!(parse_heading("## Capítulo de prueba", &kit), None);
        assert_eq!(parse_heading("Episodio 2", &kit), None);
    }

    type Test = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn a_file_is_split_into_episode_eve_chapters_and_parts() -> Test {
        let kit = kit();
        let nodes = split_manuscript(EPISODE, &kit).ok_or("an episode file")?;
        assert_eq!(nodes.len(), 1);
        let episode = &nodes[0];
        assert_eq!(text_of(EPISODE, &episode.body), "\nPlan del episodio.\n\n");
        let kinds: Vec<&str> = episode
            .children
            .iter()
            .map(|n| n.heading.level.as_str())
            .collect();
        assert_eq!(kinds, ["eve", "chapter", "chapter"]);
        let chapter = &episode.children[1];
        assert_eq!(chapter.children.len(), 2);
        assert_eq!(
            text_of(EPISODE, &chapter.children[1].body),
            "\nSegunda parte.\n\n"
        );
        assert_eq!(episode.children[2].children.len(), 0);
        assert_eq!(
            text_of(EPISODE, &episode.children[2].body),
            "\nAida espera.\n"
        );
        Ok(())
    }

    #[test]
    fn editorial_notes_leave_the_prose_and_nothing_else_does() -> Test {
        let kit = kit();
        let nodes = split_manuscript(EPISODE, &kit).ok_or("an episode file")?;
        let eve = &nodes[0].children[0];
        assert_eq!(text_of(EPISODE, &eve.body), "\nLev mira el mar.\n\n");
        assert_eq!(
            text_of(EPISODE, &eve.notes),
            "> **Guía.** Que no se note el truco.\n\n"
        );
        let first = &nodes[0].children[1].children[0];
        assert_eq!(
            text_of(EPISODE, &first.body),
            "\nPrimera.\n\nSegunda frase.\n\n"
        );
        assert_eq!(
            text_of(EPISODE, &first.notes),
            "> **Propuesta.** Cortar aquí.\n\n"
        );
        Ok(())
    }

    #[test]
    fn every_byte_of_the_file_is_in_a_body_a_note_or_a_heading() -> Test {
        let kit = kit();
        let nodes = split_manuscript(EPISODE, &kit).ok_or("an episode file")?;
        fn collect(node: &Node, out: &mut usize) {
            *out += node
                .body
                .iter()
                .chain(&node.notes)
                .map(|(a, b)| b - a)
                .sum::<usize>();
            for child in &node.children {
                collect(child, out);
            }
        }
        let mut total = 0;
        collect(&nodes[0], &mut total);
        let heading_bytes: usize = EPISODE
            .lines()
            .filter(|line| parse_heading(line, &kit).is_some())
            .map(|line| line.len() + 1)
            .sum();
        // The blank line after a note goes with the note, so the sum still covers the file.
        assert_eq!(total + heading_bytes, EPISODE.len());
        Ok(())
    }

    #[test]
    fn a_bold_quotation_that_is_dialogue_or_an_epigraph_or_sits_in_a_code_block_stays() -> Test {
        let kit = kit();
        let text = "# Episodio 1 · A\n\n## Capítulo 1 · B\n\nLlovía.\n\n> **Nora:** hola.\n\n> **¡Corre!** gritó Nora.\n\n```\n> **Guía.** dentro de un bloque\n```\n\n> **Guía.** esta sí.\n\nFin.\n";
        let nodes = split_manuscript(text, &kit).ok_or("an episode file")?;
        let chapter = &nodes[0].children[0];
        let prose = text_of(text, &chapter.body);
        assert!(prose.contains("> **Nora:** hola.") && prose.contains("> **¡Corre!**"));
        assert!(prose.contains("> **Guía.** dentro de un bloque"));
        assert_eq!(text_of(text, &chapter.notes), "> **Guía.** esta sí.\n\n");
        Ok(())
    }

    #[test]
    fn a_quotation_later_in_the_prose_stays_even_without_a_bold_label() -> Test {
        let kit = kit();
        let text = "# Episodio 1 · A\n\n## Capítulo 1 · B\n\nLlovía.\n\n> Dijo la carta: vuelve.\n\nFin.\n";
        let nodes = split_manuscript(text, &kit).ok_or("an episode file")?;
        assert!(nodes[0].children[0].notes.is_empty());
        assert!(text_of(text, &nodes[0].children[0].body).contains("> Dijo la carta"));
        Ok(())
    }

    #[test]
    fn a_quotation_that_opens_a_part_is_a_note_whatever_its_first_words() -> Test {
        let kit = kit();
        let text = "# Episodio 1 · A\n\n## Capítulo 3 · Edith\n\n### Parte I\n\n<!-- nota: Publicada el 1 de diciembre. -->\n<!-- un comentario mío -->\n\n> **Inventado, por confirmar:** la bufanda.\n\n> Partida en tres el 12 de diciembre.\n>\n> Sigue la misma nota.\n\n> **Tus cambios, el 12 por la tarde.** Más conversación.\n\nEdith llega.\n\n> Dijo la carta: vuelve.\n\nFin.\n\n### Parte II\n\nSegunda.\n";
        let nodes = split_manuscript(text, &kit).ok_or("an episode file")?;
        let first = &nodes[0].children[0].children[0];
        let notes = text_of(text, &first.notes);
        assert!(notes.contains("nota: Publicada"));
        assert!(notes.contains("Inventado, por confirmar"));
        assert!(notes.contains("Partida en tres") && notes.contains("Sigue la misma nota."));
        assert!(notes.contains("Tus cambios"));
        assert!(!notes.contains("Dijo la carta"));
        let prose = text_of(text, &first.body);
        assert!(prose.contains("<!-- un comentario mío -->"));
        assert!(prose.contains("Edith llega.") && prose.contains("> Dijo la carta: vuelve."));
        assert!(!prose.contains("Inventado") && !prose.contains("Partida en tres"));
        // The second part opens with prose: nothing of it is a note.
        assert!(nodes[0].children[0].children[1].notes.is_empty());
        Ok(())
    }

    #[test]
    fn a_quotation_that_opens_an_eve_or_a_chapter_without_parts_is_a_note() -> Test {
        let kit = kit();
        let text = "# Episodio 1 · A\n\n## Víspera · Lev\n\n> Lo que mueve. Lev corre.\n\nLev mira.\n\n## Capítulo 2 · B\n\n> **Sale de lo decidido:** x.\n\nTexto.\n";
        let nodes = split_manuscript(text, &kit).ok_or("an episode file")?;
        let eve = &nodes[0].children[0];
        assert_eq!(text_of(text, &eve.notes), "> Lo que mueve. Lev corre.\n\n");
        assert_eq!(text_of(text, &eve.body), "\nLev mira.\n\n");
        let chapter = &nodes[0].children[1];
        assert!(text_of(text, &chapter.notes).contains("Sale de lo decidido"));
        assert_eq!(text_of(text, &chapter.body), "\nTexto.\n");
        Ok(())
    }

    #[test]
    fn a_file_with_no_episode_or_chapter_heading_is_not_split() {
        let kit = kit();
        assert_eq!(split_manuscript("# Guía\n\nTexto.\n", &kit), None);
        assert_eq!(split_manuscript("### Parte I\n\nTexto.\n", &kit), None);
    }

    #[test]
    fn a_heading_inside_a_code_block_opens_nothing() -> Test {
        let kit = kit();
        let text = "# Episodio 1 · A\n\n```\n## Capítulo 9 · X\n```\n";
        let nodes = split_manuscript(text, &kit).ok_or("an episode file")?;
        assert!(nodes[0].children.is_empty());
        Ok(())
    }

    #[test]
    fn the_status_table_gives_each_chapter_its_state() {
        let kit = kit();
        let text = "| Cap. | Episodio | Estado |\n| --- | --- | --- |\n| 1 | 1 · A | Publicado |\n| 2 | 1 · A | Publicada el 2026-11-28 |\n| 3 | 2 · B | Sin empezar |\n";
        let rows = status_table(text, &kit);
        assert_eq!(rows.len(), 3);
        assert!(rows[0].published && rows[0].date.is_none());
        assert_eq!(rows[1].date.as_deref(), Some("2026-11-28"));
        assert!(!rows[2].published);
        assert_eq!(rows[2].chapter, 3);
    }

    #[test]
    fn a_table_without_the_columns_of_the_kit_says_nothing() {
        let kit = kit();
        assert!(status_table("| Regla | Decisión |\n| --- | --- |\n| 1 | x |\n", &kit).is_empty());
    }

    #[test]
    fn sections_run_to_the_next_heading_as_high() -> Test {
        let text = "# T\n\n## Uno\n\na\n\n### Dentro\n\nb\n\n## Dos\n\nc\n";
        let found = sections(text, 2);
        assert_eq!(found.len(), 2);
        assert_eq!(
            &text[found[0].body.0..found[0].body.1],
            "\na\n\n### Dentro\n\nb\n\n"
        );
        let named = section_named(text, &["dos".to_owned()]).ok_or("a section")?;
        assert_eq!(&text[named.body.0..named.body.1], "\nc\n");
        Ok(())
    }

    #[test]
    fn the_front_matter_of_a_file_is_not_prose_nor_a_heading_even_when_there_are_two() -> Test {
        let kit = kit();
        let text = "---\ntitle: A\n---\n\n---\n# nota\ntype: B\n---\n# Episodio 1 · A\n\nTexto.\n";
        let nodes = split_manuscript(text, &kit).ok_or("an episode file")?;
        assert_eq!(nodes.len(), 1);
        assert_eq!(text_of(text, &nodes[0].body), "\nTexto.\n");
        let found = sections(text, 0);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].title, "Episodio 1 · A");
        Ok(())
    }

    #[test]
    fn a_comment_that_opens_with_nota_is_an_editorial_note() -> Test {
        let kit = kit();
        let text = "# Episodio 1 · A\n\n## Capítulo 1 · B\n\nUno.\n\n<!-- nota: cortar aquí\nsi no cabe -->\n\nDos.\n\n<!-- un comentario mío -->\n\nFin.\n";
        let nodes = split_manuscript(text, &kit).ok_or("an episode file")?;
        let chapter = &nodes[0].children[0];
        assert_eq!(
            text_of(text, &chapter.notes),
            "<!-- nota: cortar aquí\nsi no cabe -->\n\n"
        );
        let prose = text_of(text, &chapter.body);
        assert!(
            prose.contains("Uno.")
                && prose.contains("Dos.")
                && prose.contains("<!-- un comentario mío -->")
        );
        assert!(!prose.contains("nota:"));
        Ok(())
    }

    #[test]
    fn a_comment_under_a_heading_says_who_tells_the_chapter() -> Test {
        let kit = kit();
        let text = "# Episodio 1 · A\n\n## Capítulo 3 · Greta\n<!-- vivarium: punto de vista = Greta Fletcher -->\n\nTexto.\n\n## Capítulo 4 · Aida\n\nTexto.\n";
        let nodes = split_manuscript(text, &kit).ok_or("an episode file")?;
        assert_eq!(
            nodes[0].children[0].point_of_view.as_deref(),
            Some("Greta Fletcher")
        );
        assert_eq!(nodes[0].children[1].point_of_view, None);
        // The comment stays in the prose of the chapter: nothing the author wrote leaves it.
        assert!(text_of(text, &nodes[0].children[0].body).contains("punto de vista"));
        Ok(())
    }

    #[test]
    fn a_note_before_the_label_does_not_hide_who_tells_the_chapter() -> Test {
        let kit = kit();
        let text = "# Episodio 1 · A\n\n## Capítulo 3 · Greta\n<!-- nota: acortar -->\n<!-- vivarium: punto de vista = Greta Fletcher -->\n\nTexto.\n\n### Parte I\n\nTexto.\n";
        let nodes = split_manuscript(text, &kit).ok_or("an episode file")?;
        let chapter = &nodes[0].children[0];
        assert_eq!(chapter.point_of_view.as_deref(), Some("Greta Fletcher"));
        assert_eq!(chapter.children[0].point_of_view, None);
        Ok(())
    }

    #[test]
    fn the_state_words_give_each_part_where_it_stands() {
        let kit = kit();
        let text = "| Cap. | Parte | Estado | Fecha |\n| --- | --- | --- | --- |\n| 6 | I | Publicada | 2026-12-10 |\n| 7 | II | Programada | 2026-12-13 |\n| 7 | III | Aprobada |  |\n| 8 | 1 | Borrador |  |\n| 9 (II) | | programada el 2026-12-20 |  |\n";
        let rows = status_table(text, &kit);
        let states: Vec<(u32, Option<u32>, PartState, Option<&str>)> = rows
            .iter()
            .map(|row| (row.chapter, row.part, row.state, row.date.as_deref()))
            .collect();
        assert_eq!(
            states,
            [
                (6, Some(1), PartState::Published, Some("2026-12-10")),
                (7, Some(2), PartState::Scheduled, Some("2026-12-13")),
                (7, Some(3), PartState::Approved, None),
                (8, Some(1), PartState::Draft, None),
                (9, Some(2), PartState::Scheduled, Some("2026-12-20")),
            ]
        );
        assert!(rows[0].published && !rows[1].published);
    }

    #[test]
    fn a_table_without_a_part_column_still_gives_the_chapter_state() {
        let kit = kit();
        let rows = status_table(
            "| Cap. | Estado |\n| --- | --- |\n| 3 | Publicado el 2026-11-20 |\n",
            &kit,
        );
        assert_eq!(rows[0].part, None);
        assert_eq!(rows[0].state, PartState::Published);
    }

    const PER_PART: &str = "| Parte | Episodio | Punto de vista | Estado | Fecha | Notas |\n| --- | --- | --- | --- | --- | --- |\n| Víspera 1 | 1 · A | Lev | publicada | 15 nov 2026 | Salió dentro del capítulo 1 |\n| Capítulo 1 | 1 · A | Edith | publicada | 15 nov 2026 | Una sola parte |\n| Capítulo 3 (I) | 2 · B | Edith | publicada | 17 nov 2026 | |\n| Capítulo 8 (IV) | 4 · D | Aida | borrador | 1 ene 2027 | |\n| Víspera 4 | 4 · D | Kelly | programada | 1 de enero de 2027 | |\n| Episodio 9 | 9 · I | | borrador | | |\n";

    #[test]
    fn a_table_with_one_row_for_each_part_gives_each_its_state_day_and_narrator() {
        let kit = kit();
        let rows = status_table(PER_PART, &kit);
        let seen: Vec<String> = rows
            .iter()
            .map(|row| {
                format!(
                    "{} {} {:?} {:?} {} {}",
                    row.opening.as_deref().unwrap_or("-"),
                    row.chapter,
                    row.part,
                    row.state,
                    row.date.as_deref().unwrap_or("-"),
                    row.point_of_view.as_deref().unwrap_or("-"),
                )
            })
            .collect();
        assert_eq!(
            seen,
            [
                "eve 1 None Published 2026-11-15 Lev",
                "- 1 None Published 2026-11-15 Edith",
                "- 3 Some(1) Published 2026-11-17 Edith",
                "- 8 Some(4) Draft 2027-01-01 Aida",
                "eve 4 None Scheduled 2027-01-01 Kelly",
            ]
        );
        assert!(rows.iter().all(|row| row.labelled));
    }

    #[test]
    fn the_columns_are_found_by_their_header_without_case_or_accents() {
        let kit = kit();
        let text = "| PIEZA | ESTADO | punto DE vista |\n| --- | --- | --- |\n| Capítulo 2 | Publicada | Aida |\n";
        let rows = status_table(text, &kit);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].chapter, 2);
        assert_eq!(rows[0].point_of_view.as_deref(), Some("Aida"));
    }

    #[test]
    fn a_day_in_words_is_read_with_the_month_in_full_or_cut() {
        let kit = kit();
        let months = &kit.bring_in.retired.months;
        assert_eq!(
            day_in_words("15 nov 2026", months).as_deref(),
            Some("2026-11-15")
        );
        assert_eq!(
            day_in_words("1 sept 2027", months).as_deref(),
            Some("2027-09-01")
        );
        assert_eq!(
            day_in_words("11 de diciembre de 2026", months).as_deref(),
            Some("2026-12-11")
        );
        assert_eq!(day_in_words("sin fecha", months), None);
        assert_eq!(day_in_words("31 feb 2026", months), None);
    }
}

//! The author's voice as plain Markdown: the traits of the current voice, what the author declares
//! and the passages they mark as "this is it" for the ideal voice, the gaps between the two, and the
//! dated log. Every change splices only the lines it concerns and leaves every other byte alone.

pub(crate) mod practice;
pub(crate) mod preferences;
pub(crate) mod voice_traits;

use std::ops::Range;

use crate::front::frontmatter::split;
use crate::text::document::closing_of;
use crate::voice::voice_traits::{eol_of, quoted, read_link, write_link};

/// What opens the note under a marked passage.
const NOTE: &str = "Nota: ";

/// The heading that opens the marked passages of the ideal voice.
pub(crate) const PASSAGES_HEADING: &str = "## Esto es";

/// A passage the author marked as theirs, with where and when.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Passage {
    /// The exact text.
    pub text: String,
    /// The title of the work it came from.
    pub work: String,
    /// Where in the work, as the kit's compact labels give it.
    pub place: String,
    /// The day, as `YYYY-MM-DD`.
    pub date: String,
    /// The part it was taken from, as a relative link.
    pub link: Option<String>,
    /// What the author likes about it, in one line; empty when they have not said.
    pub note: String,
}

/// A place where the current voice does not yet reach the ideal one, with an example.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gap {
    /// What the gap is.
    pub title: String,
    /// The example, as quoted from the work.
    pub text: String,
    /// The part of the example the author would cut, when there is one.
    pub cut: Option<String>,
    /// The title of the work it came from.
    pub work: String,
    /// Where in the work.
    pub place: String,
    /// The day, as `YYYY-MM-DD`.
    pub date: String,
}

/// One line of the voice's dated log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogEntry {
    /// The day, as `YYYY-MM-DD`; in a log written by hand, the words the author gave it.
    pub date: String,
    /// What kind of change it was.
    pub kind: String,
    /// What changed, on one line.
    pub text: String,
}

/// A new voice file: its front matter and its heading.
#[must_use]
pub fn new_file(role: &str, title: &str) -> String {
    format!("---\ntype: Voice\nx-vivarium-voice: {role}\n---\n\n# {title}\n")
}

/// The index of the voice package.
#[must_use]
pub fn new_index() -> String {
    "---\nokf_version: \"0.3\"\ntitle: Voz\ntype: Voice\n---\n".to_owned()
}

/// How many times a phrase is in a text, ignoring case, without counting overlaps. An empty phrase is in no text.
#[must_use]
pub fn occurrences(text: &str, phrase: &str) -> usize {
    let phrase = phrase.trim().to_lowercase();
    if phrase.is_empty() {
        return 0;
    }
    text.to_lowercase().matches(phrase.as_str()).count()
}

/// The dated log, empty.
#[must_use]
pub fn new_log() -> String {
    "---\ntype: Voice\nx-vivarium-voice: log\n---\n\n# Registro\n".to_owned()
}

fn lines_of(text: &str) -> Vec<(usize, &str)> {
    let mut at = 0;
    text.split_inclusive('\n')
        .map(|line| {
            let start = at;
            at += line.len();
            (start, line)
        })
        .collect()
}

fn content(line: &str) -> &str {
    line.trim_end_matches(['\n', '\r'])
}

fn heading_line(body: &str) -> Option<(usize, usize)> {
    lines_of(body)
        .into_iter()
        .find(|(_, line)| content(line).starts_with("# "))
        .map(|(start, line)| (start, start + line.len()))
}

fn passages_at(body: &str) -> Option<usize> {
    lines_of(body)
        .into_iter()
        .find(|(_, line)| content(line).trim_end() == PASSAGES_HEADING)
        .map(|(start, _)| start)
}

/// What the author declares for the ideal voice: the text between the title and the marked passages.
#[must_use]
pub fn declared(source: &str) -> String {
    let body = split(source).body;
    let from = heading_line(body).map_or(0, |(_, end)| end);
    let to = passages_at(body).unwrap_or(body.len()).max(from);
    body[from..to].trim().to_owned()
}

/// The file with the declared text replaced; the marked passages and everything above stay as they were.
#[must_use]
pub fn with_declared(source: &str, text: &str) -> String {
    let front = split(source);
    let at = source.len() - front.body.len();
    let body = front.body;
    let from = heading_line(body).map_or(0, |(_, end)| end);
    let to = passages_at(body).unwrap_or(body.len()).max(from);
    let mut head = source[..at + from].to_owned();
    if !head.is_empty() && !head.ends_with('\n') {
        head.push('\n');
    }
    let tail = &body[to..];
    let text = text.trim();
    if !text.is_empty() {
        head.push('\n');
        head.push_str(text);
        head.push('\n');
    }
    if !tail.is_empty() {
        head.push('\n');
        head.push_str(tail);
    }
    head
}

fn meta(work: &str, place: &str, date: &str) -> String {
    let mut parts = vec![work, place, date];
    parts.retain(|part| !part.is_empty());
    format!("*{}*", parts.join(" · "))
}

fn read_meta(line: &str) -> Option<(String, String, String)> {
    let inner = line.trim().strip_prefix('*')?.strip_suffix('*')?;
    let parts: Vec<&str> = inner.split(" · ").collect();
    let (date, rest) = parts.split_last()?;
    let (work, place) = rest.split_first()?;
    Some(((*work).to_owned(), place.join(" · "), (*date).to_owned()))
}

/// A quoted passage, the heading above it when there is one, the line that says where it is from
/// and the note under it.
struct Entry {
    title: Option<String>,
    text: String,
    work: String,
    place: String,
    date: String,
    note: String,
    /// From the first line of the quote to the last line of the entry, with its line ending.
    span: Range<usize>,
    /// The quote's own lines, without the last line ending.
    quote: Range<usize>,
    /// The line of the note, without its line ending.
    noted: Option<Range<usize>>,
    /// Where the line that says where it is from ends, without its line ending.
    meta_end: usize,
}

#[derive(Default)]
struct Reading<'a> {
    out: Vec<Entry>,
    title: Option<String>,
    quote: Vec<&'a str>,
    at: Range<usize>,
}

impl<'a> Reading<'a> {
    fn line(&mut self, start: usize, raw: &'a str) {
        let line = content(raw);
        if let Some(rest) = line.strip_prefix('>') {
            if self.quote.is_empty() {
                self.at.start = start;
            }
            self.quote.push(rest.strip_prefix(' ').unwrap_or(rest));
            self.at.end = start + line.len();
        } else if !self.quote.is_empty() {
            if !line.trim().is_empty() {
                self.close(start, raw);
            }
        } else if let Some(heading) = line.strip_prefix("### ") {
            self.title = Some(heading.trim().to_owned());
        } else if line.starts_with("## ") {
            self.title = None;
        } else if let Some(note) = line.strip_prefix(NOTE) {
            self.note(start, raw, note);
        }
    }

    fn close(&mut self, start: usize, raw: &str) {
        let line = content(raw);
        if let Some((work, place, date)) = read_meta(line) {
            self.out.push(Entry {
                title: self.title.clone(),
                text: self.quote.join("\n"),
                work,
                place,
                date,
                note: String::new(),
                span: self.at.start..start + raw.len(),
                quote: self.at.clone(),
                noted: None,
                meta_end: start + line.len(),
            });
        }
        self.quote.clear();
    }

    /// A note belongs to the passage right above it: only blank lines between them.
    fn note(&mut self, start: usize, raw: &str, note: &str) {
        let Some(last) = self.out.last_mut() else {
            return;
        };
        if last.noted.is_none() {
            note.trim().clone_into(&mut last.note);
            last.noted = Some(start..start + content(raw).len());
            last.span.end = start + raw.len();
        }
    }
}

fn read_entries(source: &str, from: usize) -> Vec<Entry> {
    let mut reading = Reading::default();
    let mut at = from;
    for raw in source[from..].split_inclusive('\n') {
        reading.line(at, raw);
        at += raw.len();
    }
    reading.out
}

fn body_start(source: &str) -> usize {
    source.len() - split(source).body.len()
}

fn passage_entries(source: &str) -> Vec<Entry> {
    let body = split(source).body;
    let from = passages_at(body).unwrap_or(body.len());
    read_entries(source, body_start(source) + from)
}

fn passage_of(entry: &Entry) -> Passage {
    let (place, link) = read_link(&entry.place);
    Passage {
        text: entry.text.clone(),
        work: entry.work.clone(),
        place,
        date: entry.date.clone(),
        link,
        note: entry.note.clone(),
    }
}

/// The passages marked in an ideal voice file, oldest first.
#[must_use]
pub fn passages(source: &str) -> Vec<Passage> {
    passage_entries(source).iter().map(passage_of).collect()
}

fn appended(source: &str, block: &str) -> String {
    let eol = eol_of(source);
    let mut out = source.to_owned();
    if !out.ends_with('\n') {
        out.push_str(eol);
    }
    out.push_str(eol);
    out.push_str(&block.replace('\n', eol));
    out
}

/// The file with one more marked passage at its end, or the same file when that text is already marked.
#[must_use]
pub fn add_passage(source: &str, passage: &Passage) -> String {
    if passages(source)
        .iter()
        .any(|seen| seen.text == passage.text)
    {
        return source.to_owned();
    }
    let mut out = source.to_owned();
    if passages_at(split(source).body).is_none() {
        out = appended(&out, &format!("{PASSAGES_HEADING}\n"));
    }
    let place = write_link(&passage.place, passage.link.as_deref());
    let mut block = format!(
        "{}\n\n{}\n",
        quoted(&passage.text),
        meta(&passage.work, &place, &passage.date)
    );
    if !passage.note.trim().is_empty() {
        block.push_str(&format!("\n{NOTE}{}\n", one_line(&passage.note)));
    }
    appended(&out, &block)
}

fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The file with the note of the passage at `index` saying `note`; an empty note takes its line away.
#[must_use]
pub fn set_passage_note(source: &str, index: usize, note: &str) -> Option<String> {
    let entry = passage_entries(source).into_iter().nth(index)?;
    let note = one_line(note);
    if note == entry.note {
        return Some(source.to_owned());
    }
    let eol = eol_of(source);
    let mut out = source.to_owned();
    match (entry.noted, note.is_empty()) {
        (Some(line), false) => out.replace_range(line, &format!("{NOTE}{note}")),
        (Some(line), true) => {
            let after = source[line.end..].len()
                - source[line.end..].trim_start_matches(['\r', '\n']).len();
            out.replace_range(
                entry.meta_end..line.end + after,
                &format!("{eol}{}", if after > eol.len() { eol } else { "" }),
            );
        }
        (None, true) => {}
        (None, false) => out.insert_str(entry.meta_end, &format!("{eol}{eol}{NOTE}{note}")),
    }
    Some(out)
}

/// The file without the passage at `index`.
#[must_use]
pub fn remove_passage(source: &str, index: usize) -> Option<String> {
    let entry = passage_entries(source).into_iter().nth(index)?;
    let rest = source[entry.span.end..].trim_start_matches(['\r', '\n']);
    let mut out = source[..entry.span.start].to_owned();
    if rest.is_empty() {
        out.truncate(out.trim_end_matches(['\r', '\n']).len());
        out.push_str(eol_of(source));
    } else {
        out.push_str(rest);
    }
    Some(out)
}

/// The file with the passage at `index` quoting `text` instead.
#[must_use]
pub fn set_passage_text(source: &str, index: usize, text: &str) -> Option<String> {
    let entry = passage_entries(source).into_iter().nth(index)?;
    let mut out = source.to_owned();
    out.replace_range(
        entry.quote,
        &quoted(text.trim()).replace('\n', eol_of(source)),
    );
    Some(out)
}

/// The gaps recorded in a distance file, oldest first.
#[must_use]
pub fn gaps(source: &str) -> Vec<Gap> {
    read_entries(source, body_start(source))
        .into_iter()
        .filter_map(|entry| {
            let Entry {
                title,
                text,
                work,
                place,
                date,
                ..
            } = entry;
            let title = title?;
            let (text, cut) = match text.split_once("~~").and_then(|(before, rest)| {
                rest.split_once("~~")
                    .map(|(cut, after)| (before.to_owned(), cut.to_owned(), after.to_owned()))
            }) {
                Some((before, cut, after)) => (format!("{before}{cut}{after}"), Some(cut)),
                None => (text, None),
            };
            Some(Gap {
                title,
                text,
                cut,
                work,
                place,
                date,
            })
        })
        .collect()
}

/// The file with one more gap at its end, or the same file when that gap and example are recorded.
#[must_use]
pub fn add_gap(source: &str, gap: &Gap) -> String {
    if gaps(source)
        .iter()
        .any(|seen| seen.title == gap.title && seen.text == gap.text)
    {
        return source.to_owned();
    }
    let shown = match gap.cut.as_deref().filter(|cut| !cut.is_empty()) {
        Some(cut) if gap.text.contains(cut) => gap.text.replacen(cut, &format!("~~{cut}~~"), 1),
        _ => gap.text.clone(),
    };
    appended(
        source,
        &format!(
            "### {}\n\n{}\n\n{}\n",
            gap.title.replace('\n', " "),
            quoted(&shown),
            meta(&gap.work, &gap.place, &gap.date)
        ),
    )
}

/// One line of the log, to append.
#[must_use]
pub(crate) fn log_line(entry: &LogEntry) -> String {
    format!(
        "- {} · {} · {}\n",
        entry.date,
        entry.kind,
        entry.text.split_whitespace().collect::<Vec<_>>().join(" ")
    )
}

/// The file with one more line at its end, unless its last line is that same one already.
#[must_use]
pub fn append_log(source: &str, entry: &LogEntry) -> String {
    let line = log_line(entry);
    if source.lines().last().map(str::trim_end) == Some(line.trim_end()) {
        return source.to_owned();
    }
    let mut out = source.to_owned();
    if !out.ends_with('\n') {
        out.push('\n');
    }
    // A line written inside code she left open would be code.
    let closing = closing_of(source.trim_end_matches(['\n', '\r']));
    if !closing.is_empty() {
        out.push_str(closing.trim_start_matches(['\n', '\r']));
        out.push('\n');
    }
    if !out.contains("\n- ") {
        out.push('\n');
    }
    out.push_str(&line);
    out
}

/// The entries of the log, oldest first. Vivarium writes `- 2026-12-09 · current · …`; a log the author wrote by hand,
/// `- **15 a 17 nov 2026.** …`, gives its bold words as the day and the rest as a note.
#[must_use]
pub fn log_entries(source: &str) -> Vec<LogEntry> {
    split(source)
        .body
        .lines()
        .filter_map(|line| line.strip_prefix("- "))
        .filter_map(|line| hand_entry(line).or_else(|| dotted_entry(line)))
        .collect()
}

fn dotted_entry(line: &str) -> Option<LogEntry> {
    let mut parts = line.splitn(3, " · ");
    Some(LogEntry {
        date: parts.next()?.to_owned(),
        kind: parts.next()?.to_owned(),
        text: parts.next()?.to_owned(),
    })
}

/// A line of a log written by hand: its bold opening words say when (up to their first comma), and the rest what happened.
fn hand_entry(line: &str) -> Option<LogEntry> {
    let (lead, rest) = line.strip_prefix("**")?.split_once("**")?;
    let lead = lead.trim().trim_end_matches(['.', ':']).trim();
    let (date, title) = lead.split_once(", ").unwrap_or((lead, ""));
    if date.is_empty() {
        return None;
    }
    let mut title: String = title.to_owned();
    if let Some(first) = title.chars().next() {
        title.replace_range(..first.len_utf8(), &first.to_uppercase().to_string());
        title.push_str(". ");
    }
    Some(LogEntry {
        date: date.to_owned(),
        kind: "note".to_owned(),
        text: format!("{title}{}", rest.trim()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_phrase_is_counted_without_case_and_without_overlaps() {
        assert_eq!(
            occurrences("Y Nora contaba, y nora contaba.", ", y nora contaba"),
            1
        );
        assert_eq!(
            occurrences("y Nora contaba, y nora contaba.", "y nora contaba"),
            2
        );
        assert_eq!(occurrences("aaaa", "aa"), 2);
        assert_eq!(occurrences("algo", " "), 0);
    }

    fn passage(text: &str) -> Passage {
        Passage {
            text: text.to_owned(),
            work: "Tidewater".to_owned(),
            place: "Ep. 3 · Cap. 5 · (II)".to_owned(),
            date: "2026-12-09".to_owned(),
            ..Passage::default()
        }
    }

    #[test]
    fn declared_text_stands_apart_from_the_title() {
        let source = with_declared(&new_file("ideal", "Voz"), "Uno.");
        assert_eq!(
            source,
            "---\ntype: Voice\nx-vivarium-voice: ideal\n---\n\n# Voz\n\nUno.\n"
        );
    }

    #[test]
    fn declared_text_and_marked_passages_are_edited_apart() {
        let source = new_file("ideal", "Ficción por entregas");
        let source = add_passage(&source, &passage("Ninguna estaba hecha."));
        assert_eq!(declared(&source), "");
        let declared_source = with_declared(&source, "Quiero que los objetos hablen.");
        assert_eq!(declared(&declared_source), "Quiero que los objetos hablen.");
        assert_eq!(passages(&declared_source), passages(&source));
        let again = add_passage(&declared_source, &passage("Otra frase.\n\nY otra."));
        assert_eq!(passages(&again).len(), 2);
        assert_eq!(passages(&again)[1].text, "Otra frase.\n\nY otra.");
        assert_eq!(passages(&again)[0].place, "Ep. 3 · Cap. 5 · (II)");
        assert_eq!(
            add_passage(&again, &passage("Otra frase.\n\nY otra.")),
            again
        );
        let cleared = with_declared(&again, "");
        assert_eq!(declared(&cleared), "");
        assert_eq!(passages(&cleared), passages(&again));
    }

    #[test]
    fn a_passage_keeps_its_link_and_note_and_only_its_own_lines_change() {
        let source = new_file("ideal", "Voz").replace('\n', "\r\n");
        let linked = Passage {
            link: Some("../../obra/una parte.md".to_owned()),
            ..passage("Primera.")
        };
        let source = add_passage(&add_passage(&source, &linked), &passage("Segunda."));
        assert_eq!(passages(&source)[0], linked);
        let noted = set_passage_note(&source, 0, "  El gesto\ncarga. ").unwrap_or_default();
        assert_eq!(passages(&noted)[0].note, "El gesto carga.");
        assert_eq!(passages(&noted)[1], passages(&source)[1]);
        assert_eq!(
            set_passage_note(&noted, 0, "").as_deref(),
            Some(source.as_str())
        );
        let second = set_passage_note(&source, 1, "Sí.").unwrap_or_default();
        assert_eq!(
            set_passage_note(&second, 1, "").as_deref(),
            Some(source.as_str())
        );
        let changed = set_passage_text(&noted, 0, "Otra.").unwrap_or_default();
        assert_eq!(changed, noted.replace("> Primera.", "> Otra."));
        let gone = remove_passage(&source, 0).unwrap_or_default();
        assert_eq!(passages(&gone), [passage("Segunda.")]);
        let alone = remove_passage(&gone, 0).unwrap_or_default();
        assert!(passages(&alone).is_empty() && alone.ends_with("## Esto es\r\n"));
    }

    #[test]
    fn a_gap_keeps_its_cut_and_its_example() {
        let source = new_file("distance", "Ficción por entregas");
        let gap = Gap {
            title: "Explicar después del gesto".to_owned(),
            text: "con las manos, como hacía su padre,".to_owned(),
            cut: Some(", como hacía su padre,".to_owned()),
            work: "Tidewater".to_owned(),
            place: "Ep. 3".to_owned(),
            date: "2026-12-09".to_owned(),
        };
        let written = add_gap(&source, &gap);
        assert!(written.contains("~~, como hacía su padre,~~"));
        assert_eq!(gaps(&written), std::slice::from_ref(&gap));
        assert_eq!(add_gap(&written, &gap), written);
    }

    #[test]
    fn a_log_written_by_hand_reads_its_bold_words_as_the_day() {
        let log = "---\ntype: Voice\n---\n\n# Registro\nUna línea por hito.\n\n- **15 a 17 nov 2026.** Primeros capítulos.\n- **1 dic, sus textos propios.** Su frase es larga.\n- 2026-12-09 · current · Diálogo con raya\n";
        let entries = log_entries(log);
        assert_eq!(entries.len(), 3);
        assert_eq!(
            (
                entries[0].date.as_str(),
                entries[0].kind.as_str(),
                entries[0].text.as_str()
            ),
            ("15 a 17 nov 2026", "note", "Primeros capítulos.")
        );
        assert_eq!(
            (entries[1].date.as_str(), entries[1].text.as_str()),
            ("1 dic", "Sus textos propios. Su frase es larga.")
        );
        assert_eq!(entries[2].kind, "current");
    }

    #[test]
    fn the_log_appends_once_and_reads_back() {
        let entry = LogEntry {
            date: "2026-12-09".to_owned(),
            kind: "current".to_owned(),
            text: "Diálogo\ncon raya".to_owned(),
        };
        let log = append_log(&new_log(), &entry);
        assert_eq!(append_log(&log, &entry), log);
        assert_eq!(log_entries(&log)[0].text, "Diálogo con raya");
        assert_eq!(log_entries(&log).len(), 1);
    }

    #[test]
    fn a_line_of_the_log_added_after_code_left_open_is_not_code() {
        let entry = LogEntry {
            date: "2026-12-09".to_owned(),
            kind: "current".to_owned(),
            text: "Diálogo con raya".to_owned(),
        };
        for open in ["```\nabierto\n", "```\nabierto"] {
            let source = format!("{}\n{open}", new_log());
            assert_eq!(
                append_log(&source, &entry),
                format!("{}\n```\nabierto\n```\n\n{}", new_log(), log_line(&entry))
            );
        }
    }
}

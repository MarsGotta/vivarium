//! The author's voice as plain Markdown: the traits of the current voice, what the author declares
//! and the passages they mark as "this is it" for the ideal voice, the gaps between the two, and the
//! dated log. Every change splices only the lines it concerns and leaves every other byte alone.

use crate::split;

/// The heading that opens the marked passages of the ideal voice.
pub const PASSAGES_HEADING: &str = "## Esto es";

/// A passage the author marked as theirs, with where and when.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Passage {
    /// The exact text.
    pub text: String,
    /// The title of the work it came from.
    pub work: String,
    /// Where in the work, as the kit's compact labels give it.
    pub place: String,
    /// The day, as `YYYY-MM-DD`.
    pub date: String,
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

fn is_bullet(line: &str) -> bool {
    content(line).starts_with("- ")
}

/// The traits of a current voice: its list items, in order.
#[must_use]
pub fn traits(source: &str) -> Vec<String> {
    split(source)
        .body
        .lines()
        .filter_map(|line| line.strip_prefix("- "))
        .map(|item| item.trim().to_owned())
        .filter(|item| !item.is_empty())
        .collect()
}

/// The file with its list items replaced by `items`: the first item's place takes them all and every
/// other line stays where it was.
#[must_use]
pub fn with_traits(source: &str, items: &[String]) -> String {
    let front = split(source);
    let start = source.len() - front.body.len();
    let mut out = String::from(&source[..start]);
    let list: String = items.iter().map(|item| format!("- {item}\n")).collect();
    let mut placed = false;
    for (_, line) in lines_of(front.body) {
        if is_bullet(line) {
            if !placed {
                out.push_str(&list);
                placed = true;
            }
        } else {
            out.push_str(line);
        }
    }
    if !placed && !list.is_empty() {
        if !out.ends_with('\n') {
            out.push('\n');
        }
        out.push('\n');
        out.push_str(&list);
    }
    out
}

/// The file with one more trait at the end of its list.
#[must_use]
pub fn add_trait(source: &str, item: &str) -> String {
    let mut all = traits(source);
    if all.iter().any(|existing| existing == item) {
        return source.to_owned();
    }
    all.push(item.to_owned());
    with_traits(source, &all)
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
    let inner = content(line).trim().strip_prefix('*')?.strip_suffix('*')?;
    let parts: Vec<&str> = inner.split(" · ").collect();
    let (date, rest) = parts.split_last()?;
    let (work, place) = rest.split_first()?;
    Some(((*work).to_owned(), place.join(" · "), (*date).to_owned()))
}

fn quote_block(text: &str) -> String {
    text.lines()
        .map(|line| {
            if line.is_empty() {
                ">\n".to_owned()
            } else {
                format!("> {line}\n")
            }
        })
        .collect()
}

/// A quoted passage, the heading above it when there is one, and the line that says where it is from.
struct Entry {
    title: Option<String>,
    text: String,
    work: String,
    place: String,
    date: String,
}

fn read_entries(body: &str) -> Vec<Entry> {
    let mut out = Vec::new();
    let mut title = None;
    let mut quote: Vec<&str> = Vec::new();
    let mut quoting = false;
    for line in body.lines() {
        if let Some(rest) = line.strip_prefix('>') {
            quote.push(rest.strip_prefix(' ').unwrap_or(rest));
            quoting = true;
        } else if quoting && line.trim().is_empty() {
            continue;
        } else if quoting {
            if let Some((work, place, date)) = read_meta(line) {
                out.push(Entry {
                    title: title.clone(),
                    text: quote.join("\n"),
                    work,
                    place,
                    date,
                });
            }
            quote.clear();
            quoting = false;
        } else if let Some(heading) = line.strip_prefix("### ") {
            title = Some(heading.trim().to_owned());
        } else if line.starts_with("## ") {
            title = None;
        }
    }
    out
}

/// The passages marked in an ideal voice file, oldest first.
#[must_use]
pub fn passages(source: &str) -> Vec<Passage> {
    let body = split(source).body;
    let from = passages_at(body).unwrap_or(body.len());
    read_entries(&body[from..])
        .into_iter()
        .map(|entry| Passage {
            text: entry.text,
            work: entry.work,
            place: entry.place,
            date: entry.date,
        })
        .collect()
}

fn appended(source: &str, block: &str) -> String {
    let mut out = source.to_owned();
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out.push('\n');
    out.push_str(block);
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
    appended(
        &out,
        &format!(
            "{}\n{}\n",
            quote_block(&passage.text),
            meta(&passage.work, &passage.place, &passage.date)
        ),
    )
}

/// The gaps recorded in a distance file, oldest first.
#[must_use]
pub fn gaps(source: &str) -> Vec<Gap> {
    read_entries(split(source).body)
        .into_iter()
        .filter_map(|entry| {
            let Entry {
                title,
                text,
                work,
                place,
                date,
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
            "### {}\n\n{}\n{}\n",
            gap.title.replace('\n', " "),
            quote_block(&shown),
            meta(&gap.work, &gap.place, &gap.date)
        ),
    )
}

/// One line of the log, to append.
#[must_use]
pub fn log_line(entry: &LogEntry) -> String {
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
        }
    }

    #[test]
    fn traits_are_the_list_items_and_replacing_them_keeps_the_other_lines() {
        let source = new_file("current", "Ficción por entregas");
        let source = add_trait(&source, "Diálogo con raya.");
        let source = add_trait(&source, "Objetos que vuelven.");
        assert_eq!(
            traits(&source),
            ["Diálogo con raya.", "Objetos que vuelven."]
        );
        let noted = source.replace("# Ficción", "Nota mía\n\n# Ficción");
        let replaced = with_traits(&noted, &["Una sola.".to_owned()]);
        assert!(replaced.contains("Nota mía"));
        assert_eq!(traits(&replaced), ["Una sola."]);
        assert_eq!(add_trait(&source, "Diálogo con raya."), source);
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
}

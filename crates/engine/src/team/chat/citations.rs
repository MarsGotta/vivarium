//! The words a reply quotes, looked up in the work with no model: each with the place that has them, so
//! the author can open it, or with none when Vivarium does not find them. A link to a file of the work
//! that is not there is left as its words.

use std::path::Path;

use vivarium_core::{Fences, Folded, Kit, bare_letters, split, unlink};

use crate::material::canon;
use crate::roots;
use crate::store::Directory;
use crate::team::chat::{
    ChatCitation, ChatPlace, ChatPlaceKind, ChatTurn, Conversation, documents,
};
use crate::tree;

/// The most quotes one answer is checked for.
const MOST: usize = 20;
/// The fewest words that make a quote.
const WORDS: usize = 4;
/// The work's own documents whose names are fixed, beside the outline, which she can rename.
const DOCUMENTS: [(&str, &str); 3] = [
    ("zeed.md", "Semilla"),
    ("tone.md", "Tono"),
    ("where-we-are.md", "Dónde estamos"),
];

/// Looks up what the last turn's answer quotes and unlinks what it links that is not there. `cards`
/// are the texts this reply proposes.
pub(crate) fn settle(work: &Directory, kit: &Kit, conversation: &mut Conversation, cards: &[&str]) {
    let Some((turn, earlier)) = conversation.turns.split_last_mut() else {
        return;
    };
    turn.citations = Vec::new();
    if !work.is_current() {
        return;
    }
    let nodes = tree::scan_open(work, kit);
    turn.answer = unlink(&turn.answer, |target| there(work, &nodes, target));
    let quotes = quotes(&turn.answer);
    if quotes.is_empty() {
        return;
    }
    let quotes = without_the_title(work, quotes);
    let outline = documents::label(work, kit, documents::OUTLINE);
    turn.citations = cited(
        &Corpus::read(work, &nodes, turn, outline),
        turn,
        earlier,
        cards,
        quotes,
    );
}

/// The quotes that are more than what the work's own page says of it, such as its title.
fn without_the_title(work: &Directory, mut quotes: Vec<String>) -> Vec<String> {
    let page = work.read(Path::new("index.md")).unwrap_or_default();
    let said = String::from_utf8(page).unwrap_or_default();
    let said: Vec<String> = split(&said).front.lines().map(folded).collect();
    quotes.retain(|quote| {
        let parts = segments(quote);
        !said.iter().any(|line| in_order(line, &parts).is_some())
    });
    quotes
}

/// Whether a link's destination stays: anything that is not a file of the work, or one that is there.
fn there(work: &Directory, nodes: &[tree::Node], target: &str) -> bool {
    let path = target.split(['#', '?']).next().unwrap_or_default();
    let path = path.replace("%20", " ");
    if target.contains(':') || !path.ends_with(".md") {
        return true;
    }
    let path = path.trim_start_matches("./").trim_start_matches("../");
    let plain = Path::new(path)
        .components()
        .all(|part| matches!(part, std::path::Component::Normal(_)));
    plain && (nodes.iter().any(|node| node.id == path) || work.read(Path::new(path)).is_ok())
}

fn cited(
    corpus: &Corpus,
    turn: &ChatTurn,
    earlier: &[ChatTurn],
    cards: &[&str],
    quotes: Vec<String>,
) -> Vec<ChatCitation> {
    let asked: Vec<String> = earlier
        .iter()
        .chain([turn])
        .map(|turn| folded(&turn.question))
        .collect();
    let said: Vec<String> = earlier
        .iter()
        .map(|turn| folded(&turn.answer))
        .chain(turn.proposals.iter().map(|card| folded(&card.replacement)))
        .chain(cards.iter().map(|card| folded(card)))
        .collect();
    let mut out: Vec<ChatCitation> = Vec::new();
    for quote in quotes {
        let parts = segments(&quote);
        let within = |texts: &[String]| texts.iter().any(|text| in_order(text, &parts).is_some());
        if parts.is_empty() || within(&asked) || out.iter().any(|cited| cited.quote == quote) {
            continue;
        }
        let place = corpus.find(&parts);
        if place.is_some() || !within(&said) {
            out.push(ChatCitation { quote, place });
        }
        if out.len() == MOST {
            break;
        }
    }
    out
}

/// The quotes of an answer: what stands between quotation marks, and its blockquotes.
fn quotes(answer: &str) -> Vec<String> {
    let mut found = Vec::new();
    let (mut prose, mut block, mut fences) = (String::new(), String::new(), Fences::default());
    for line in answer.lines().chain([""]) {
        // An answer indents a list's code as far as it likes, so its rows are read without their indentation.
        let line = line.trim();
        let code = fences.code(line);
        let quoted = line.strip_prefix('>').map(str::trim).filter(|_| !code);
        match quoted {
            Some(text) if !text.is_empty() => {
                block.push_str(text.trim_start_matches('>').trim());
                block.push(' ');
                continue;
            }
            _ if !block.is_empty() => {
                found.push(std::mem::take(&mut block));
            }
            _ => {}
        }
        if line.is_empty() || code || quoted.is_some() {
            marked(&prose, &mut found);
            prose.clear();
        } else {
            prose.push_str(line);
            prose.push(' ');
        }
    }
    marked(&prose, &mut found);
    found
        .iter()
        .map(|quote| trimmed(quote).to_owned())
        .filter(|quote| {
            quote
                .split_whitespace()
                .filter(|word| word.chars().any(char::is_alphanumeric))
                .count()
                >= WORDS
        })
        .collect()
}

/// A quote without the marks around it and the punctuation the answer closed it with.
fn trimmed(quote: &str) -> &str {
    quote
        .trim()
        .trim_matches(|c: char| c.is_whitespace() || "«»“”\"*_.,;:".contains(c))
}

/// The mark that closes a quotation opened by `c`, when `c` opens one.
fn closing(c: char) -> Option<char> {
    [('«', '»'), ('“', '”'), ('"', '"')]
        .into_iter()
        .find_map(|(open, close)| (open == c).then_some(close))
}

/// What a paragraph of the answer holds between quotation marks, outermost first.
fn marked(paragraph: &str, found: &mut Vec<String>) {
    let mut open: Option<(char, usize)> = None;
    let mut depth = 0;
    for (at, c) in paragraph.char_indices() {
        match open {
            None => {
                open = closing(c).map(|close| (close, at + c.len_utf8()));
                depth = 0;
            }
            Some((close, from)) if c == close && depth == 0 => {
                found.push(paragraph[from..at].to_owned());
                open = None;
            }
            Some((close, _)) => {
                depth += i32::from(c == '«' && close == '»') - i32::from(c == '»' && close == '»');
            }
        }
    }
}

/// How one character compares: without case or accents, every quotation mark and dash alike, and the
/// stroke between two lines of verse as the space it stands for.
fn fold(c: char) -> Option<char> {
    Some(match c {
        '«' | '»' | '“' | '”' | '‘' | '’' | '\'' | '"' => '"',
        '‐' | '‑' | '–' | '—' | '―' => '-',
        '*' | '_' | '`' | '~' | '[' | ']' | '\\' => return None,
        c if c.is_whitespace() || c == '/' => ' ',
        c => bare_letters(c).next()?,
    })
}

/// Where the destination of a link ends, when one opens at `end`, just after its words.
fn past_destination(source: &str, end: usize) -> usize {
    let rest = &source[end..];
    let close = rest.starts_with('(').then(|| rest.find(')')).flatten();
    close.map_or(0, |close| end + close + 1)
}

/// A text as it is compared, with where each of its letters was.
fn compared(source: &str) -> Folded {
    let mut out = Folded::default();
    let mut skip = 0;
    let mut line_start = true;
    for (at, c) in source.char_indices() {
        // A link's destination is not words, nor are the marks that open a heading or a quote.
        if c == ']' {
            skip = past_destination(source, at + c.len_utf8());
        }
        let opening = line_start && matches!(c, '#' | '>');
        line_start = c == '\n' || (line_start && (c.is_whitespace() || opening));
        if at >= skip && !opening {
            add_spaced_once(&mut out, at, c);
        }
    }
    out
}

/// Adds a character as it compares. Spaces are told once, and never first.
fn add_spaced_once(out: &mut Folded, at: usize, c: char) {
    let told = |c: &char| *c != ' ' || !(out.text().is_empty() || out.text().ends_with(' '));
    let letter = fold(c).filter(told);
    out.add(at, c, letter);
}

fn folded(text: &str) -> String {
    compared(text).text().to_owned()
}

/// The stretches of a quote, which an ellipsis separates.
fn segments(quote: &str) -> Vec<String> {
    let gaps = quote
        .replace("[...]", "…")
        .replace("[…]", "…")
        .replace("(...)", "…")
        .replace("(…)", "…")
        .replace("...", "…");
    gaps.split('…')
        .map(|part| {
            folded(part)
                .trim_matches(|c: char| " .,;:-\"".contains(c))
                .to_owned()
        })
        .filter(|part| !part.is_empty())
        .collect()
}

/// Where `parts` are in `text`, in order and on whole words.
fn in_order(text: &str, parts: &[String]) -> Option<(usize, usize)> {
    let mut from = 0;
    let mut start = None;
    for part in parts {
        let at = whole(text, part, from)?;
        start.get_or_insert(at);
        from = at + part.len();
    }
    Some((start?, from))
}

fn whole(text: &str, part: &str, from: usize) -> Option<usize> {
    let word = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
    text[from..]
        .match_indices(part)
        .map(|(at, _)| from + at)
        .find(|at| {
            let cut_before = word(text[..*at].chars().next_back()) && word(part.chars().next());
            let after = text[at + part.len()..].chars().next();
            !cut_before && !(word(after) && word(part.chars().next_back()))
        })
}

/// One paragraph of a file of the work.
struct Paragraph {
    place: usize,
    source: String,
    folded: Folded,
}

/// The work's text, each file read once, in the order a quote is looked for.
#[derive(Default)]
struct Corpus {
    places: Vec<(ChatPlaceKind, String, String)>,
    paragraphs: Vec<Paragraph>,
    /// What a place is called and the rest its header says of it, which its text does not show.
    names: Vec<(usize, String)>,
}

impl Corpus {
    fn read(
        work: &Directory,
        nodes: &[tree::Node],
        turn: &ChatTurn,
        outline: Option<String>,
    ) -> Self {
        let mut corpus = Self::default();
        let label = |at: usize| tree::short_label(nodes, at);
        let open = nodes
            .iter()
            .position(|node| Some(node.id.as_str()) == turn.part());
        if let Some(at) = open {
            corpus.file(work, (ChatPlaceKind::Branch, &nodes[at].id, label(at)));
        }
        if let (Some(quoted), Some(branch)) = (&turn.quote, &turn.branch) {
            let name = open.map_or_else(|| branch.label.clone(), label);
            corpus.text((ChatPlaceKind::Branch, &branch.id, name), quoted);
        }
        for (at, node) in nodes.iter().enumerate() {
            if Some(at) != open {
                corpus.file(work, (ChatPlaceKind::Branch, &node.id, label(at)));
            }
            corpus.named((ChatPlaceKind::Branch, &node.id, label(at)), &node.label);
        }
        corpus.roots(work);
        // One that says it is something else keeps the name the app gives an outline.
        let outline = outline.unwrap_or_else(|| "Escaleta".to_owned());
        corpus.file(work, (ChatPlaceKind::Document, documents::OUTLINE, outline));
        for (file, name) in DOCUMENTS {
            corpus.file(work, (ChatPlaceKind::Document, file, name.to_owned()));
        }
        for document in canon::documents(work) {
            let Ok(path) = canon::path_of(&document.id) else {
                continue;
            };
            let id = path.to_string_lossy().into_owned();
            corpus.file(work, (ChatPlaceKind::Document, &id, document.title));
        }
        corpus
    }

    fn roots(&mut self, work: &Directory) {
        for root in roots::root_sources(work) {
            let parts = split(&root.source);
            let place = (ChatPlaceKind::Root, root.id.as_str(), root.name.clone());
            self.named(place.clone(), &root.name);
            self.text(place.clone(), parts.body);
            // A root's text fields are words the author reads too.
            for line in parts.front.lines() {
                self.text(place.clone(), line);
            }
        }
    }

    fn file(&mut self, work: &Directory, place: (ChatPlaceKind, &str, String)) {
        let source = work
            .read(Path::new(place.1))
            .ok()
            .and_then(|bytes| String::from_utf8(bytes).ok());
        if let Some(source) = source {
            let parts = split(&source);
            self.named(place.clone(), parts.front);
            self.named(place.clone(), &place.2);
            self.text(place, parts.body);
        }
    }

    /// Lines that name a place: words found in one open it, at no sentence.
    fn named(&mut self, (kind, id, label): (ChatPlaceKind, &str, String), lines: &str) {
        let place = self.places.len();
        self.places.push((kind, id.to_owned(), label));
        let lines = lines.lines().map(|line| (place, folded(line)));
        self.names.extend(lines);
    }

    fn text(&mut self, (kind, id, label): (ChatPlaceKind, &str, String), body: &str) {
        let place = self.places.len();
        self.places.push((kind, id.to_owned(), label));
        let mut paragraph = String::new();
        for line in body.split_inclusive('\n').chain(["\n"]) {
            if !line.trim().is_empty() {
                paragraph.push_str(line);
                continue;
            }
            if !paragraph.is_empty() {
                let source = std::mem::take(&mut paragraph);
                self.paragraphs.push(Paragraph {
                    place,
                    folded: compared(&source),
                    source,
                });
            }
        }
    }

    fn find(&self, parts: &[String]) -> Option<ChatPlace> {
        self.paragraphs
            .iter()
            .find_map(|paragraph| {
                let (start, end) = in_order(paragraph.folded.text(), parts)?;
                self.at(paragraph.place, Some(paragraph.words(start, end)?))
            })
            .or_else(|| self.across(parts))
            .or_else(|| {
                let (place, _) = self
                    .names
                    .iter()
                    .find(|(_, name)| in_order(name, parts).is_some())?;
                self.at(*place, None)
            })
    }

    fn at(&self, place: usize, quote: Option<String>) -> Option<ChatPlace> {
        let (kind, id, label) = self.places.get(place)?;
        Some(ChatPlace {
            kind: *kind,
            id: id.clone(),
            label: label.clone(),
            quote,
        })
    }

    /// A quote with nothing left out may run over paragraphs that follow each other, as a dialogue does.
    /// It opens at the longest of its pieces, the easiest to tell from the rest.
    fn across(&self, parts: &[String]) -> Option<ChatPlace> {
        let [quote] = parts else { return None };
        self.paragraphs
            .chunk_by(|one, next| one.place == next.place)
            .find_map(|text| {
                let (joined, starts) = in_a_row(text);
                let from = whole(&joined, quote, 0)?;
                let to = from + quote.len();
                let (paragraph, start, end) = text
                    .iter()
                    .zip(starts)
                    .map(|(paragraph, start)| {
                        let end = to.min(start + paragraph.folded.text().len());
                        (
                            paragraph,
                            from.max(start) - start,
                            end.saturating_sub(start),
                        )
                    })
                    .max_by_key(|(_, start, end)| end.saturating_sub(*start))?;
                self.at(paragraph.place, Some(paragraph.words(start, end)?))
            })
    }
}

/// The paragraphs of one text as a single line, with where each of them starts in it.
fn in_a_row(text: &[Paragraph]) -> (String, Vec<usize>) {
    let mut joined = String::new();
    let mut starts = Vec::new();
    for paragraph in text {
        if !joined.is_empty() && !joined.ends_with(' ') {
            joined.push(' ');
        }
        starts.push(joined.len());
        joined.push_str(paragraph.folded.text());
    }
    (joined, starts)
}

impl Paragraph {
    /// The words of the file that a range of the folded text stands for.
    fn words(&self, start: usize, end: usize) -> Option<String> {
        let found = self.folded.source(start..end);
        Some(self.source.get(found)?.trim().to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(body: &str, quote: &str) -> Option<String> {
        let mut corpus = Corpus::default();
        corpus.text((ChatPlaceKind::Branch, "part.md", "Parte".to_owned()), body);
        corpus.find(&segments(quote))?.quote
    }

    #[test]
    fn accents_case_marks_dashes_and_quotation_marks_do_not_matter() {
        let body = "—Sí —dijo **Nora**—, la “campana”\nsonó a las diez.\n";
        assert_eq!(
            found(body, "- si -DIJO nora-, la «campana» sono"),
            Some("Sí —dijo **Nora**—, la “campana”\nsonó".to_owned())
        );
    }

    #[test]
    fn a_quote_ends_after_the_accent_written_apart_of_its_last_letter() {
        assert_eq!(
            found(
                "Iris volvio\u{301} al cafe\u{301}.\n",
                "Iris volvió al café"
            ),
            Some("Iris volvio\u{301} al cafe\u{301}".to_owned())
        );
    }

    #[test]
    fn an_ellipsis_skips_words_within_one_paragraph_and_never_across_two() {
        let body = "Iris caminaba delante, con las manos hundidas.\n\nDespués no dijo nada.\n";
        assert_eq!(
            found(body, "Iris caminaba […] las manos hundidas"),
            Some("Iris caminaba delante, con las manos hundidas".to_owned())
        );
        assert_eq!(found(body, "las manos hundidas... no dijo nada"), None);
        assert_eq!(found(body, "ris caminaba delante con"), None);
    }

    #[test]
    fn a_quote_over_several_paragraphs_opens_at_its_longest_piece() {
        let body = "—¿Vienes?\n\n—No, me quedo aquí.\n\n***\n\nIris se fue sola.\n";
        assert_eq!(
            found(body, "—¿Vienes? —No, me quedo aquí."),
            Some("—No, me quedo aquí".to_owned())
        );
        assert_eq!(
            found(body, "me quedo aquí. Iris se fue"),
            Some("me quedo aquí.".to_owned())
        );
        assert_eq!(found(body, "—¿Vienes? Iris se fue sola"), None);
    }

    #[test]
    fn verse_quoted_in_one_line_is_found_across_its_lines_and_stanzas() {
        let body = "Sube la marea  \nsin preguntar\\\npor nadie\n\nni por el faro\n";
        assert_eq!(
            found(body, "Sube la marea / sin preguntar / por nadie"),
            Some("Sube la marea  \nsin preguntar\\\npor nadie".to_owned())
        );
        assert!(found(body, "por nadie // ni por el faro").is_some());
    }

    #[test]
    fn a_title_is_found_and_opens_its_place_at_no_sentence() {
        let mut corpus = Corpus::default();
        let place = (ChatPlaceKind::Branch, "part.md", "Parte".to_owned());
        corpus.named(place, "type: part\ntitle: \"Un largo invierno solo\"\n");
        let place = corpus.find(&segments("un largo invierno solo"));
        assert_eq!(
            place.map(|place| (place.id, place.quote)),
            Some(("part.md".to_owned(), None))
        );
        assert!(corpus.find(&segments("un largo verano solo")).is_none());
    }

    #[test]
    fn quotes_of_four_words_or_more_are_read_from_marks_and_blockquotes() {
        let answer = "Dice «la campana dio las diez» y “un dos tres”.\n\n> Iris se volvió\n> por fin.\n\n```\n\"esto es solo código aquí\"\n```\n";
        assert_eq!(
            quotes(answer),
            ["la campana dio las diez", "Iris se volvió por fin"]
        );
    }

    #[test]
    fn code_that_shows_a_shorter_fence_holds_no_quote() {
        let answer = "````\n```\n> una línea que solo está en el código de la respuesta\n````\n";
        assert_eq!(quotes(answer), Vec::<String>::new());
    }
}

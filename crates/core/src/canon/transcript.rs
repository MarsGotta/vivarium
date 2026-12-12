//! Transcripts as pieces: an HTML page or a plain text, read into headings, scene breaks and lines,
//! and the speaker a line marks for itself («NAME: …»).

/// One thing a transcript says, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Piece {
    Heading { level: u8, text: String },
    Break,
    Line(String),
}

/// What a line marks of who speaks, and the words that remain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Marked {
    pub(super) speaker: String,
    pub(super) addressee: Option<String>,
    pub(super) text: String,
}

const BLOCKS: [&str; 17] = [
    "p",
    "div",
    "br",
    "li",
    "tr",
    "blockquote",
    "section",
    "article",
    "table",
    "ul",
    "ol",
    "dt",
    "dd",
    "pre",
    "header",
    "footer",
    "body",
];
const LONGEST_LABEL: usize = 40;
const MOST_LABEL_WORDS: usize = 4;

/// The pieces of an HTML page and its title, when it has one.
pub(super) fn from_html(html: &str) -> (Option<String>, Vec<Piece>) {
    let mut reader = Reader::default();
    let mut rest = html;
    while let Some(open) = rest.find('<') {
        reader.text(&rest[..open]);
        rest = &rest[open..];
        rest = reader.markup(rest);
    }
    reader.text(rest);
    reader.flush();
    (reader.title, reader.pieces)
}

/// The pieces of a plain text or Markdown transcript.
pub(super) fn from_text(text: &str) -> Vec<Piece> {
    text.lines().filter_map(text_piece).collect()
}

fn text_piece(line: &str) -> Option<Piece> {
    let line = squeeze(line);
    if line.is_empty() {
        return None;
    }
    if is_break(&line) {
        return Some(Piece::Break);
    }
    let level = line.chars().take_while(|c| *c == '#').count();
    match line.get(level..).and_then(|rest| rest.strip_prefix(' ')) {
        Some(text) if (1..=6).contains(&level) && !text.trim().is_empty() => Some(Piece::Heading {
            level: u8::try_from(level).unwrap_or(6),
            text: text.trim().to_owned(),
        }),
        _ => Some(Piece::Line(line)),
    }
}

fn is_break(line: &str) -> bool {
    let marks: Vec<char> = line.chars().filter(|c| !c.is_whitespace()).collect();
    marks.len() >= 3
        && marks
            .iter()
            .all(|mark| matches!(mark, '*' | '-' | '_' | '=') && *mark == marks[0])
}

/// Every run of white space as one space, without the ends.
pub(super) fn squeeze(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[derive(Default)]
struct Reader {
    pieces: Vec<Piece>,
    buffer: String,
    heading: Option<u8>,
    title: Option<String>,
    in_title: bool,
    skipping: Option<String>,
}

impl Reader {
    /// Reads the tag or comment at the start of `rest` and returns what follows it.
    fn markup<'a>(&mut self, rest: &'a str) -> &'a str {
        if let Some(inside) = rest.strip_prefix("<!--") {
            return inside.find("-->").map_or("", |end| &inside[end + 3..]);
        }
        match rest.find('>') {
            Some(close) => {
                self.tag(&rest[1..close]);
                &rest[close + 1..]
            }
            None => {
                self.text(rest);
                ""
            }
        }
    }

    fn tag(&mut self, inner: &str) {
        let closing = inner.starts_with('/');
        let name = inner
            .trim_start_matches('/')
            .split(|c: char| c.is_whitespace() || c == '/')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        if self.skipping.is_some() {
            if closing && self.skipping.as_deref() == Some(name.as_str()) {
                self.skipping = None;
            }
            return;
        }
        self.known_tag(&name, closing);
    }

    fn known_tag(&mut self, name: &str, closing: bool) {
        match name {
            "script" | "style" if !closing => self.skipping = Some(name.to_owned()),
            "title" => self.title_tag(closing),
            "hr" => {
                self.flush();
                self.pieces.push(Piece::Break);
            }
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                self.flush();
                self.heading = if closing {
                    None
                } else {
                    name[1..].parse().ok()
                };
            }
            _ if BLOCKS.contains(&name) => self.flush(),
            _ => {}
        }
    }

    fn title_tag(&mut self, closing: bool) {
        if closing {
            let title = squeeze(&self.buffer);
            self.buffer.clear();
            self.title = (!title.is_empty()).then_some(title);
            self.in_title = false;
        } else {
            self.flush();
            self.in_title = true;
        }
    }

    fn text(&mut self, raw: &str) {
        if self.skipping.is_none() {
            self.buffer.push_str(&decode(raw));
        }
    }

    fn flush(&mut self) {
        if self.in_title {
            return;
        }
        let text = squeeze(&std::mem::take(&mut self.buffer));
        if text.is_empty() {
            return;
        }
        self.pieces.push(match self.heading {
            Some(level) => Piece::Heading { level, text },
            None => Piece::Line(text),
        });
    }
}

/// The text with its HTML entities read.
fn decode(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        match entity(rest) {
            Some((text, used)) => {
                out.push_str(&text);
                rest = &rest[used..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// The entity at the start of `text` (which starts with `&`) and how many bytes it takes.
fn entity(text: &str) -> Option<(String, usize)> {
    let end = text.find(';').filter(|end| *end <= 10)?;
    let name = &text[1..end];
    let value = match name.strip_prefix('#') {
        Some(number) => numeric(number)?,
        None => named(name)?.to_owned(),
    };
    Some((value, end + 1))
}

fn numeric(number: &str) -> Option<String> {
    let code = match number.strip_prefix(['x', 'X']) {
        Some(hex) => u32::from_str_radix(hex, 16).ok()?,
        None => number.parse().ok()?,
    };
    char::from_u32(code).map(String::from)
}

fn named(name: &str) -> Option<&'static str> {
    const NAMES: [(&str, &str); 40] = [
        ("amp", "&"),
        ("lt", "<"),
        ("gt", ">"),
        ("quot", "\""),
        ("apos", "'"),
        ("nbsp", " "),
        ("aacute", "á"),
        ("eacute", "é"),
        ("iacute", "í"),
        ("oacute", "ó"),
        ("uacute", "ú"),
        ("Aacute", "Á"),
        ("Eacute", "É"),
        ("Iacute", "Í"),
        ("Oacute", "Ó"),
        ("Uacute", "Ú"),
        ("ntilde", "ñ"),
        ("Ntilde", "Ñ"),
        ("uuml", "ü"),
        ("Uuml", "Ü"),
        ("iexcl", "¡"),
        ("iquest", "¿"),
        ("laquo", "«"),
        ("raquo", "»"),
        ("mdash", "—"),
        ("ndash", "–"),
        ("hellip", "…"),
        ("lsquo", "‘"),
        ("rsquo", "’"),
        ("ldquo", "“"),
        ("rdquo", "”"),
        ("agrave", "à"),
        ("egrave", "è"),
        ("ccedil", "ç"),
        ("ocirc", "ô"),
        ("ecirc", "ê"),
        ("acirc", "â"),
        ("middot", "·"),
        ("rarr", "→"),
        ("rsaquo", "›"),
    ];
    NAMES
        .iter()
        .find(|(key, _)| *key == name)
        .map(|(_, value)| *value)
}

/// Who a line says speaks, when it marks them: `NAME: …` or `NAME → OTHER: …`, a label of at most
/// four words written in capitals. Anything else is not a mark.
pub(super) fn mark(line: &str) -> Option<Marked> {
    let (head, rest) = line.split_once(':')?;
    let text = rest.trim();
    if text.is_empty() {
        return None;
    }
    let (speaker, addressee) = match head.split_once('→').or_else(|| head.split_once("->")) {
        Some((speaker, addressee)) => (speaker, Some(addressee)),
        None => (head, None),
    };
    let speaker = label(speaker)?;
    let addressee = match addressee {
        Some(word) => Some(label(word)?),
        None => None,
    };
    Some(Marked {
        speaker,
        addressee,
        text: text.to_owned(),
    })
}

/// A name written in capitals, tidied.
fn label(text: &str) -> Option<String> {
    let text = text.trim();
    let letters = text.chars().filter(|c| c.is_alphabetic());
    let valid = !text.is_empty()
        && text.chars().count() <= LONGEST_LABEL
        && text.split_whitespace().count() <= MOST_LABEL_WORDS
        && text
            .chars()
            .all(|c| c.is_alphabetic() || " .'’-".contains(c))
        && letters.clone().next().is_some()
        && letters.into_iter().all(char::is_uppercase);
    valid.then(|| squeeze(text))
}

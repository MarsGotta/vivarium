//! A conversation kept as a note, in Markdown: who speaks in bold, alone on its line, above each message.
//!
//! A conversation saved by an earlier version wrote the author's words as quotes and the answer as it was. Both forms are
//! read; each is written back the way the file has it, and a message changed alone changes only its own bytes.

use std::ops::Range;

use crate::blocks::{fence_closes, fence_open, indent, is_bullet, is_ordered};

/// The author, as a saved conversation names her.
pub const YOU: &str = "Tú";
/// The names of the AI of a turn.
pub const CLAUDE: &str = "Claude";
pub const CODEX: &str = "Codex";
/// The word for an AI whose name is not known, the one the chat uses.
pub const UNNAMED: &str = "La IA";
const PROPOSAL: &str = "Propuesta para ";

/// What the author did with a proposal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Accepted,
    Rejected,
    Pending,
}

impl Outcome {
    const ALL: [Outcome; 3] = [Outcome::Accepted, Outcome::Rejected, Outcome::Pending];

    fn words(self) -> &'static str {
        match self {
            Outcome::Accepted => "la aceptaste",
            Outcome::Rejected => "la rechazaste",
            Outcome::Pending => "quedó pendiente",
        }
    }
}

/// The words that open a proposal: what it was for and what the author did with it.
#[must_use]
pub fn proposal_line(label: &str, outcome: Outcome) -> String {
    let label = label
        .replace('*', " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    format!("{PROPOSAL}{label} · {}", outcome.words())
}

/// Whether these words, with no Markdown signs, are the ones Vivarium writes over a message or a proposal: nobody said them.
#[must_use]
pub fn opens_message(words: &str) -> bool {
    let proposal = words.starts_with(PROPOSAL)
        && !words.contains('*')
        && Outcome::ALL.iter().any(|outcome| {
            words
                .strip_suffix(outcome.words())
                .is_some_and(|head| head.ends_with(" · "))
        });
    [YOU, CLAUDE, CODEX, UNNAMED].contains(&words) || proposal
}

/// The words of a line that opens a message or a proposal, without their bold.
fn opening(line: &str) -> Option<&str> {
    let words = line.trim_end().strip_prefix("**")?.strip_suffix("**")?;
    opens_message(words).then_some(words)
}

/// One message to be written: the words that open it and what it says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spoken {
    pub speaker: String,
    pub text: String,
}

/// A message as a note holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TalkPart {
    /// The words that open it, such as «Tú».
    pub speaker: String,
    /// Where its text is in the body; empty when it says nothing.
    pub range: Range<usize>,
    /// Whether the file writes it as a quote, the older form.
    pub quoted: bool,
}

impl TalkPart {
    #[must_use]
    pub fn is_mine(&self) -> bool {
        self.speaker == YOU
    }

    #[must_use]
    pub fn is_proposal(&self) -> bool {
        self.speaker.starts_with(PROPOSAL)
    }

    /// What it says, as Markdown of its own.
    #[must_use]
    pub fn text(&self, body: &str) -> String {
        let text = &body[self.range.clone()];
        if !self.quoted {
            return text.to_owned();
        }
        text.split('\n')
            .map(|line| {
                let line = line.strip_prefix('>').unwrap_or(line);
                line.strip_prefix(' ').unwrap_or(line)
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// Code being read: its fence, and how far in the text of the list's item that holds it stands.
struct Fence {
    mark: (char, usize),
    inside: usize,
}

impl Fence {
    /// The fence a line opens, on its own or right after the mark of a list's item.
    fn opened_by(row: &str) -> Option<Fence> {
        let rest = row.trim_start();
        let item = (is_bullet(rest) || is_ordered(rest))
            .then(|| rest.split_once([' ', '\t']))
            .flatten();
        let Some((mark, words)) = item else {
            return fence_open(row).map(|mark| Fence { mark, inside: 0 });
        };
        let inside = indent(row) + mark.len() + 1 + indent(words);
        fence_open(words).map(|mark| Fence { mark, inside })
    }

    /// Whether a line is still in the list's item: with less indentation it is after it, and the code ended there.
    fn holds(&self, row: &str) -> bool {
        row.trim().is_empty() || indent(row) >= self.inside
    }

    fn closed_by(&self, row: &str) -> bool {
        indent(row) < self.inside + 4 && fence_closes(row.trim_start(), self.mark)
    }

    fn closing(&self) -> String {
        let (sign, count) = self.mark;
        format!(
            "{}{}",
            " ".repeat(self.inside),
            sign.to_string().repeat(count)
        )
    }
}

/// Which lines are fenced code, fences included, and the code left open at the end, when there is some.
fn fenced(rows: &[&str]) -> (Vec<bool>, Option<Fence>) {
    let mut open: Option<Fence> = None;
    let code = rows
        .iter()
        .map(|row| match open.take() {
            Some(fence) if fence.holds(row) => {
                if !fence.closed_by(row) {
                    open = Some(fence);
                }
                true
            }
            _ => {
                open = Fence::opened_by(row);
                open.is_some()
            }
        })
        .collect();
    (code, open)
}

/// A message's text as it is kept: no blank lines before it or after it, no line in it that would open another, and no code
/// left open, which would take in the messages after it. What is written as code stays as it is.
#[must_use]
pub fn shielded(text: &str) -> String {
    let rows: Vec<&str> = text.split('\n').collect();
    let (code, open) = fenced(&rows);
    let mut lines: Vec<String> = rows
        .iter()
        .zip(code)
        .map(|(line, code)| match opening(line) {
            Some(words) if !code => format!("__{words}__{}", &line[line.trim_end().len()..]),
            _ => (*line).to_owned(),
        })
        .skip_while(|line| line.trim().is_empty())
        .collect();
    while lines.last().is_some_and(|line| line.trim().is_empty()) {
        lines.pop();
    }
    let kept = lines.join("\n").trim_end().to_owned();
    match open {
        Some(fence) => format!("{kept}\n{}", fence.closing()),
        None => kept,
    }
}

/// The body of a new note that holds these messages.
#[must_use]
pub fn write_talk(messages: &[Spoken]) -> String {
    let parts: Vec<String> = messages
        .iter()
        .map(|message| {
            let head = format!("**{}**", message.speaker);
            let text = shielded(&message.text);
            if text.is_empty() {
                head
            } else {
                format!("{head}\n\n{text}")
            }
        })
        .collect();
    parts.join("\n\n")
}

/// A line of the body: where it starts, and its text without the line break.
struct Line<'a> {
    start: usize,
    text: &'a str,
}

impl Line<'_> {
    fn end(&self) -> usize {
        self.start + self.text.len()
    }

    fn blank(&self) -> bool {
        self.text.trim().is_empty()
    }
}

fn lines(body: &str) -> Vec<Line<'_>> {
    let mut start = 0;
    body.split_inclusive('\n')
        .map(|raw| {
            let line = Line {
                start,
                text: raw.trim_end_matches(['\n', '\r']),
            };
            start += raw.len();
            line
        })
        .collect()
}

/// The words that line `at` opens a message with, when it stands alone as a paragraph.
fn opens<'a>(all: &[Line<'a>], at: usize) -> Option<&'a str> {
    let alone = |other: Option<usize>| other.and_then(|i| all.get(i)).is_none_or(Line::blank);
    opening(all[at].text).filter(|_| alone(at.checked_sub(1)) && alone(Some(at + 1)))
}

/// The lines that open a message, with their words. A name written inside code opens nothing. Vivarium leaves no code open: in a
/// note that has some, a fence may pair with one of another message, so there every name counts.
fn heads<'a>(all: &[Line<'a>]) -> Vec<(usize, &'a str)> {
    let rows: Vec<&str> = all.iter().map(|line| line.text).collect();
    let (code, open) = fenced(&rows);
    (0..all.len())
        .filter(|&at| open.is_some() || !code[at])
        .filter_map(|at| opens(all, at).map(|words| (at, words)))
        .collect()
}

/// The messages of the body of a saved conversation, in order.
#[must_use]
pub fn read_talk(body: &str) -> Vec<TalkPart> {
    let all = lines(body);
    let first = all.iter().position(|line| !line.blank());
    match first {
        Some(first) if opens(&all, first).is_some() => named(&all),
        _ => quoted(&all),
    }
}

/// The form that names who speaks.
fn named(all: &[Line<'_>]) -> Vec<TalkPart> {
    let heads = heads(all);
    heads
        .iter()
        .enumerate()
        .map(|(n, &(at, words))| {
            let next = heads.get(n + 1).map_or(all.len(), |head| head.0);
            let inside = &all[at + 1..next];
            let from = inside.iter().find(|line| !line.blank());
            let to = inside.iter().rfind(|line| !line.blank());
            let range = match (from, to) {
                (Some(from), Some(to)) => from.start..to.end(),
                _ => all[at].end()..all[at].end(),
            };
            TalkPart {
                speaker: words.to_owned(),
                range,
                quoted: false,
            }
        })
        .collect()
}

/// The older form: a quote is what the author asked, anything else is the answer.
fn quoted(all: &[Line<'_>]) -> Vec<TalkPart> {
    let mut found = Vec::new();
    for run in all.chunk_by(|left, right| left.text.starts_with('>') == right.text.starts_with('>'))
    {
        let asked = run.first().is_some_and(|line| line.text.starts_with('>'));
        let from = run.iter().find(|line| !line.blank());
        let to = run.iter().rfind(|line| !line.blank());
        if let (Some(from), Some(to)) = (from, to) {
            found.push(TalkPart {
                speaker: if asked { YOU } else { UNNAMED }.to_owned(),
                range: from.start..to.end(),
                quoted: asked,
            });
        }
    }
    found
}

/// The body with what one message says replaced, in the form the file has; every other byte stays.
#[must_use]
pub fn with_message(body: &str, part: &TalkPart, text: &str) -> String {
    let eol = if body.contains("\r\n") { "\r\n" } else { "\n" };
    let text = shielded(&text.replace("\r\n", "\n"));
    let written = if part.quoted {
        let lines = text.split('\n').map(|line| {
            if line.is_empty() {
                ">".to_owned()
            } else {
                format!("> {line}")
            }
        });
        lines.collect::<Vec<_>>().join(eol)
    } else {
        text.replace('\n', eol)
    };
    let gap = if part.range.is_empty() && !written.is_empty() {
        format!("{eol}{eol}")
    } else {
        String::new()
    };
    format!(
        "{}{gap}{written}{}",
        &body[..part.range.start],
        &body[part.range.end..]
    )
}

#[cfg(test)]
#[path = "saved_talk_tests.rs"]
mod tests;

//! What a text, a web page or a list of paragraphs says, as blocks of material.

use super::{Block, Kind, is_time};
use crate::canon::squeeze;
use crate::canon::transcript::{self, Piece};

const LONGEST_NAME: usize = 40;
const MOST_NAME_WORDS: usize = 4;

/// The paragraphs of a web page or of a page of a PDF, one block each.
#[must_use]
pub fn from_paragraphs(paragraphs: &[String]) -> Vec<Block> {
    paragraphs
        .iter()
        .map(|text| squeeze(text))
        .filter(|text| !text.is_empty())
        .map(|text| Block::Line {
            time: None,
            speaker: None,
            addressee: None,
            text,
        })
        .collect()
}

/// A plain text or Markdown file: an interview when its lines say who speaks, a transcript when they say
/// when, else a document.
#[must_use]
pub fn from_text(text: &str) -> (Kind, Vec<Block>) {
    spoken(transcript::from_text(text))
}

/// An HTML transcript the author chose.
#[must_use]
pub fn from_html(html: &str) -> (Option<String>, Kind, Vec<Block>) {
    let (title, pieces) = transcript::from_html(html);
    let (kind, blocks) = spoken(pieces);
    (title, kind, blocks)
}

fn spoken(pieces: Vec<Piece>) -> (Kind, Vec<Block>) {
    let lines: Vec<&str> = pieces
        .iter()
        .filter_map(|piece| match piece {
            Piece::Line(text) => Some(text.as_str()),
            _ => None,
        })
        .collect();
    let named = lines
        .iter()
        .filter(|line| speaker(cue(line).1).is_some())
        .count();
    let timed = lines.iter().filter(|line| cue(line).0.is_some()).count();
    let kind = if named >= 2 && named * 2 >= lines.len() {
        Kind::Interview
    } else if timed >= 2 && timed * 2 >= lines.len() {
        Kind::Transcript
    } else {
        Kind::Document
    };
    let blocks = pieces.into_iter().map(|piece| block(piece, kind)).collect();
    (kind, blocks)
}

fn block(piece: Piece, kind: Kind) -> Block {
    match piece {
        Piece::Heading { text, .. } => Block::Heading(text),
        Piece::Break => Block::Heading("* * *".to_owned()),
        Piece::Line(line) if kind == Kind::Document => Block::Line {
            time: None,
            speaker: None,
            addressee: None,
            text: line,
        },
        Piece::Line(line) => line_of(&line),
    }
}

/// A line of speech: its time and its speaker apart when it marks them.
pub(super) fn line_of(line: &str) -> Block {
    let (time, rest) = cue(line);
    let (speaker, addressee, text) = match speaker(rest) {
        Some((name, to, said)) => (Some(name), to, said),
        None => (None, None, rest),
    };
    Block::Line {
        time: time.map(str::to_owned),
        speaker,
        addressee,
        text: text.to_owned(),
    }
}

/// The time a line opens with, in brackets or bare.
fn cue(line: &str) -> (Option<&str>, &str) {
    let Some((first, rest)) = line.split_once(' ') else {
        return (None, line);
    };
    let bare = first.trim_start_matches('[').trim_end_matches(']');
    if is_time(bare) {
        (Some(bare), rest.trim())
    } else {
        (None, line)
    }
}

/// A short name that starts with a capital, made of letters.
pub(super) fn is_name(name: &str) -> bool {
    name.chars().next().is_some_and(char::is_uppercase)
        && name.chars().count() <= LONGEST_NAME
        && name.split_whitespace().count() <= MOST_NAME_WORDS
        && name
            .chars()
            .all(|c| c.is_alphabetic() || " .'’-".contains(c))
}

/// «Name: words», or «Name → Other: words»: who speaks, to whom and what is said.
fn speaker(line: &str) -> Option<(String, Option<String>, &str)> {
    let (head, said) = line.split_once(": ")?;
    let (name, other) = match head.split_once('→').or_else(|| head.split_once("->")) {
        Some((name, other)) => (name.trim(), Some(other.trim())),
        None => (head.trim(), None),
    };
    let valid = is_name(name) && other.is_none_or(is_name) && !said.trim().is_empty();
    valid.then(|| (name.to_owned(), other.map(str::to_owned), said.trim()))
}

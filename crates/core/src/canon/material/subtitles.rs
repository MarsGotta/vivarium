//! Subtitles (SRT and WebVTT): each cue a line with the time it starts, and who says it when it is marked.

use super::Block;
use super::read::{is_name, line_of};
use crate::canon::squeeze;

/// The lines of a subtitle file; empty when it holds no cue.
#[must_use]
pub fn from_subtitles(text: &str) -> Vec<Block> {
    let text = text.replace("\r\n", "\n");
    text.split("\n\n").filter_map(cue).collect()
}

fn cue(chunk: &str) -> Option<Block> {
    let mut lines = chunk.lines().skip_while(|line| !line.contains("-->"));
    let start = lines.next()?.split("-->").next()?.trim();
    let words = squeeze(&lines.collect::<Vec<_>>().join(" "));
    let (voice, words) = voice(&words);
    let words = untagged(words);
    if words.is_empty() {
        return None;
    }
    let Block::Line {
        speaker,
        addressee,
        text,
        ..
    } = line_of(&words)
    else {
        return None;
    };
    Some(Block::Line {
        time: time(start),
        speaker: voice.or(speaker),
        addressee,
        text,
    })
}

/// `<v Name>words`, WebVTT's way of naming who speaks.
fn voice(words: &str) -> (Option<String>, &str) {
    let named = words
        .strip_prefix("<v ")
        .and_then(|rest| rest.split_once('>'));
    match named {
        Some((name, rest)) => (
            Some(name.trim().to_owned()).filter(|name| is_name(name)),
            rest,
        ),
        None => (None, words),
    }
}

fn untagged(words: &str) -> String {
    let mut out = String::with_capacity(words.len());
    let mut inside = false;
    for character in words.chars() {
        match character {
            '<' => inside = true,
            '>' if inside => inside = false,
            _ if !inside => out.push(character),
            _ => {}
        }
    }
    squeeze(&out)
}

/// `00:03:21,400` as `03:21`, keeping the hours when there are some.
fn time(start: &str) -> Option<String> {
    let whole = start.split([',', '.']).next()?;
    let parts: Vec<u32> = whole
        .split(':')
        .map(str::parse)
        .collect::<Result<_, _>>()
        .ok()?;
    match parts[..] {
        [0, minutes, seconds] | [minutes, seconds] => Some(format!("{minutes:02}:{seconds:02}")),
        [hours, minutes, seconds] => Some(format!("{hours}:{minutes:02}:{seconds:02}")),
        _ => None,
    }
}

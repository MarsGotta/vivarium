//! The sentences of a part, as a check reads them, counts in them and quotes them.

use unicode_segmentation::UnicodeSegmentation;

use crate::language::craft::phrase_words;
use crate::text::document::Document;

/// How much of a sentence a finding quotes, in characters.
const QUOTE_CHARS: usize = 200;

pub(super) struct Sentence {
    pub(super) block: usize,
    pub(super) paragraph: usize,
    pub(super) text: String,
    pub(super) words: Vec<String>,
    pub(super) count: usize,
}

pub(super) fn sentences(document: &Document) -> Vec<Sentence> {
    let mut out = Vec::new();
    let mut paragraph = 0;
    for (block, prose) in document.prose() {
        let flat = prose.replace(['\n', '\r'], " ");
        let mut any = false;
        for sentence in flat.unicode_sentences() {
            let count = sentence.unicode_words().count();
            if count == 0 {
                continue;
            }
            if !any {
                any = true;
                paragraph += 1;
            }
            out.push(Sentence {
                block,
                paragraph,
                text: clip(sentence.trim()),
                words: phrase_words(sentence),
                count,
            });
        }
    }
    out
}

pub(super) fn clip(text: &str) -> String {
    if text.chars().count() <= QUOTE_CHARS {
        return text.to_owned();
    }
    let cut: String = text.chars().take(QUOTE_CHARS).collect();
    format!("{}…", cut.trim_end())
}

pub(super) fn find_in(words: &[String], wanted: &[String]) -> usize {
    if wanted.is_empty() {
        return 0;
    }
    words
        .windows(wanted.len())
        .filter(|window| *window == wanted)
        .count()
}

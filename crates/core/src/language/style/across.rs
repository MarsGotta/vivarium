//! What is followed across many parts: the phrases told again and again, and the traits the author watches.

use std::collections::{BTreeMap, BTreeSet};

use unicode_segmentation::UnicodeSegmentation;

use crate::base::letters::bare;
use crate::language::craft::phrase_words;
use crate::language::mentions::MentionNames;
use crate::language::style::TraitSpec;
use crate::language::style::sentences::{find_in, sentences};
use crate::text::document::Document;

/// The prose of one part, for the tracking that compares parts.
#[derive(Debug, Clone)]
pub struct PartText {
    /// How the part is named.
    pub id: String,
    /// What it says, one entry per paragraph.
    pub paragraphs: Vec<String>,
}

impl PartText {
    /// The prose paragraphs of a part.
    #[must_use]
    pub fn of(id: &str, document: &Document) -> Self {
        Self {
            id: id.to_owned(),
            paragraphs: document.prose().map(|(_, text)| text).collect(),
        }
    }
}

/// A phrase told again and again across the parts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Motif {
    /// The phrase as the first part writes it, lowercase.
    pub phrase: String,
    /// The parts that tell it and how often each does, in the order given.
    pub parts: Vec<(String, usize)>,
}

const MOTIF_WORDS: usize = 3;

fn weak(word: &str) -> bool {
    word.chars().count() < 4
        || matches!(
            word,
            "para"
                | "pero"
                | "como"
                | "esto"
                | "esta"
                | "este"
                | "esos"
                | "esas"
                | "estaba"
                | "estaban"
                | "habia"
                | "hacia"
                | "desde"
                | "entre"
                | "sobre"
                | "cuando"
                | "donde"
                | "porque"
                | "aunque"
                | "tenia"
                | "cada"
                | "solo"
                | "sino"
                | "todo"
                | "toda"
                | "todos"
                | "todas"
                | "bien"
                | "algo"
                | "nada"
                | "ella"
                | "ellos"
                | "ellas"
                | "luego"
                | "ahora"
                | "puedo"
                | "quiero"
                | "vamos"
                | "dijo"
                | "tiene"
                | "muy"
                | "mas"
        )
}

/// The phrases of three words (two of them with weight) that at least `min_parts` parts tell,
/// the most told first, without two phrases that share a pair of words.
#[must_use]
pub fn repeated_motifs(parts: &[PartText], min_parts: usize, limit: usize) -> Vec<Motif> {
    let mut ranked: Vec<_> = count_phrases(parts)
        .into_iter()
        .filter(|(_, (_, counts))| counts.len() >= min_parts)
        .collect();
    ranked.sort_by(|(ak, (_, a)), (bk, (_, b))| {
        b.len()
            .cmp(&a.len())
            .then_with(|| b.values().sum::<usize>().cmp(&a.values().sum::<usize>()))
            .then_with(|| ak.cmp(bk))
    });
    let mut pairs: BTreeSet<(String, String)> = BTreeSet::new();
    let mut out = Vec::new();
    for (key, (phrase, counts)) in ranked {
        let mine: Vec<(String, String)> = key
            .windows(2)
            .map(|pair| (pair[0].clone(), pair[1].clone()))
            .collect();
        if mine.iter().any(|pair| pairs.contains(pair)) {
            continue;
        }
        pairs.extend(mine);
        let parts = counts
            .into_iter()
            .map(|(index, count)| (parts[index].id.clone(), count))
            .collect();
        out.push(Motif { phrase, parts });
        if out.len() == limit {
            break;
        }
    }
    out
}

type Phrases = BTreeMap<Vec<String>, (String, BTreeMap<usize, usize>)>;

/// Every phrase of three words with weight, how it is written first and how often each part tells it.
fn count_phrases(parts: &[PartText]) -> Phrases {
    let mut found = Phrases::new();
    for (index, part) in parts.iter().enumerate() {
        for paragraph in &part.paragraphs {
            let flat = paragraph.replace(['\n', '\r'], " ");
            for sentence in flat.unicode_sentences() {
                let shown: Vec<String> = sentence
                    .unicode_words()
                    .filter(|word| word.chars().any(char::is_alphabetic))
                    .map(str::to_lowercase)
                    .collect();
                let folded: Vec<String> = shown.iter().map(|word| bare(word)).collect();
                for (at, window) in folded.windows(MOTIF_WORDS).enumerate() {
                    if window.iter().filter(|word| !weak(word)).count() < 2 {
                        continue;
                    }
                    let entry = found.entry(window.to_vec()).or_insert_with(|| {
                        (shown[at..at + MOTIF_WORDS].join(" "), BTreeMap::new())
                    });
                    *entry.1.entry(index).or_insert(0) += 1;
                }
            }
        }
    }
    found
}

/// A character a trait is given to, with the sentence that gives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraitHit {
    /// The trait the author follows.
    pub name: String,
    /// The root the sentence names.
    pub root: String,
    /// The sentence.
    pub quote: String,
    /// The block it is in.
    pub block: usize,
    /// The paragraph, counting those that hold sentences, from 1.
    pub paragraph: usize,
}

/// Every sentence that carries one of the traits and the roots it names.
#[must_use]
pub fn trait_hits(document: &Document, specs: &[TraitSpec], names: &MentionNames) -> Vec<TraitHit> {
    let mut out = Vec::new();
    if specs.is_empty() {
        return out;
    }
    let wanted: Vec<(&TraitSpec, Vec<Vec<String>>)> = specs
        .iter()
        .map(|spec| {
            (
                spec,
                spec.terms.iter().map(|term| phrase_words(term)).collect(),
            )
        })
        .collect();
    for sentence in sentences(document) {
        for (spec, terms) in &wanted {
            if !terms.iter().any(|term| find_in(&sentence.words, term) > 0) {
                continue;
            }
            let roots: BTreeSet<&str> = names
                .appearances(&sentence.text)
                .into_iter()
                .map(|appearance| appearance.root)
                .collect();
            for root in roots {
                out.push(TraitHit {
                    name: spec.name.clone(),
                    root: root.to_owned(),
                    quote: sentence.text.clone(),
                    block: sentence.block,
                    paragraph: sentence.paragraph,
                });
            }
        }
    }
    out
}

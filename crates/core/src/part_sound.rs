//! How one part sounds, paragraph by paragraph: the pace of each, whether someone speaks in it, and what repeats. The names
//! of the roots are never counted as repetitions.

use std::collections::{BTreeMap, BTreeSet};

use unicode_segmentation::UnicodeSegmentation;

use crate::{
    BlockKind, Document,
    blocks::fixed_is_prose,
    craft::{content_word, dialogue_words, fold_plain, phrase_words},
    inline::publishing_runs,
    mentions::{fold, starts_sentence},
};

/// The fewest consecutive paragraphs of nearly the same pace that are marked.
pub const LEVEL_MIN_PARAGRAPHS: usize = 6;
/// How many words a sentence, on average, may differ by inside such a stretch.
pub const LEVEL_BAND: usize = 3;
/// How many words a sentence has at most before it is hard to follow.
const LONG_SENTENCE: usize = 40;
/// How many repeated words are kept for one part, the most repeated first.
const KEPT_WORDS: usize = 60;
/// How many characters of a paragraph say which one it is.
const OPENING: usize = 90;

/// One paragraph that holds sentences.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParagraphSound {
    /// Its block, counting every block of the branch from 0.
    pub block: usize,
    /// The words of its sentences, on average, to the nearest whole one.
    pub words: usize,
    /// How many of its sentences are longer than forty words.
    pub long: usize,
    /// Whether someone speaks in it.
    pub spoken: bool,
    /// How it starts.
    pub opening: String,
}

/// A word, or one of the phrases the author tracks, and where it falls.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WordUse {
    /// The word as it is compared, or the phrase as the author wrote it.
    pub word: String,
    /// How many times it appears.
    pub count: usize,
    /// The paragraphs it appears in, by position in [`PartSound::paragraphs`].
    pub paragraphs: Vec<usize>,
    /// Whether the author chose to watch it.
    pub tracked: bool,
}

/// The measurements of one part.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PartSound {
    /// The paragraphs that hold sentences, in order.
    pub paragraphs: Vec<ParagraphSound>,
    /// The tracked phrases that appear, then the other words that appear more than once.
    pub words: Vec<WordUse>,
    /// The blocks that are scene breaks.
    pub breaks: Vec<usize>,
}

impl Document {
    /// Measures a part paragraph by paragraph. `names` are the names and aliases of the roots, which are never counted
    /// as repeated; `tracked` are the words and phrases the author watches.
    #[must_use]
    pub fn part_sound(&self, names: &[String], tracked: &[String]) -> PartSound {
        let mut reader = Reader::new(names, tracked);
        for (block_index, block) in self.blocks().iter().enumerate() {
            if block.kind == (BlockKind::Fixed { rule: true }) {
                reader.sound.breaks.push(block_index);
            }
            if block.kind != BlockKind::Paragraph && !fixed_is_prose(self.text_of(block)) {
                continue;
            }
            let prose: String = publishing_runs(self.text_of(block))
                .into_iter()
                .map(|run| run.text)
                .collect();
            reader.read(block_index, &prose);
        }
        reader.finish()
    }
}

/// The stretches of at least [`LEVEL_MIN_PARAGRAPHS`] paragraphs whose pace differs by [`LEVEL_BAND`] words at most, as
/// (first, last) positions from 0, from the earliest start and without overlap.
#[must_use]
pub fn level_stretches(paces: &[usize]) -> Vec<(usize, usize)> {
    let level = |run: &[usize]| {
        let low = run.iter().min().copied().unwrap_or(0);
        let high = run.iter().max().copied().unwrap_or(0);
        high - low <= LEVEL_BAND
    };
    let mut found = Vec::new();
    let mut start = 0;
    while start < paces.len() {
        let mut end = start + 1;
        while end < paces.len() && level(&paces[start..=end]) {
            end += 1;
        }
        if end - start >= LEVEL_MIN_PARAGRAPHS {
            found.push((start, end - 1));
            start = end;
        } else {
            start += 1;
        }
    }
    found
}

/// The most paragraphs in a row in which nobody speaks.
#[must_use]
pub fn longest_silence(spoken: &[bool]) -> usize {
    spoken
        .split(|&speaks| speaks)
        .map(<[bool]>::len)
        .max()
        .unwrap_or(0)
}

struct Reader {
    names: Vec<Vec<String>>,
    tracked: Vec<(String, Vec<String>)>,
    watched: Vec<WordUse>,
    repeated: BTreeMap<String, WordUse>,
    lower: BTreeSet<String>,
    capitalised: BTreeSet<String>,
    sound: PartSound,
}

impl Reader {
    fn new(names: &[String], tracked: &[String]) -> Self {
        let names: Vec<_> = names
            .iter()
            .map(|name| phrase_words(name))
            .filter(|words| !words.is_empty())
            .collect();
        let tracked: Vec<_> = tracked
            .iter()
            .map(|entry| (entry.clone(), phrase_words(entry)))
            .filter(|(_, words)| !words.is_empty() && !names.contains(words))
            .collect();
        let watched = tracked
            .iter()
            .map(|(entry, _)| WordUse {
                word: entry.clone(),
                count: 0,
                paragraphs: Vec::new(),
                tracked: true,
            })
            .collect();
        Self {
            names,
            tracked,
            watched,
            repeated: BTreeMap::new(),
            lower: BTreeSet::new(),
            capitalised: BTreeSet::new(),
            sound: PartSound::default(),
        }
    }

    fn read(&mut self, block: usize, prose: &str) {
        let flat = prose.replace(['\n', '\r'], " ");
        let lengths: Vec<_> = flat
            .unicode_sentences()
            .map(|sentence| sentence.unicode_words().count())
            .filter(|&length| length != 0)
            .collect();
        if lengths.is_empty() {
            return;
        }
        let at = self.sound.paragraphs.len();
        let total: usize = lengths.iter().sum();
        self.sound.paragraphs.push(ParagraphSound {
            long: lengths
                .iter()
                .filter(|&&length| length > LONG_SENTENCE)
                .count(),
            block,
            words: (total + lengths.len() / 2) / lengths.len(),
            spoken: dialogue_words(prose) > 0,
            opening: opening(&flat),
        });
        let words: Vec<(usize, &str)> = prose
            .unicode_word_indices()
            .filter(|(_, word)| word.chars().any(char::is_alphabetic))
            .collect();
        let keys: Vec<String> = words.iter().map(|(_, word)| fold_plain(word)).collect();
        self.count_words(at, prose, &words, &self.named(&keys));
        self.count_tracked(at, &keys);
    }

    /// Which words of a paragraph are part of the name of a root.
    fn named(&self, keys: &[String]) -> Vec<bool> {
        let mut covered = vec![false; keys.len()];
        for name in &self.names {
            for (start, window) in keys.windows(name.len()).enumerate() {
                if window == name.as_slice() {
                    covered[start..start + name.len()].fill(true);
                }
            }
        }
        covered
    }

    fn count_words(&mut self, at: usize, prose: &str, words: &[(usize, &str)], named: &[bool]) {
        for (&(offset, word), &named) in words.iter().zip(named) {
            let key = fold(word);
            if named || !content_word(&key) {
                continue;
            }
            if word.chars().next().is_some_and(char::is_lowercase) {
                self.lower.insert(key.clone());
            } else if !starts_sentence(&prose[..offset]) {
                self.capitalised.insert(key.clone());
            }
            let used = self.repeated.entry(key.clone()).or_insert_with(|| WordUse {
                word: key,
                count: 0,
                paragraphs: Vec::new(),
                tracked: false,
            });
            fall(used, at);
        }
    }

    fn count_tracked(&mut self, at: usize, keys: &[String]) {
        for ((_, wanted), used) in self.tracked.iter().zip(&mut self.watched) {
            for _ in keys.windows(wanted.len()).filter(|window| window == wanted) {
                fall(used, at);
            }
        }
    }

    fn finish(mut self) -> PartSound {
        let watched: BTreeSet<String> = self
            .tracked
            .iter()
            .map(|(_, words)| words.join(" "))
            .collect();
        // A word only ever written capitalised in the middle of a sentence is a name, and a name is not a repetition.
        let (lower, capitalised) = (&self.lower, &self.capitalised);
        let mut repeated: Vec<_> = self
            .repeated
            .into_values()
            .filter(|used| {
                used.count > 1
                    && !watched.contains(&fold_plain(&used.word))
                    && (lower.contains(&used.word) || !capitalised.contains(&used.word))
            })
            .collect();
        repeated.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.word.cmp(&b.word)));
        repeated.truncate(KEPT_WORDS);
        self.watched.retain(|used| used.count > 0);
        self.watched.append(&mut repeated);
        self.sound.words = self.watched;
        self.sound
    }
}

fn fall(used: &mut WordUse, paragraph: usize) {
    used.count += 1;
    if used.paragraphs.last() != Some(&paragraph) {
        used.paragraphs.push(paragraph);
    }
}

/// The first words of a paragraph, saying with «[…]» that it goes on.
fn opening(text: &str) -> String {
    let text = text.trim();
    let Some((cut, _)) = text.char_indices().nth(OPENING) else {
        return text.to_owned();
    };
    let kept = text[..cut]
        .rsplit_once(' ')
        .map_or(&text[..cut], |(head, _)| head);
    format!("{} […]", kept.trim_end())
}

#[cfg(test)]
mod tests {
    use super::{level_stretches, longest_silence};
    use crate::Document;

    fn document(body: &str) -> Document {
        Document::parse(format!("---\ntype: Branch\n---\n\n{body}"))
    }

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|&name| name.to_owned()).collect()
    }

    #[test]
    fn each_paragraph_has_its_pace_and_says_whether_someone_speaks() {
        let body = "Corre. La marea subió muy deprisa.\n\n—Sí —dijo.\n\n***\n\nNadie miró.";
        let sound = document(body).part_sound(&[], &[]);
        let paces: Vec<_> = sound
            .paragraphs
            .iter()
            .map(|p| (p.words, p.spoken))
            .collect();
        assert_eq!(paces, [(3, false), (2, true), (2, false)]);
        assert_eq!(sound.breaks.len(), 1, "the break is a scene's");
    }

    #[test]
    fn the_names_and_aliases_of_roots_are_never_repetitions() {
        let body = "Nora miraba las cartas. La Campana sonó.\n\nNora miraba la campana y las cartas, y la campana.";
        let sound = document(body).part_sound(
            &names(&["Nora Vance", "Nora", "Las cartas", "La campana"]),
            &[],
        );
        let words: Vec<_> = sound
            .words
            .iter()
            .map(|used| (used.word.as_str(), used.count))
            .collect();
        assert_eq!(words, [("miraba", 2)]);
        assert_eq!(sound.words[0].paragraphs, [0, 1]);
    }

    #[test]
    fn a_tracked_phrase_is_listed_first_from_its_first_use_and_says_where_it_falls() {
        let body = "De repente, sombra.\n\nSombra y sombra.";
        let sound = document(body).part_sound(&[], &names(&["de repente", "nunca"]));
        let words: Vec<_> = sound
            .words
            .iter()
            .map(|used| (used.word.as_str(), used.count, used.tracked))
            .collect();
        assert_eq!(words, [("de repente", 1, true), ("sombra", 3, false)]);
        assert_eq!(sound.words[0].paragraphs, [0]);
    }

    #[test]
    fn six_paragraphs_within_three_words_are_a_stretch_and_five_are_not() {
        assert_eq!(level_stretches(&[4, 5, 6, 4, 7, 4, 20]), [(0, 5)]);
        assert!(level_stretches(&[9, 9, 9, 9, 9, 20]).is_empty());
        assert!(level_stretches(&[4, 8, 4, 8, 4, 8, 4]).is_empty());
    }

    #[test]
    fn the_longest_run_without_anyone_speaking() {
        assert_eq!(
            longest_silence(&[true, false, false, false, true, false]),
            3
        );
        assert_eq!(longest_silence(&[]), 0);
        assert_eq!(longest_silence(&[true, true]), 0);
    }
}

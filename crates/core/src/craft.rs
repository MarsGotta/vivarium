//! Descriptive measurements of prose, independent of the editor and the index.

use std::collections::BTreeMap;

use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};
use unicode_segmentation::UnicodeSegmentation;

use std::collections::BTreeSet;

use crate::{
    BlockKind, Document,
    blocks::fixed_is_prose,
    inline::publishing_runs,
    mentions::{fold, starts_sentence},
};

/// Measurements of one branch's saved prose.
pub struct Craft {
    /// Estimated minutes at the same pace used for publishing.
    pub minutes: usize,
    /// Sentence lengths in words, grouped in paragraph order.
    pub rhythm: Vec<Vec<usize>>,
    /// Percentage of prose words spoken in em-dash dialogue.
    pub dialogue: usize,
    /// Most frequent repeated words and their frequencies.
    pub repeats: Vec<(String, usize)>,
    /// Runs of consecutive sentences of nearly the same length, in text order.
    pub flat: Vec<FlatRun>,
    /// The words and phrases the author tracks and how often each appears, in the author's order.
    /// Only those that appear at least once are listed.
    pub crutch: Vec<(String, usize)>,
}

/// The fewest consecutive sentences of similar length that count as a flat stretch.
pub const FLAT_MIN_SENTENCES: usize = 7;
/// How far, in words, a sentence may sit from the run's median length and still belong to it.
pub const FLAT_BAND: usize = 2;

/// A flat stretch: consecutive sentences whose lengths stay within [`FLAT_BAND`] words of the
/// run's median. Paragraphs are counted among the paragraphs that hold sentences, from 1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlatRun {
    /// The block (counting every block of the branch, from 0) where the run starts.
    pub block: usize,
    /// The first paragraph the run touches.
    pub first: usize,
    /// The last paragraph the run touches.
    pub last: usize,
    /// How many sentences the run holds.
    pub sentences: usize,
}

impl Document {
    /// Measures the text of a branch, leaving its source unchanged.
    #[must_use]
    pub fn craft(&self) -> Craft {
        self.craft_with(&[])
    }

    /// Measures the text of a branch and counts the words and phrases the author tracks.
    #[must_use]
    pub fn craft_with(&self, tracked: &[String]) -> Craft {
        let mut tally = Tally::new(tracked);
        for (block_index, block) in self.blocks().iter().enumerate() {
            let prose = block.kind == BlockKind::Paragraph || fixed_is_prose(self.text_of(block));
            if !prose || self.work_block(block).is_some() {
                continue;
            }
            let prose: String = publishing_runs(self.text_of(block))
                .into_iter()
                .map(|run| run.text)
                .collect();
            tally.read(block_index, &prose);
        }
        tally.finish(self.publishing_copy().minutes)
    }
}

/// What reading the prose block by block collects before it becomes a [`Craft`].
struct Tally<'a> {
    tracked: Vec<(&'a String, Vec<String>)>,
    crutch: Vec<usize>,
    sentences: Vec<(usize, usize, usize)>,
    words: usize,
    spoken: usize,
    frequency: BTreeMap<String, usize>,
    /// The words written in lower case somewhere, and those written capitalised in the middle of a
    /// sentence: a word only ever written the second way is a name, and a name is not a repetition.
    lower: BTreeSet<String>,
    capitalised: BTreeSet<String>,
    rhythm: Vec<Vec<usize>>,
}

impl<'a> Tally<'a> {
    fn new(tracked: &'a [String]) -> Self {
        let tracked: Vec<_> = tracked
            .iter()
            .map(|entry| (entry, phrase_words(entry)))
            .filter(|(_, words)| !words.is_empty())
            .collect();
        Self {
            crutch: vec![0; tracked.len()],
            tracked,
            sentences: Vec::new(),
            words: 0,
            spoken: 0,
            frequency: BTreeMap::new(),
            lower: BTreeSet::new(),
            capitalised: BTreeSet::new(),
            rhythm: Vec::new(),
        }
    }

    fn read(&mut self, block: usize, prose: &str) {
        let paragraph = prose.replace(['\n', '\r'], " ");
        let lengths: Vec<_> = paragraph
            .unicode_sentences()
            .map(|sentence| sentence.unicode_words().count())
            .filter(|&length| length != 0)
            .collect();
        self.words += lengths.iter().sum::<usize>();
        self.spoken += dialogue_words(prose);
        let spoken_words: Vec<&str> = prose
            .unicode_words()
            .filter(|word| word.chars().any(char::is_alphabetic))
            .collect();
        for (at, word) in prose.unicode_word_indices() {
            if !word.chars().any(char::is_alphabetic) {
                continue;
            }
            let key = fold(word);
            if !content_word(&key) {
                continue;
            }
            if word.chars().next().is_some_and(char::is_lowercase) {
                self.lower.insert(key.clone());
            } else if !starts_sentence(&prose[..at]) {
                self.capitalised.insert(key.clone());
            }
            *self.frequency.entry(key).or_insert(0) += 1;
        }
        self.count_tracked(&spoken_words);
        if !lengths.is_empty() {
            let paragraph = self.rhythm.len() + 1;
            self.sentences
                .extend(lengths.iter().map(|&length| (block, paragraph, length)));
            self.rhythm.push(lengths);
        }
    }

    fn count_tracked(&mut self, words: &[&str]) {
        if self.tracked.is_empty() {
            return;
        }
        let keys: Vec<String> = words.iter().map(|word| fold_plain(word)).collect();
        for ((_, wanted), total) in self.tracked.iter().zip(&mut self.crutch) {
            *total += keys
                .windows(wanted.len())
                .filter(|window| window == wanted)
                .count();
        }
    }

    fn finish(self, minutes: usize) -> Craft {
        let mut repeats: Vec<_> = self
            .frequency
            .into_iter()
            .filter(|(word, count)| {
                *count > 1 && (self.lower.contains(word) || !self.capitalised.contains(word))
            })
            .collect();
        repeats.sort_by(|(a, ac), (b, bc)| bc.cmp(ac).then_with(|| a.cmp(b)));
        repeats.truncate(3);
        Craft {
            minutes,
            rhythm: self.rhythm,
            dialogue: (self.spoken * 100 + self.words / 2)
                .checked_div(self.words)
                .unwrap_or(0)
                .min(100),
            repeats,
            flat: flat_runs(&self.sentences),
            crutch: self
                .tracked
                .iter()
                .zip(self.crutch)
                .filter(|(_, count)| *count > 0)
                .map(|((entry, _), count)| ((*entry).clone(), count))
                .collect(),
        }
    }
}

/// A word as the crutch counter compares it: case and accents do not matter.
pub(crate) fn fold_plain(word: &str) -> String {
    fold(word)
        .nfd()
        .filter(|ch| !is_combining_mark(*ch))
        .collect()
}

pub(crate) fn phrase_words(phrase: &str) -> Vec<String> {
    phrase
        .unicode_words()
        .filter(|word| word.chars().any(char::is_alphabetic))
        .map(fold_plain)
        .collect()
}

/// Finds runs of at least [`FLAT_MIN_SENTENCES`] sentences within [`FLAT_BAND`] words of their
/// median, from the earliest start, without overlap. Each sentence is (block, paragraph, words).
fn flat_runs(sentences: &[(usize, usize, usize)]) -> Vec<FlatRun> {
    let within = |window: &[(usize, usize, usize)]| {
        let mut sorted: Vec<_> = window.iter().map(|sentence| sentence.2).collect();
        sorted.sort_unstable();
        let median = sorted[(sorted.len() - 1) / 2];
        sorted
            .iter()
            .all(|&length| length.abs_diff(median) <= FLAT_BAND)
    };
    let mut runs = Vec::new();
    let mut start = 0;
    while start < sentences.len() {
        let mut end = start + 1;
        while end < sentences.len() && within(&sentences[start..=end]) {
            end += 1;
        }
        if end - start >= FLAT_MIN_SENTENCES {
            runs.push(FlatRun {
                block: sentences[start].0,
                first: sentences[start].1,
                last: sentences[end - 1].1,
                sentences: end - start,
            });
            start = end;
        } else {
            start += 1;
        }
    }
    runs
}

pub(crate) fn dialogue_words(prose: &str) -> usize {
    let mut in_dialogue = false;
    let mut speaking = false;
    let mut words = 0;
    for line in prose.lines() {
        let line = line.trim_start();
        if line.starts_with('—') {
            in_dialogue = true;
            speaking = false;
        }
        if in_dialogue {
            for (position, span) in line.split('—').enumerate() {
                if position > 0 {
                    speaking = !speaking;
                }
                if speaking {
                    words += span.unicode_words().count();
                }
            }
        }
    }
    words
}

/// Function words, and the verbs of a dialogue tag and the auxiliaries a narration leans on: they repeat in any prose
/// and say nothing of how it is written.
const STOPWORDS: [&str; 51] = [
    "ante",
    "bajo",
    "cada",
    "como",
    "con",
    "contra",
    "cual",
    "cuando",
    "del",
    "desde",
    "dijo",
    "donde",
    "dos",
    "ella",
    "ellas",
    "ellos",
    "entre",
    "era",
    "esa",
    "ese",
    "eso",
    "esta",
    "estaba",
    "estaban",
    "este",
    "esto",
    "fue",
    "había",
    "habían",
    "hacia",
    "hasta",
    "las",
    "les",
    "los",
    "más",
    "nos",
    "para",
    "pero",
    "por",
    "porque",
    "preguntó",
    "que",
    "quien",
    "respondió",
    "sin",
    "sobre",
    "son",
    "sus",
    "tras",
    "una",
    "uno",
];

/// Which way of counting the rest of a craft is in force (what a name, a dialogue tag or a quoted line adds to the
/// repetitions). Raise it when `Document::craft_with` counts differently, so that a craft kept in a cache is measured again.
const MEASURE: u32 = 5;

/// A token for the rules that measure a craft: the stop words and the way of counting. A craft kept in the index carries
/// it, so that a part whose text has not changed is still measured again when the rules did.
#[must_use]
pub fn craft_rules() -> String {
    let words = STOPWORDS.iter().flat_map(|word| word.bytes().chain([0]));
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in MEASURE.to_le_bytes().into_iter().chain(words) {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// Whether a word says something of its own: not a short one, a function word or the verb of a dialogue tag.
pub(crate) fn content_word(word: &str) -> bool {
    word.chars().count() > 2 && !STOPWORDS.contains(&word)
}

#[cfg(test)]
mod tests {
    use super::{FlatRun, craft_rules};
    use crate::Document;

    fn document(body: &str) -> Document {
        Document::parse(format!("---\ntype: Branch\n---\n\n{body}"))
    }

    #[test]
    fn seven_sentences_of_nearly_the_same_length_are_a_flat_stretch() {
        let flat = "Iris cruzó la puerta. Nora cerró la ventana. Theo guardó las cartas. ";
        let varied = "Corre. La marea subió muy deprisa sobre el muelle viejo y nadie lo vio. Sí.";
        let body = format!("{varied}\n\n{}\n\n{varied}", flat.repeat(3));
        let craft = document(&body).craft();
        assert_eq!(
            craft.flat,
            vec![FlatRun {
                block: 1,
                first: 2,
                last: 2,
                sentences: 9
            }]
        );
    }

    #[test]
    fn six_similar_sentences_or_a_varied_text_are_not_flat() {
        let six = "Iris cruzó la puerta. ".repeat(6);
        assert!(document(&six).craft().flat.is_empty());
        let varied = "Corre. La marea subió muy deprisa sobre el muelle viejo. Sí. No lo sé todavía, dijo. Fin.";
        assert!(document(varied).craft().flat.is_empty());
    }

    #[test]
    fn a_run_may_cross_paragraphs_and_reports_both_ends() {
        let paragraph = "Iris cruzó la puerta. Nora cerró la ventana. ";
        let body = format!("{p}\n\n{p}\n\n{p}\n\n{p}", p = paragraph);
        let flat = document(&body).craft().flat;
        assert_eq!(flat.len(), 1);
        assert_eq!((flat[0].first, flat[0].last, flat[0].sentences), (1, 4, 8));
    }

    #[test]
    fn tracked_words_and_phrases_count_whole_words_without_accents_or_case() {
        let body = "Todavía miraba. Miraba de repente, y de Repente no miraba. Mirar es otra cosa.\n\nTODAVIA.";
        let tracked = ["mirar", "miraba", "todavía", "de repente", "nunca"].map(String::from);
        let craft = document(body).craft_with(&tracked);
        assert_eq!(
            craft.crutch,
            vec![
                ("mirar".to_owned(), 1),
                ("miraba".to_owned(), 3),
                ("todavía".to_owned(), 2),
                ("de repente".to_owned(), 2),
            ]
        );
    }

    #[test]
    fn a_tracked_phrase_does_not_cross_a_paragraph() {
        let craft = document("Dijo de\n\nrepente nada.").craft_with(&["de repente".to_owned()]);
        assert!(craft.crutch.is_empty());
    }

    #[test]
    fn consecutive_dialogue_lines_and_soft_wraps_are_spoken() {
        for ending in ["\n", "\r\n"] {
            let prose = ["—**Sí.**", "—No, no", "puedo."].join(ending);
            assert_eq!(Document::parse(prose).craft().dialogue, 100);
        }
    }

    #[test]
    fn a_name_and_the_verb_of_a_dialogue_tag_are_not_repetitions() {
        let body = "Vio a Edith en la puerta. —Ven —dijo Edith—. Todavía no.\n\n—Todavía no —dijo—. Edith calló, y todavía esperó a Edith.";
        let craft = Document::parse(format!("---\ntype: Branch\n---\n\n{body}")).craft();
        assert_eq!(craft.repeats, vec![("todavía".to_owned(), 3)]);
    }

    #[test]
    fn measures_prose_and_ignores_the_narrator_inside_dialogue() {
        let source = "---\ntype: Branch\ntitle: Corre\n---\n\n—Corre —dijo—. **Corre**.\n\nLa marea subió.\n\n```\nCorre\n```\n";
        let craft = Document::parse(source.to_owned()).craft();
        assert_eq!(craft.minutes, 1);
        assert_eq!(craft.dialogue, 33);
        assert_eq!(craft.repeats, vec![("corre".to_owned(), 2)]);
        assert_eq!(craft.rhythm, vec![vec![2, 1], vec![3]]);
    }

    #[test]
    fn the_rules_token_is_stable_and_follows_the_stop_words() {
        assert_eq!(craft_rules(), craft_rules());
        assert_eq!(craft_rules().len(), 16);
        // The token of the rules in force at this writing: when the stop words or `MEASURE` change on purpose, this changes with them.
        assert_eq!(
            craft_rules(),
            "656d9fa764cc9265",
            "the rules that measure a craft changed: update the token here and the crafts in every index are measured again"
        );
    }
}

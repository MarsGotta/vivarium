//! Descriptive measurements of prose, independent of the editor and the index.

use std::collections::BTreeMap;

use unicode_segmentation::UnicodeSegmentation;

use crate::{BlockKind, Document, blocks::fixed_is_prose, inline::publishing_runs, mentions::fold};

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
}

impl Document {
    /// Measures the text of a branch, leaving its source unchanged.
    #[must_use]
    pub fn craft(&self) -> Craft {
        let mut words = 0;
        let mut spoken = 0;
        let mut frequency = BTreeMap::new();
        let mut rhythm = Vec::new();
        for block in self.blocks() {
            if block.kind != BlockKind::Paragraph && !fixed_is_prose(self.text_of(block)) {
                continue;
            }
            let prose: String = publishing_runs(self.text_of(block))
                .into_iter()
                .map(|run| run.text)
                .collect();
            let paragraph = prose.replace(['\n', '\r'], " ");
            let lengths: Vec<_> = paragraph
                .unicode_sentences()
                .map(|sentence| sentence.unicode_words().count())
                .filter(|&length| length != 0)
                .collect();
            words += lengths.iter().sum::<usize>();
            spoken += dialogue_words(&prose);
            for word in prose
                .unicode_words()
                .filter(|word| word.chars().any(char::is_alphabetic))
            {
                let key = fold(word);
                if content_word(&key) {
                    *frequency.entry(key).or_insert(0) += 1;
                }
            }
            if !lengths.is_empty() {
                rhythm.push(lengths);
            }
        }
        let mut repeats: Vec<_> = frequency
            .into_iter()
            .filter(|(_, count)| *count > 1)
            .collect();
        repeats.sort_by(|(a, ac), (b, bc)| bc.cmp(ac).then_with(|| a.cmp(b)));
        repeats.truncate(3);
        Craft {
            minutes: self.publishing_copy().minutes,
            rhythm,
            dialogue: (spoken * 100 + words / 2)
                .checked_div(words)
                .unwrap_or(0)
                .min(100),
            repeats,
        }
    }
}

fn dialogue_words(prose: &str) -> usize {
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

fn content_word(word: &str) -> bool {
    word.chars().count() > 2
        && !matches!(
            word,
            "ante"
                | "bajo"
                | "cada"
                | "como"
                | "con"
                | "contra"
                | "cual"
                | "cuando"
                | "del"
                | "desde"
                | "donde"
                | "ella"
                | "ellas"
                | "ellos"
                | "entre"
                | "era"
                | "esa"
                | "ese"
                | "eso"
                | "esta"
                | "este"
                | "esto"
                | "fue"
                | "hacia"
                | "hasta"
                | "las"
                | "les"
                | "los"
                | "más"
                | "nos"
                | "para"
                | "pero"
                | "por"
                | "porque"
                | "que"
                | "quien"
                | "sin"
                | "sobre"
                | "son"
                | "sus"
                | "tras"
                | "una"
                | "uno"
        )
}

#[cfg(test)]
mod tests {
    use crate::Document;

    #[test]
    fn consecutive_dialogue_lines_and_soft_wraps_are_spoken() {
        for ending in ["\n", "\r\n"] {
            let prose = ["—**Sí.**", "—No, no", "puedo."].join(ending);
            assert_eq!(Document::parse(prose).craft().dialogue, 100);
        }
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
}

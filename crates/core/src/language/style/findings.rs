//! The findings of the style report: every place where a part goes past a cap.

use crate::language::craft::phrase_words;
use crate::language::style::Caps;
use crate::language::style::sentences::{Sentence, find_in, sentences};
use crate::text::document::Document;

/// What a check found that the author capped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StyleKind {
    /// The part's sentences are longer on average than the cap.
    MeanSentence,
    /// More «como» than the cap.
    Comparison,
    /// A sentence chains more «y» than the cap.
    Chained,
    /// A form the author forbade.
    Forbidden,
    /// A word used more often in the part than its limit.
    Limit,
}

/// One place where a part goes past a cap.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StyleFinding {
    /// Which cap.
    pub kind: StyleKind,
    /// The block (counting every block of the part, from 0) it is in.
    pub block: usize,
    /// The paragraph, counting those that hold sentences, from 1.
    pub paragraph: usize,
    /// The sentence it is in.
    pub quote: String,
    /// The forbidden or limited word, when it is one.
    pub term: Option<String>,
    /// How much the part has of it.
    pub count: usize,
    /// How much the cap allows.
    pub limit: usize,
}

fn finding(
    sentence: &Sentence,
    kind: StyleKind,
    term: Option<String>,
    count: usize,
    limit: usize,
) -> StyleFinding {
    StyleFinding {
        kind,
        block: sentence.block,
        paragraph: sentence.paragraph,
        quote: sentence.text.clone(),
        term,
        count,
        limit,
    }
}

/// One finding for each use of `wanted` past the `most` the part may have.
fn past_limit(
    all: &[Sentence],
    wanted: &[String],
    term: &str,
    kind: StyleKind,
    most: usize,
) -> Vec<StyleFinding> {
    let total: usize = all.iter().map(|s| find_in(&s.words, wanted)).sum();
    let mut seen = 0;
    let mut out = Vec::new();
    for sentence in all {
        for _ in 0..find_in(&sentence.words, wanted) {
            seen += 1;
            if seen > most {
                out.push(finding(sentence, kind, Some(term.to_owned()), total, most));
            }
        }
    }
    out
}

fn mean_finding(all: &[Sentence], cap: usize) -> Option<StyleFinding> {
    let mean = (all.iter().map(|s| s.count).sum::<usize>() * 10 / all.len().max(1) + 5) / 10;
    let longest = all.iter().max_by_key(|s| s.count)?;
    (mean > cap).then(|| finding(longest, StyleKind::MeanSentence, None, mean, cap))
}

fn chained_findings(all: &[Sentence], cap: usize) -> Vec<StyleFinding> {
    let wanted = vec!["y".to_owned()];
    all.iter()
        .filter_map(|sentence| {
            let chained = find_in(&sentence.words, &wanted);
            (chained > cap)
                .then(|| finding(sentence, StyleKind::Chained, Some("y".into()), chained, cap))
        })
        .collect()
}

fn forbidden_findings(all: &[Sentence], form: &str) -> Vec<StyleFinding> {
    let wanted = phrase_words(form);
    all.iter()
        .filter_map(|sentence| {
            let count = find_in(&sentence.words, &wanted);
            (count > 0).then(|| {
                finding(
                    sentence,
                    StyleKind::Forbidden,
                    Some(form.to_owned()),
                    count,
                    0,
                )
            })
        })
        .collect()
}

/// Every place the part goes past the author's caps, in the order of the text.
#[must_use]
pub fn style_findings(document: &Document, caps: &Caps) -> Vec<StyleFinding> {
    let all = sentences(document);
    let mut out = Vec::new();
    out.extend(caps.sentence_mean.and_then(|cap| mean_finding(&all, cap)));
    if let Some(cap) = caps.comparisons {
        let wanted = vec!["como".to_owned()];
        out.extend(past_limit(
            &all,
            &wanted,
            "como",
            StyleKind::Comparison,
            cap,
        ));
    }
    out.extend(
        caps.chained
            .into_iter()
            .flat_map(|cap| chained_findings(&all, cap)),
    );
    for form in &caps.forbidden {
        out.extend(forbidden_findings(&all, form));
    }
    for (word, most) in &caps.limits {
        out.extend(past_limit(
            &all,
            &phrase_words(word),
            word,
            StyleKind::Limit,
            *most,
        ));
    }
    out.sort_by_key(|finding| (finding.block, finding.paragraph));
    out
}

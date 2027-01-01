//! The words the views of a work's documents are read with.

use serde::Deserialize;
use vivarium_core::Kit;

use crate::kit::file_of;

/// The words the views of the work's documents read (P19), as the kit file writes them. A kit without them
/// recognises nothing, and every block of its documents is a note.
#[derive(Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct ViewsFile {
    decided: Vec<String>,
    proposed: Vec<String>,
    kept_for_end: Vec<String>,
    joiners: Vec<String>,
    by: Vec<String>,
    on: Vec<String>,
    of: String,
    zeed: ZeedViewFile,
    tone: ToneViewFile,
    guide: GuideViewFile,
    outline: OutlineViewFile,
}

/// The words the Escaleta's own paragraphs are read with.
#[derive(Clone, Default, Deserialize)]
#[serde(default)]
struct OutlineViewFile {
    when: String,
    turning: Vec<String>,
    threads: Vec<String>,
    marks: Vec<String>,
    weekdays: Vec<String>,
}

/// The Tono's words: its dials, its examples, its two lists and the checks a «nunca» rule may name.
#[derive(Clone, Default, Deserialize)]
#[serde(default)]
struct ToneViewFile {
    dials: Vec<DialFile>,
    example: Vec<String>,
    yes: Vec<String>,
    never: Vec<String>,
    quoted: Vec<String>,
    checks: ChecksFile,
}

#[derive(Clone, Default, Deserialize)]
#[serde(default)]
struct DialFile {
    name: String,
    low: String,
    high: String,
}

/// The words that name each deterministic check of Revisar, by the check.
#[derive(Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct ChecksFile {
    dash: Vec<String>,
    quotes: Vec<String>,
    opening: Vec<String>,
    dots: Vec<String>,
    space: Vec<String>,
    mean_sentence: Vec<String>,
    comparison: Vec<String>,
    chained: Vec<String>,
}

impl ChecksFile {
    fn rules(self) -> Vec<(vivarium_core::NeverRule, Vec<String>)> {
        use vivarium_core::NeverRule;
        vec![
            (NeverRule::Dash, self.dash),
            (NeverRule::Quotes, self.quotes),
            (NeverRule::Opening, self.opening),
            (NeverRule::Dots, self.dots),
            (NeverRule::Space, self.space),
            (NeverRule::MeanSentence, self.mean_sentence),
            (NeverRule::Comparison, self.comparison),
            (NeverRule::Chained, self.chained),
        ]
    }
}

/// The practice guide's words.
#[derive(Clone, Default, Deserialize)]
#[serde(default)]
struct GuideViewFile {
    now: Vec<String>,
    since: Vec<String>,
    not: Vec<String>,
    so: Vec<String>,
    settled: Vec<String>,
    have: Vec<String>,
    before: Vec<String>,
    from: String,
    to: String,
}

#[derive(Clone, Default, Deserialize)]
#[serde(default)]
struct ZeedViewFile {
    title: Vec<String>,
    premise: Vec<String>,
    question: Vec<String>,
    answered: Vec<String>,
    wants: Vec<String>,
    fears: Vec<String>,
    swap: Vec<String>,
    audience: Vec<String>,
}

/// The words the views of a kit's documents read, with the kit's months.
pub(crate) fn view_words(kit: &Kit) -> vivarium_core::ViewWords {
    let views = file_of(kit)
        .map(|file| file.views.clone())
        .unwrap_or_default();
    let zeed = views.zeed;
    vivarium_core::ViewWords {
        decided: views.decided,
        proposed: views.proposed,
        kept_for_end: views.kept_for_end,
        joiners: views.joiners,
        by: views.by,
        on: views.on,
        of: views.of,
        months: kit.bring_in.retired.months.clone(),
        zeed: vivarium_core::ZeedWords {
            title: zeed.title,
            premise: zeed.premise,
            question: zeed.question,
            answered: zeed.answered,
            wants: zeed.wants,
            fears: zeed.fears,
            swap: zeed.swap,
            audience: zeed.audience,
        },
        outline: vivarium_core::OutlineWords {
            when: views.outline.when,
            turning: views.outline.turning,
            threads: views.outline.threads,
            marks: views.outline.marks,
            weekdays: views.outline.weekdays,
        },
        tone: tone_words(views.tone),
        guide: guide_words(views.guide),
    }
}

fn tone_words(tone: ToneViewFile) -> vivarium_core::ToneWords {
    vivarium_core::ToneWords {
        dials: tone
            .dials
            .into_iter()
            .map(|dial| vivarium_core::DialWords {
                name: dial.name,
                low: dial.low,
                high: dial.high,
            })
            .collect(),
        example: tone.example,
        yes: tone.yes,
        never: tone.never,
        quoted: tone.quoted,
        checks: tone.checks.rules(),
    }
}

fn guide_words(guide: GuideViewFile) -> vivarium_core::GuideWords {
    vivarium_core::GuideWords {
        now: guide.now,
        since: guide.since,
        not: guide.not,
        so: guide.so,
        settled: guide.settled,
        have: guide.have,
        before: guide.before,
        from: guide.from,
        to: guide.to,
    }
}

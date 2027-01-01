//! `read_craft_metrics`: a part's numbers next to the author's own baseline.

use serde_json::{Value, json};

use crate::kit;
use crate::story::index::{CraftRow, RepeatedWord};
use crate::team::tools::story::Ctx;
use crate::team::tools::story::facts::work_metrics;

const REPEATS: usize = 5;

/// What one part's craft says, in numbers.
struct Numbers {
    minutes: f64,
    sentences: f64,
    mean_sentence: f64,
    dialogue: f64,
    flat: f64,
    repeated: f64,
}

impl Numbers {
    fn of(row: &CraftRow) -> Self {
        let lengths: Vec<usize> = row.craft.rhythm.iter().flatten().copied().collect();
        let sentences = lengths.len();
        let mean_sentence = if sentences == 0 {
            0.0
        } else {
            lengths.iter().sum::<usize>() as f64 / sentences as f64
        };
        Self {
            minutes: row.craft.minutes as f64,
            sentences: sentences as f64,
            mean_sentence,
            dialogue: row.craft.dialogue as f64,
            flat: row.craft.flat.len() as f64,
            repeated: row
                .craft
                .repeats
                .iter()
                .map(|word| word.count)
                .sum::<usize>() as f64,
        }
    }

    fn values(&self) -> [(&'static str, f64); 6] {
        [
            ("minutes", self.minutes),
            ("sentences", self.sentences),
            ("meanSentenceWords", self.mean_sentence),
            ("dialoguePercent", self.dialogue),
            ("flatStretches", self.flat),
            ("repeatedWordUses", self.repeated),
        ]
    }
}

fn round(value: f64) -> f64 {
    (value * 10.0).round() / 10.0
}

/// The mean and the spread (standard deviation) of each number across the earlier published parts.
fn baseline(earlier: &[Numbers], talks: bool) -> Value {
    let count = earlier.len() as f64;
    let mut out = serde_json::Map::new();
    for (index, (name, _)) in Numbers::of_zero().values().iter().enumerate() {
        let samples: Vec<f64> = earlier.iter().map(|part| part.values()[index].1).collect();
        let mean = samples.iter().sum::<f64>() / count;
        let spread = (samples
            .iter()
            .map(|value| (value - mean).powi(2))
            .sum::<f64>()
            / count)
            .sqrt();
        out.insert(
            (*name).to_owned(),
            json!({ "mean": round(mean), "spread": round(spread) }),
        );
    }
    if !talks {
        out.remove("dialoguePercent");
    }
    Value::Object(out)
}

impl Numbers {
    fn of_zero() -> Self {
        Self {
            minutes: 0.0,
            sentences: 0.0,
            mean_sentence: 0.0,
            dialogue: 0.0,
            flat: 0.0,
            repeated: 0.0,
        }
    }
}

pub(crate) fn read(ctx: &Ctx<'_>, branch: &str) -> Result<Value, String> {
    let metrics = work_metrics(ctx).ok_or_else(|| "the craft numbers cannot be read".to_owned())?;
    let row = metrics
        .parts
        .iter()
        .find(|row| row.id == branch)
        .ok_or_else(|| {
            format!("{branch} is not a branch of the publishable level, which is the one measured")
        })?;
    let earlier: Vec<Numbers> = metrics
        .parts
        .iter()
        .filter(|other| other.id != branch && other.firm)
        .map(Numbers::of)
        .collect();
    let here = Numbers::of(row);
    let talks = kit::talks(&ctx.server.kit, ctx.work.path());
    let part = here
        .values()
        .iter()
        .filter(|(name, _)| talks || *name != "dialoguePercent")
        .map(|(name, value)| ((*name).to_owned(), json!(round(*value))))
        .collect::<serde_json::Map<_, _>>();
    let top = |words: &[RepeatedWord]| {
        words
            .iter()
            .take(REPEATS)
            .map(|word| json!({ "word": word.word, "count": word.count }))
            .collect::<Vec<_>>()
    };
    Ok(json!({
        "branch": branch, "label": row.label, "published": row.firm,
        "part": part,
        "flatStretchesAt": row.craft.flat.iter().take(REPEATS)
            .map(|run| json!({ "paragraphs": [run.first, run.last], "sentences": run.sentences }))
            .collect::<Vec<_>>(),
        "repeatedWords": top(&row.craft.repeats),
        "trackedWords": top(&row.craft.crutch),
        "baseline": (!earlier.is_empty()).then(|| json!({
            "publishedParts": earlier.len(), "numbers": baseline(&earlier, talks),
        })),
    }))
}

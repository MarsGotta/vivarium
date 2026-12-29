use std::ops::RangeInclusive;
use std::path::Path;
use std::sync::Mutex;

use serde::Deserialize;
use serde_json::{Value, json};
use vivarium_core::{Document, with_media_stand_ins};

use crate::comments::{Comment, Reply, Review};
use crate::engine::lock;
use crate::error::EngineError;
use crate::settings::Model;
use crate::store::{Directory, hash};

/// The paragraphs given on each side of those the comment quotes.
const AROUND: usize = 2;

type SaveAnswer = Box<dyn FnOnce(&Comment, Reply) -> Result<(), EngineError> + Send>;

pub(crate) struct Discussion {
    pub(in crate::ai) comment: Comment,
    exchange: Mutex<Exchange>,
}

struct Exchange {
    read: bool,
    answer: Option<Answer>,
    save: Option<SaveAnswer>,
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct Answer {
    /// Your reply to the author, in Spanish.
    pub(crate) text: String,
    /// Optional replacement for the thread's exact quote. Omit to keep the current proposal.
    pub(crate) proposal: Option<String>,
}

impl Discussion {
    pub(crate) fn new(comment: Comment, save: SaveAnswer) -> Self {
        Self {
            comment,
            exchange: Mutex::new(Exchange {
                read: false,
                answer: None,
                save: Some(save),
            }),
        }
    }

    /// The thread, with the whole paragraphs of its quote and those around them, from the part
    /// `branch` of `work` as it is saved.
    pub(in crate::ai) fn read(&self, work: &Directory, branch: &str, verse: bool) -> String {
        lock(&self.exchange).read = true;
        json!({
            "author": self.comment.author,
            "quote": self.comment.quote,
            "passage": self.passage(work, branch, verse),
            "rationale": self.comment.rationale,
            "label": self.comment.label,
            "root": self.comment.root,
            "proposal": self.comment.proposal,
            "thread": self.comment.thread,
        })
        .to_string()
    }

    /// The paragraphs the quote is in, with those before and after, whole. When the words are no
    /// longer in the part, it says so and gives what the comment kept of them.
    fn passage(&self, work: &Directory, branch: &str, verse: bool) -> Value {
        let Some((document, quoted)) = self.located(work, branch, verse) else {
            return json!({
                "note": "these words are no longer in the part as it is saved: read_branch gives it",
                "keptBefore": self.comment.prefix, "keptAfter": self.comment.suffix,
            });
        };
        let blocks = document.blocks();
        let text = |range: std::ops::Range<usize>| -> Vec<String> {
            blocks[range]
                .iter()
                .map(|block| with_media_stand_ins(document.text_of(block)))
                .collect()
        };
        let (first, after) = (*quoted.start(), quoted.end() + 1);
        json!({
            "paragraphsBefore": text(first.saturating_sub(AROUND)..first),
            "paragraphsOfTheQuote": text(first..after),
            "paragraphsAfter": text(after..blocks.len().min(after + AROUND)),
        })
    }

    /// The saved part and which of its paragraphs hold the quote.
    fn located(
        &self,
        work: &Directory,
        branch: &str,
        verse: bool,
    ) -> Option<(Document, RangeInclusive<usize>)> {
        let source = String::from_utf8(work.read(Path::new(branch)).ok()?).ok()?;
        let revision = hash(source.as_bytes());
        let document = Document::parse_as(source, verse);
        let card = Review::read_at(work, &work.path().join(branch), &revision)
            .ok()
            .and_then(|review| {
                let cards = review.cards(&document);
                cards
                    .into_iter()
                    .find(|card| card.comment.id == self.comment.id)
            });
        let ranges = card.map(|card| card.ranges).unwrap_or_default();
        let blocks = document.blocks();
        let mut held: Vec<usize> = ranges
            .iter()
            .filter_map(|range| blocks.iter().position(|block| block.id == range.block_id))
            .collect();
        if held.is_empty() {
            let holds = |block| document.text_of(block).contains(&self.comment.quote);
            held.extend(blocks.iter().position(holds));
        }
        let (first, last) = (*held.iter().min()?, *held.iter().max()?);
        Some((document, first..=last))
    }

    pub(in crate::ai) fn answer(&self, mut answer: Answer) -> bool {
        let mut exchange = lock(&self.exchange);
        if !exchange.read
            || exchange.answer.is_some()
            || answer.text.trim().is_empty()
            || answer.text.len() > 16_384
        {
            return false;
        }
        answer.proposal = answer.proposal.filter(|text| text.len() <= 65_536);
        exchange.answer = Some(answer);
        true
    }

    pub(super) fn finish(&self, model: Option<Model>) -> bool {
        let (answer, save) = {
            let mut exchange = lock(&self.exchange);
            (exchange.answer.take(), exchange.save.take())
        };
        answer
            .zip(save)
            .is_some_and(|(Answer { text, proposal }, save)| {
                let reply = Reply {
                    text,
                    proposal,
                    model,
                };
                save(&self.comment, reply).is_ok()
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_thread_comes_with_whole_paragraphs_around_its_quote()
    -> Result<(), Box<dyn std::error::Error>> {
        let folder = tempfile::tempdir()?;
        let long = "Nora esperaba la marea desde antes de que sonara la campana del faro viejo.";
        let part = format!("Uno.\n\n{long}\n\nMe quedo, dijo.\n\nCuatro.\n\nCinco.\n\nSeis.\n");
        std::fs::write(folder.path().join("part.md"), part)?;
        let comment =
            serde_json::from_value(json!({ "id": "c1", "author": "author", "label": "voz",
            "quote": "Me quedo", "prefix": "la campana del faro viejo.\n\n", "suffix": ", dijo.",
            "rationale": "Corto.", "proposal": null, "status": "open", "reason": null,
            "createdAt": "2026-12-09T12:00:00Z" }))?;
        let thread = Discussion::new(comment, Box::new(|_, _| Ok(())));
        let read: Value =
            serde_json::from_str(&thread.read(&Directory::open(folder.path())?, "part.md", false))?;
        let passage = &read["passage"];
        assert_eq!(passage["paragraphsBefore"], json!(["Uno.", long]), "{read}");
        assert_eq!(
            passage["paragraphsOfTheQuote"],
            json!(["Me quedo, dijo."]),
            "{read}"
        );
        assert_eq!(
            passage["paragraphsAfter"],
            json!(["Cuatro.", "Cinco."]),
            "{read}"
        );
        Ok(())
    }
}

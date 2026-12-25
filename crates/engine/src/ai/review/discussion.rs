use std::sync::Mutex;

use serde::Deserialize;

use crate::comments::{Comment, Reply};
use crate::engine::lock;
use crate::error::EngineError;
use crate::settings::Model;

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

    pub(in crate::ai) fn read(&self) -> String {
        lock(&self.exchange).read = true;
        serde_json::json!({
            "author": self.comment.author,
            "quote": self.comment.quote,
            "before": self.comment.prefix,
            "after": self.comment.suffix,
            "rationale": self.comment.rationale,
            "label": self.comment.label,
            "root": self.comment.root,
            "proposal": self.comment.proposal,
            "thread": self.comment.thread,
        })
        .to_string()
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

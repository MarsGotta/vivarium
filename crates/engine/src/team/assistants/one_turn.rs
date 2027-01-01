//! A turn with no tool, asked of the tool chosen for the conversations: Codex, or Claude Code when it is
//! the one chosen or Codex is away. The answer is untrusted: it is read into the type asked for, the same
//! whichever tool gave it, and whoever asked checks what it says.

use std::sync::Arc;

use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use serde_json::Value;
use tokio_util::sync::CancellationToken;

use crate::base::error::EngineError;
use crate::team::assistants::ask::Turn;
use crate::team::assistants::choice::Assistant;
use crate::team::assistants::record::{self, Fault};
use crate::team::assistants::reply::Said;
use crate::team::assistants::tasks::Task;
use crate::team::payload::ReviewStage;

/// What a turn with no tool is for, which also says what stops it.
#[derive(Debug)]
pub(crate) enum OneTurn {
    /// The fields of a root being created, which can be stopped by itself: with what it carries.
    RootFill(CancellationToken),
    /// A turn of the conversation that starts a tree.
    TreeReply,
    /// One a phone asked for: «Parar» on this Mac does not reach it.
    PhoneTreeReply,
}

impl OneTurn {
    /// What the error that says no complete answer came calls it.
    const fn name(&self) -> &'static str {
        match self {
            Self::RootFill(_) => "root proposal",
            Self::TreeReply => "tree reply",
            Self::PhoneTreeReply => "tree reply for a phone",
        }
    }

    /// The task the error log and the folder of the run name it by.
    const fn task(&self) -> &'static str {
        match self {
            Self::RootFill(_) => "fill-root",
            Self::TreeReply | Self::PhoneTreeReply => "new-tree",
        }
    }
}

/// What the turn came to: the answer, or why there is none, with how it is to be written down.
type Answered<T> = (ReviewStage, Result<T, EngineError>);

/// Takes the turn and writes down how it ended.
pub(crate) async fn ask<T: DeserializeOwned + JsonSchema>(
    assistant: Assistant,
    (prompt, turn): (String, OneTurn),
    stop: CancellationToken,
) -> Result<T, EngineError> {
    let assistant = Arc::new(assistant);
    let (stage, answer) = take(&assistant, (&prompt, turn), &stop).await;
    let stage = if stop.is_cancelled() {
        ReviewStage::Cancelled
    } else {
        stage
    };
    assistant.note(stage);
    answer
}

async fn take<T: DeserializeOwned + JsonSchema>(
    assistant: &Assistant,
    (prompt, turn): (&str, OneTurn),
    stop: &CancellationToken,
) -> Answered<T> {
    let failed = || {
        EngineError::Invalid(format!(
            "the AI did not return a complete {}: it was stopped or gave no usable answer",
            turn.name()
        ))
    };
    let task = turn.task();
    let tool = match assistant.settle(stop, true).await {
        Ok((tool, _)) => tool,
        Err(stage) => {
            record::turn_failed(&stage, &assistant.model(), task, Fault::default());
            return (stage, Err(failed()));
        }
    };
    let Some(schema) = shape_of::<T>() else {
        return (ReviewStage::Error, Err(failed()));
    };
    let mut fault = Fault::default();
    let asked = Turn {
        prompt: prompt.to_owned(),
        system: None,
        tuning: assistant.tuning_for(Task::Chat, tool),
    };
    let answered = assistant
        .programs()
        .one_answer(tool, &asked, (&schema, task), (stop, &mut fault))
        .await;
    let said = match answered {
        Ok(said) => said,
        Err((stage, error)) => {
            record::turn_failed(&stage, &tool, task, fault);
            return (stage, Err(error));
        }
    };
    let unread = said.is_some();
    if let Some(answer) = read(assistant, said) {
        return (ReviewStage::Done, Ok(answer));
    }
    if unread {
        fault.kind = "answer-not-understood";
    }
    if !stop.is_cancelled() {
        record::turn_failed(&ReviewStage::Error, &tool, task, fault);
    }
    (ReviewStage::Error, Err(failed()))
}

/// The shape of the answer. It does not say which draft of JSON Schema it is written in: Claude Code takes
/// that line for a reference it cannot find and ends without asking the model.
fn shape_of<T: JsonSchema>() -> Option<Value> {
    let mut schema = serde_json::to_value(schemars::schema_for!(T)).ok()?;
    schema.as_object_mut()?.remove("$schema");
    Some(schema)
}

fn read<T: DeserializeOwned>(assistant: &Assistant, said: Option<Said>) -> Option<T> {
    let said = said?;
    assistant.ran().reported(said.model.as_deref());
    serde_json::from_value(said.answer).ok()
}

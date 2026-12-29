//! A turn with no tool, asked of the tool chosen for the conversations: Codex, or Claude Code when it is
//! the one chosen or Codex is away. The answer is untrusted: it is read into the type asked for, the same
//! whichever tool gave it, and whoever asked checks what it says.

use std::sync::Arc;

use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use serde_json::Value;
use tokio_util::sync::CancellationToken;

use super::claude::Agent;
use super::claude::one_turn::Said;
use super::record::{self, Fault};
use crate::EngineError;
use crate::payload::{ClaudeStatus, ReviewStage};
use crate::settings::{Model, Task};

/// What a fill of a root is called, which is also what tells that it can be stopped.
pub(crate) const ROOT_FILL: &str = "root proposal";

/// The start of the name of the empty folder Claude Code takes the turn in.
fn folder(what: &str) -> &'static str {
    if what == ROOT_FILL {
        "vivarium-fill-root-"
    } else {
        "vivarium-new-tree-"
    }
}

/// What the turn came to: the answer, or why there is none, with how it is to be written down.
type Turn<T> = (ReviewStage, Result<T, EngineError>);

/// Takes the turn and writes down how it ended. `what` names what was asked, for the error she is given.
pub(crate) async fn ask<T: DeserializeOwned + JsonSchema>(
    agent: Agent,
    (prompt, what): (String, &'static str),
    stop: CancellationToken,
) -> Result<T, EngineError> {
    let agent = Arc::new(agent);
    let (stage, answer) = take(&agent, (&prompt, what), &stop).await;
    let stage = if stop.is_cancelled() {
        ReviewStage::Cancelled
    } else {
        stage
    };
    agent.note(stage);
    answer
}

async fn take<T: DeserializeOwned + JsonSchema>(
    agent: &Agent,
    (prompt, what): (&str, &str),
    stop: &CancellationToken,
) -> Turn<T> {
    let failed = || {
        EngineError::Invalid(format!(
            "the AI did not return a complete {what}: it was stopped or gave no usable answer"
        ))
    };
    let task = if what == ROOT_FILL {
        "fill-root"
    } else {
        "new-tree"
    };
    let tool = match agent.settle(stop, true).await {
        Ok(tool) => tool,
        Err(stage) => {
            record::turn_failed(&stage, &agent.model(), task, Fault::default());
            return (stage, Err(failed()));
        }
    };
    let Some(schema) = shape_of::<T>() else {
        return (ReviewStage::Error, Err(failed()));
    };
    let mut fault = Fault::default();
    let tuning = agent.tuning_for(Task::Chat, tool);
    let said = match tool {
        Model::Codex => codex(agent, (prompt, &schema), &tuning, (stop, &mut fault)).await,
        Model::Claude => {
            let asked = (prompt, &schema, folder(what));
            match claude(agent, asked, &tuning, (stop, &mut fault)).await {
                Ok(said) => said,
                Err((stage, error)) => {
                    record::turn_failed(&stage, &tool, task, fault);
                    return (stage, Err(error));
                }
            }
        }
    };
    let unread = said.is_some();
    if let Some(answer) = read(agent, said) {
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

async fn codex(
    agent: &Agent,
    (prompt, schema): (&str, &Value),
    tuning: &[String],
    (stop, fault): (&CancellationToken, &mut Fault),
) -> Option<Said> {
    let answer = agent
        .jobs()
        .codex
        .one_turn((prompt, schema), tuning, stop, fault)
        .await?;
    Some(Said {
        answer,
        model: None,
    })
}

async fn claude(
    agent: &Agent,
    asked: (&str, &Value, &str),
    tuning: &[String],
    (stop, fault): (&CancellationToken, &mut Fault),
) -> Result<Option<Said>, (ReviewStage, EngineError)> {
    let claude = &agent.jobs().claude;
    if !matches!(claude.status(stop).await, ClaudeStatus::Connected { .. }) {
        let away = EngineError::Invalid("Claude is not connected".into());
        return Err((ReviewStage::SignedOut, away));
    }
    claude
        .one_turn(asked, tuning, stop, fault)
        .await
        .map_err(|error| (ReviewStage::Error, error))
}

fn read<T: DeserializeOwned>(agent: &Agent, said: Option<Said>) -> Option<T> {
    let said = said?;
    agent.ran().reported(said.model.as_deref());
    serde_json::from_value(said.answer).ok()
}

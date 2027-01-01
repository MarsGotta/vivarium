//! The four things asked of a program, whichever it is: how it is, a monitored run, a reply of the chat and one turn with
//! no tool. Each is one match, and nothing outside this module asks which program it has before it asks one of them.

use std::sync::Arc;

use serde_json::Value;
use tokio_util::sync::CancellationToken;

use crate::base::assistants::{ClaudeStatus, CodexStatus, Model};
use crate::base::error::EngineError;
use crate::team::assistants::claude::ResetAt;
use crate::team::assistants::programs::Programs;
use crate::team::assistants::ran::Ran;
use crate::team::assistants::record;
use crate::team::assistants::reply::{ChatOutput, Said};
use crate::team::chat::{ChatStage, Scope};
use crate::team::payload::ReviewStage;
use crate::team::tools::{self, Running, Vivarium};

/// One turn of a program: what it is told.
#[derive(Clone, Default)]
pub(crate) struct Turn {
    pub(crate) prompt: String,
    /// The stable layer, which ends the system prompt.
    pub(crate) system: Option<String>,
    /// The model flags of the duty.
    pub(crate) tuning: Vec<String>,
}

/// Where a turn stands in its conversation, for a program that keeps a process for it.
#[derive(Clone)]
pub(crate) struct Follows {
    pub(crate) work: String,
    pub(crate) conversation: String,
    /// This turn and the one before it: a process that has seen the one before may be asked only this one.
    pub(crate) turn: String,
    pub(crate) after: Option<String>,
    /// The question alone, for a process that knows the rest.
    pub(crate) next: String,
}

/// How a program is, whichever words it has for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum State {
    Connected,
    Missing,
    Outdated,
    SignedOut,
    Expired,
    Error,
}

impl State {
    /// How a run ends that asks a program in this state, when it was asked for by name.
    pub(super) fn refusal(self) -> ReviewStage {
        match self {
            Self::Missing => ReviewStage::Missing,
            Self::Outdated => ReviewStage::Outdated,
            Self::Error => ReviewStage::Error,
            _ => ReviewStage::SignedOut,
        }
    }
}

impl From<ClaudeStatus> for State {
    fn from(status: ClaudeStatus) -> Self {
        match status {
            ClaudeStatus::Connected { .. } => Self::Connected,
            ClaudeStatus::Missing => Self::Missing,
            ClaudeStatus::Outdated => Self::Outdated,
            ClaudeStatus::SignedOut => Self::SignedOut,
            ClaudeStatus::Error => Self::Error,
        }
    }
}

impl From<CodexStatus> for State {
    fn from(status: CodexStatus) -> Self {
        match status {
            CodexStatus::Connected => Self::Connected,
            CodexStatus::Missing => Self::Missing,
            CodexStatus::SignedOut => Self::SignedOut,
            CodexStatus::Expired => Self::Expired,
            CodexStatus::Error => Self::Error,
        }
    }
}

/// The conversation a reply of the chat belongs to, and the tools it is answered with.
pub(crate) struct Reply<'a> {
    pub(crate) server: &'a Vivarium,
    pub(crate) scope: &'a Arc<Scope>,
    /// Where its place in the conversation is, for a turn that has one.
    pub(crate) follows: Option<&'a Follows>,
    /// Told when the server of the tools goes away, which ends the reply.
    pub(crate) lost: &'a CancellationToken,
}

impl Reply<'_> {
    /// The reply of a process started for this turn alone, which has a tool server of its own.
    async fn with_tools(&self, answer: impl AsyncFnOnce(&Running) -> ChatStage) -> ChatStage {
        let tools = self.server.clone().for_chat(self.scope.clone());
        let Some(running) = tools.and_then(tools::start) else {
            return ChatStage::Error;
        };
        // The tools' server going away ends the reply through the monitor.
        let gone = async {
            running.stop.cancelled().await;
            self.lost.cancel();
            std::future::pending::<ChatStage>().await
        };
        tokio::select! {
            stage = answer(&running) => stage,
            stage = gone => stage,
        }
    }
}

impl Programs {
    pub(crate) async fn state(&self, tool: Model, stop: &CancellationToken) -> State {
        match tool {
            Model::Claude => self.claude.status(stop).await.into(),
            Model::Codex => self.codex.status(stop).await.into(),
        }
    }

    /// An editorial run with the tools of `server`, which says how far it gets. `ran` takes the model that answers and
    /// `reset` when a usage limit is lifted, where the program says them.
    pub(crate) async fn monitored_run(
        &self,
        tool: Model,
        (server, turn): (&Running, &Turn),
        stop: &CancellationToken,
        mut report: impl FnMut(ReviewStage),
        heard: (&ResetAt, &Ran),
    ) -> ReviewStage {
        match tool {
            Model::Claude => {
                let run = self.claude.run(server, turn, stop, report, heard);
                record::timed("claude", "task", run).await
            }
            Model::Codex => {
                report(ReviewStage::ReadingBranch);
                let run = self.codex.run(server, turn, stop);
                record::timed("codex", "task", run).await
            }
        }
    }

    /// The reply of a turn of the chat, from the process the program keeps for the conversation when it keeps one that
    /// can answer.
    pub(crate) async fn chat_reply(
        &self,
        tool: Model,
        turn: &Turn,
        reply: Reply<'_>,
        mut report: impl FnMut(ChatOutput<'_>),
    ) -> ChatStage {
        let stop = &reply.scope.stop;
        match tool {
            Model::Claude => {
                if let Some(follows) = reply.follows {
                    let kept = self.claude.chat_live(turn, (follows, &reply), &mut report);
                    if let Some(stage) = kept.await {
                        return stage;
                    }
                    report(ChatOutput::Restart);
                }
                reply
                    .with_tools(async |server| self.claude.chat(server, turn, stop, report).await)
                    .await
            }
            Model::Codex => {
                reply
                    .with_tools(async |server| self.codex.chat(server, turn, stop, report).await)
                    .await
            }
        }
    }

    /// One turn with no tool, answered in the shape of `schema`: `None` when the program gave no usable answer, and an
    /// error when it could not be asked. `task` names the folder of the run.
    pub(super) async fn one_answer(
        &self,
        tool: Model,
        turn: &Turn,
        (schema, task): (&Value, &str),
        (stop, fault): (&CancellationToken, &mut record::Fault),
    ) -> Result<Option<Said>, (ReviewStage, EngineError)> {
        match tool {
            Model::Codex => {
                let answer = self.codex.one_turn(turn, schema, stop, fault).await;
                Ok(answer.map(|answer| Said {
                    answer,
                    model: None,
                }))
            }
            Model::Claude => {
                if self.state(tool, stop).await != State::Connected {
                    let away = EngineError::Invalid("Claude is not connected".into());
                    return Err((ReviewStage::SignedOut, away));
                }
                let said = self
                    .claude
                    .one_turn(turn, (schema, task), stop, fault)
                    .await;
                if !matches!(said, Ok(Some(_))) {
                    self.forget_connected();
                }
                said.map_err(|error| (ReviewStage::Error, error))
            }
        }
    }
}

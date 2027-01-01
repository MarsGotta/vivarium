//! What the assistants tell the windows while they work.

use crate::team::chat::{ChatUpdate, ChatWriting};
use crate::team::drafts::DraftUpdate;
use crate::team::memory::TrayOffer;
use crate::team::payload::ReviewProgress;
use crate::writing::payload::CommentCreated;

#[derive(Debug, Clone)]
pub enum TeamEvent {
    /// An assistant left a review comment on a branch.
    CommentCreated(Box<CommentCreated>),
    /// A review has changed stage.
    ReviewProgress(ReviewProgress),
    /// A conversation has received input, progress or a reply.
    ChatUpdated(Box<ChatUpdate>),
    /// The reply under way has grown.
    ChatWriting(Box<ChatWriting>),
    /// A draft generation has changed stage.
    DraftUpdated(DraftUpdate),
    /// An assistant at work has given a sign of life: whoever waits for one knows it has not gone.
    AgentHeard,
    /// Claude Code does a task the author started, because the Codex chosen for it is away.
    ClaudeStandsIn,
    /// What waits in the review tray «Por revisar» of this work changed.
    TrayChanged(String),
    /// A natural close left proposals waiting, and the author is told once.
    TrayOffered(TrayOffer),
}

/// How a run says it: it is handed the way, and does not know who listens.
pub(crate) type Tell = std::sync::Arc<dyn Fn(TeamEvent) + Send + Sync>;

//! The conversation that starts a new tree, when the author holds it on the phone. Claude never runs there: each turn is asked of
//! the Mac's editorial team, which runs its own `discuss_tree` (the desktop's, with no access to any of her files) and answers with
//! the `TreeReply`. Nothing is written on the Mac by it.
//!
//! On the phone the reply is taken into the saved conversation as the desktop's screen takes it: the fields of the Zeed she did not
//! write and the roots she will accept or discard. Her works change only when she creates the tree, through the phone's own store,
//! and the new work reaches the Mac with the next sync. A turn asked while the Mac is away waits in the queue the chat uses.

use super::{Engine, Queued, SyncError, TreeDraft, TreeReply};
use crate::error::EngineError;
use crate::hub::Session;
use crate::mac_ai::{AiCall, AiReply};

fn failed(error: impl std::fmt::Display) -> SyncError {
    SyncError::Failed(error.to_string())
}

/// The word the phone is told when the Mac could not answer a turn, and what the engine said.
fn refusal(error: &EngineError) -> AiReply {
    let reason = match error {
        EngineError::NotASpace => "noSpace",
        EngineError::Invalid(_) => "invalid",
        _ => "bad",
    };
    AiReply::Refused {
        reason: reason.to_owned(),
        detail: error.to_string(),
    }
}

impl Engine {
    /// The Mac's half: one turn of a phone's new tree, run as the desktop runs it. A turn asked again (its answer was lost) is
    /// answered again: it writes nothing, so nothing can happen twice.
    pub(super) fn phone_discuss_tree(&self, draft: TreeDraft, question: String) -> AiReply {
        let engine = self.clone();
        // The hub answers on a thread of its own runtime's pool; the turn gets a runtime of its own, as the app's command has.
        let turn = std::thread::scope(|scope| {
            scope
                .spawn(move || {
                    let runtime = tokio::runtime::Builder::new_current_thread()
                        .enable_all()
                        .build()?;
                    runtime.block_on(engine.discuss_tree(draft, question))
                })
                .join()
        });
        let reply = match turn {
            Ok(Ok(reply)) => reply,
            Ok(Err(error)) => return refusal(&error),
            Err(_) => return AiReply::refused("bad"),
        };
        match serde_json::to_value(&reply) {
            Ok(reply) => AiReply::Tree { reply },
            Err(error) => AiReply::Refused {
                reason: "bad".to_owned(),
                detail: error.to_string(),
            },
        }
    }

    /// Asks the Mac one queued request. A turn of a new tree carries its conversation as it is saved now (with the replies of the
    /// turns asked before it), never as it was when she asked; the Mac's reply is taken into the saved conversation, and the queue is
    /// told the turn started there. A turn whose conversation is gone (created or discarded since) has nothing to ask and leaves.
    pub(super) async fn send_one(
        &self,
        session: &mut Session,
        item: &Queued,
    ) -> Result<AiReply, SyncError> {
        let AiCall::DiscussTree {
            id,
            draft,
            question,
        } = &item.call
        else {
            return Ok(session.ai(item.call.clone()).await?);
        };
        let Some(saved) = self.saved_tree_draft(&draft.id) else {
            self.ai_dequeue(&item.id, false).map_err(failed)?;
            return Ok(AiReply::refused("gone"));
        };
        let call = AiCall::DiscussTree {
            id: id.clone(),
            draft: Box::new(saved),
            question: question.clone(),
        };
        match session.ai(call).await? {
            AiReply::Tree { reply } => {
                self.take_tree_turn(&draft.id, question, reply)
                    .map_err(failed)?;
                Ok(AiReply::Started {
                    conversation_id: draft.id.clone(),
                    repeated: false,
                })
            }
            other => Ok(other),
        }
    }

    /// Takes the Mac's reply to a turn into the saved conversation. The reply is the Mac's word: it is read as a `TreeReply`, its
    /// roots are kept only when the kit knows their type, and nothing of it reaches her works.
    fn take_tree_turn(
        &self,
        draft_id: &str,
        question: &str,
        reply: serde_json::Value,
    ) -> Result<(), EngineError> {
        let reply: TreeReply = serde_json::from_value(reply)
            .map_err(|error| EngineError::Invalid(error.to_string()))?;
        self.take_tree_reply(draft_id, question, reply)
    }

    /// Drops what still waits for the Mac in the conversation `draft_id`: she created the tree or discarded the conversation, and
    /// no reply has anywhere to go.
    ///
    /// # Errors
    /// When the queue cannot be read or written.
    pub fn drop_tree_turns(&self, draft_id: &str) -> Result<(), EngineError> {
        for item in self.ai_queue()? {
            if matches!(&item.call, AiCall::DiscussTree { draft, .. } if draft.id == draft_id) {
                self.ai_dequeue(&item.id, false)?;
            }
        }
        Ok(())
    }
}

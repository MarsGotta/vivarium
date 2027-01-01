//! What a paired phone does with the conversations of its Mac: reading them, stopping a reply, and its name, whether it stands on
//! top, deleting it and taking that back. Each change is carried out by the function the Mac's own list calls, once the work is
//! served as for any phone's write, and is answered with the conversations as they then stand.

use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::phone::host::ai::{AiCall, AiReply};

impl Engine {
    /// Answers the requests about conversations.
    pub(crate) fn serve_talk(&self, call: AiCall) -> AiReply {
        match call {
            AiCall::Conversations { work_id } => self.phone_conversations(&work_id),
            AiCall::Conversation {
                work_id,
                conversation_id,
            } => self.phone_conversation(&work_id, &conversation_id),
            AiCall::Stop {
                work_id,
                conversation_id,
            } => self.phone_stop(&work_id, &conversation_id),
            AiCall::ChangeConversation {
                work_id,
                conversation_id,
                change,
            } => self.on_talks(&work_id, || {
                self.change_conversation(&work_id, &conversation_id, change)
                    .map(drop)
            }),
            AiCall::DeleteConversation {
                work_id,
                conversation_id,
            } => self.phone_delete_talk(&work_id, &conversation_id),
            AiCall::RestoreConversation {
                work_id,
                conversation_id,
            } => self.on_talks(&work_id, || {
                self.restore_conversation(&work_id, &conversation_id)
            }),
            _ => AiReply::refused("bad"),
        }
    }

    /// One that is being answered stays, and the phone is told so by its own word, to say what the Mac says.
    fn phone_delete_talk(&self, work_id: &str, conversation_id: &str) -> AiReply {
        if self.answering(work_id).as_deref() == Some(conversation_id) {
            return AiReply::refused("replying");
        }
        self.on_talks(work_id, || {
            self.delete_conversation(work_id, conversation_id)
        })
    }

    fn on_talks(&self, work_id: &str, change: impl FnOnce() -> Result<(), EngineError>) -> AiReply {
        if let Err(reply) = self.serving(work_id, None, false) {
            return reply;
        }
        match change() {
            Ok(()) => self.phone_conversations(work_id),
            Err(error) => self.refusal_here(&error, work_id, None),
        }
    }
}

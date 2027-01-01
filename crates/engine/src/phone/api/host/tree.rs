//! A turn of the conversation that starts a new tree, asked by a phone: the Mac takes the desktop's own turn (with no
//! access to any of her files) and answers with the `TreeReply`. Nothing is written on the Mac by it.

use crate::engine::Engine;
use crate::phone::ai::refusal;
use crate::phone::host::ai::AiReply;
use crate::team::assistants::OneTurn;
use crate::tree::draft::TreeDraft;

impl Engine {
    /// The Mac's half: one turn of a phone's new tree, run as the desktop runs it. A turn asked again (its answer was lost) is
    /// answered again: it writes nothing, so nothing can happen twice.
    pub(crate) fn phone_discuss_tree(&self, draft: TreeDraft, question: String) -> AiReply {
        let engine = self.clone();
        // The hub answers on a thread of its own runtime's pool; the turn gets a runtime of its own, as the app's command has.
        let turn = std::thread::scope(|scope| {
            scope
                .spawn(move || {
                    let runtime = tokio::runtime::Builder::new_current_thread()
                        .enable_all()
                        .build()?;
                    runtime.block_on(engine.tree_turn(draft, question, OneTurn::PhoneTreeReply))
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
}

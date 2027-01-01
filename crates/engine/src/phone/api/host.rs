//! What the Mac answers a paired phone: each step of a conversation is read with that conversation's own messages and taken to
//! the engine's calls, and the channel only carries it.

pub(crate) mod ai;
pub(crate) mod bring_in;
pub(crate) mod close;
pub(crate) mod entries;
pub(crate) mod notes;
pub(crate) mod readings;
pub(crate) mod records;
pub(crate) mod second_reading;
pub(crate) mod settings;
pub(crate) mod talks;
pub(crate) mod trash;
pub(crate) mod tree;
pub(crate) mod tree_record;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::value::{RawValue, to_raw_value};

use crate::base::trouble_log::{Level, Line, note};
use crate::engine::Engine;
use crate::phone::host::ai::{AiContext, AiReply};
use crate::phone::host::{ai as team, bring_in as bringing};
use crate::phone::link::{Caller, Host};
use crate::phone::rounds::{self, Reply, SyncContext};

impl Host for Engine {
    fn space(&self) -> Option<String> {
        self.space_id()
    }

    fn answer(&self, caller: &Caller<'_>, channel: &str, call: &str) -> Option<Box<RawValue>> {
        let of_the_team = || AiContext {
            folder: caller.folder,
            device: caller.device,
            space: caller.space,
        };
        match channel {
            rounds::CHANNEL => heard(call, |call| {
                let context = SyncContext {
                    inbox: &caller.folder.join("inbox"),
                    noted: caller.noted,
                    device: caller.device,
                    space: caller.space,
                };
                let reply = self.serve_sync(&context, call);
                if let Reply::Refused { reason } = &reply {
                    note_refused("sync-refused", reason);
                }
                reply
            }),
            team::CHANNEL => heard(call, |call| {
                let reply = self.serve_phone_ai(&of_the_team(), call);
                if let AiReply::Refused { reason, .. } = &reply {
                    note_refused("ai-refused", reason);
                }
                reply
            }),
            bringing::CHANNEL => {
                heard(call, |call| self.serve_phone_bring_in(&of_the_team(), call))
            }
            _ => None,
        }
    }
}

/// Reads a step as the messages of one conversation and writes what `answer` says of it; none for a request it does not know.
fn heard<Call: DeserializeOwned, Reply: Serialize>(
    call: &str,
    answer: impl FnOnce(Call) -> Reply,
) -> Option<Box<RawValue>> {
    let reply = answer(serde_json::from_str(call).ok()?);
    to_raw_value(&reply).ok()
}

/// A paired device was told no, with the word it was told.
fn note_refused(what: &'static str, reason: &str) {
    note(Level::Warn, Line::new("device", what).code(reason));
}

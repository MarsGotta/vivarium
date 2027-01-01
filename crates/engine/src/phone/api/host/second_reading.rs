//! The second reading of a part, asked from a paired phone: the Mac runs the desktop's own reading over its copy of the part, and
//! tells the phone what it offers and how it goes. What it finds are comments, which reach the phone with its next sync.

use serde_json::Value;

use crate::base::assistants::Connected;
use crate::engine::Engine;
use crate::phone::ai::{guard, refusal, remember, seen};
use crate::phone::host::ai::{AiContext, AiReply, SecondReadingAsk};
use crate::team::review::SecondReadingRequest;

impl Engine {
    pub(crate) fn phone_second_reading(
        &self,
        context: &AiContext<'_>,
        id: &str,
        work_id: &str,
        connected: Connected,
        ask: SecondReadingAsk,
    ) -> AiReply {
        match ask {
            SecondReadingAsk::Read { branch_id } => {
                self.second_here(work_id, &branch_id, connected)
            }
            SecondReadingAsk::Start { branch_id, request } => {
                self.phone_start_second(context, id, (work_id, &branch_id), connected, request)
            }
            SecondReadingAsk::Stop { branch_id } => {
                let under_way = self.second_reading_run(work_id, &branch_id);
                if under_way.is_ok_and(|run| run.is_some_and(|run| run.ended.is_none())) {
                    self.cancel_review();
                }
                self.second_here(work_id, &branch_id, connected)
            }
            SecondReadingAsk::Setting { enabled } => {
                match self.second_reading_setting(enabled, connected) {
                    Ok(enabled) => AiReply::SecondReading {
                        enabled,
                        offer: Value::Null,
                        run: Value::Null,
                    },
                    Err(error) => refusal(&error),
                }
            }
        }
    }

    fn second_here(&self, work_id: &str, branch_id: &str, connected: Connected) -> AiReply {
        let offer = match self.second_reading_state(work_id, branch_id, connected) {
            Ok(offer) => offer,
            Err(error) => return refusal(&error),
        };
        match self.second_reading_run(work_id, branch_id) {
            Ok(run) => AiReply::SecondReading {
                enabled: offer.enabled,
                offer: serde_json::to_value(offer).unwrap_or_default(),
                run: serde_json::to_value(run).unwrap_or_default(),
            },
            Err(error) => refusal(&error),
        }
    }

    fn phone_start_second(
        &self,
        context: &AiContext<'_>,
        id: &str,
        (work_id, branch_id): (&str, &str),
        connected: Connected,
        request: SecondReadingRequest,
    ) -> AiReply {
        let _starting = guard(&self.phone_ai.starting);
        if seen(context.folder, id).is_some() {
            return self.second_here(work_id, branch_id, connected);
        }
        if let Err(reply) = self.serving(work_id, Some(branch_id), true) {
            return reply;
        }
        match self.start_second_reading(work_id, branch_id, request, connected) {
            Ok(_) => {
                remember(context.folder, id, "secondReading");
                self.second_here(work_id, branch_id, connected)
            }
            Err(error) => self.refusal_here(&error, work_id, Some(branch_id)),
        }
    }
}

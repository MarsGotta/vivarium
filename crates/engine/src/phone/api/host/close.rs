//! «Cerrar ciclo» from a paired phone. What the Mac's team prepared for a close waits in the Mac's `.vivarium/close/`, which no sync
//! carries, so every step answers with the close as the Mac holds it, each proposal with the exact text it would write. The Mac's
//! engine prepares, decides and finishes with the desktop's own functions, once for each request; what a decision writes and the
//! version «Terminar» keeps reach the phone by the next sync.

use crate::base::locks::lock;
use crate::engine::Engine;
use crate::phone::ai::{guard, json, refusal, remember, seen};
use crate::phone::host::ai::{AiContext, AiReply, CloseStep};
use crate::team::api::room::Lane;
use crate::team::payload::CloseDecision;
use crate::team::runs::MonitoredRun;

/// A close among the runs the Mac follows for phones.
fn key_of(work_id: &str, branch: &str) -> String {
    format!("close\n{work_id}\n{branch}")
}

impl Engine {
    /// Answers one step of the close of a part, given as its work and its id.
    pub(crate) fn phone_close(
        &self,
        context: &AiContext<'_>,
        id: &str,
        part: (&str, &str),
        step: CloseStep,
    ) -> AiReply {
        let done = if matches!(step, CloseStep::Read) {
            Ok(())
        } else {
            self.close_once(context, id, part, step)
        };
        match done {
            Ok(()) => self.close_reply(part),
            Err(reply) => reply,
        }
    }

    /// Carries out a step that changes something. One whose answer was lost comes again with its id and is not carried out twice.
    fn close_once(
        &self,
        context: &AiContext<'_>,
        id: &str,
        part: (&str, &str),
        step: CloseStep,
    ) -> Result<(), AiReply> {
        if id.is_empty() {
            return Err(AiReply::refused("invalid"));
        }
        let _starting = guard(&self.phone_ai.starting);
        if seen(context.folder, id).is_some() {
            return Ok(());
        }
        match step {
            CloseStep::Read => {}
            CloseStep::Prepare => self.phone_prepare_close(part)?,
            CloseStep::Decide {
                proposal_id,
                choice,
            } => self.phone_decide_close(part, &proposal_id, choice)?,
            CloseStep::Finish => self.phone_finish_close(part)?,
        }
        remember(context.folder, id, "close");
        Ok(())
    }

    /// Starts the desktop's own preparation of the close and answers at once: the run goes on, and `Read` says how it stands.
    fn phone_prepare_close(&self, (work_id, branch): (&str, &str)) -> Result<(), AiReply> {
        self.serving(work_id, Some(branch), true)?;
        match self.start_close(work_id, branch) {
            Ok(Some(receive)) => self.follow_run(&key_of(work_id, branch), receive),
            // It was prepared already.
            Ok(None) => {}
            Err(error) => return Err(self.refusal_here(&error, work_id, Some(branch))),
        }
        Ok(())
    }

    fn phone_decide_close(
        &self,
        (work_id, branch): (&str, &str),
        id: &str,
        choice: CloseDecision,
    ) -> Result<(), AiReply> {
        self.close_may_write(work_id, branch)?;
        self.decide_close((work_id, branch), id, choice, true)
            .map_err(|error| refusal(&error))
    }

    fn phone_finish_close(&self, (work_id, branch): (&str, &str)) -> Result<(), AiReply> {
        self.close_may_write(work_id, branch)?;
        self.finish_cycle_close(work_id, branch)
            .map_err(|error| refusal(&error))
    }

    /// The close opens nothing on the Mac, and writes in the part itself only when the desktop does not have it open with something
    /// still to take in or to decide.
    fn close_may_write(&self, work_id: &str, branch: &str) -> Result<(), AiReply> {
        if self.what_is_open(work_id, Some(branch)).desktops {
            self.desktop_took_it_in()?;
        }
        Ok(())
    }

    fn close_reply(&self, (work_id, branch): (&str, &str)) -> AiReply {
        let close = match self.cycle_close(work_id, branch) {
            Ok(close) => close,
            Err(error) => return refusal(&error),
        };
        let run = self.phone_ai.attributions.now(&key_of(work_id, branch));
        // The desktop may be preparing it itself.
        let running = run.running || {
            let server = lock(&self.server);
            server.work_id.as_deref() == Some(work_id)
                && server
                    .runs
                    .of(&Lane::Close)
                    .is_some_and(MonitoredRun::active)
        };
        let stage = match run.stage.map(|stage| json(&stage)).transpose() {
            Ok(stage) => stage,
            Err(reply) => return reply,
        };
        match json(&close) {
            Ok(close) => AiReply::Close {
                running,
                stage,
                close,
            },
            Err(reply) => reply,
        }
    }
}

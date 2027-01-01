//! The editorial runs that nobody talks with: how one is watched and stopped, the errand it is sent on and
//! the queue of the preference runs.

mod errand;
mod lessons;
mod monitored;
mod queue;

#[cfg(test)]
pub(crate) use errand::serving;
pub(crate) use errand::{Ending, Errand, Launch, Sent, start as start_errand};
pub(crate) use lessons::{Preference, Scope as LessonsScope, Writer as LessonsWriter};
#[cfg(test)]
pub(crate) use lessons::{checking as lessons_checking, corrections_prompt, prompt};
pub(crate) use monitored::{
    MonitoredRun, first_look, held, spawn, unchanged, wait_for_a_run_to_end,
};
pub(crate) use queue::{
    LOOK_AGAIN, Lessons, Proposing, Queue, Running, asked_of, missing, rule_item,
};

//! Closing a part: what is looked at with no model, the run that proposes and the record of what she decides.

mod audit;
mod record;
mod run;

pub(crate) use audit::{Group, Rejection, audit as audit_memories, rejections};
pub use record::{ChatRootProposal, CloseRootProposal, RootProposals};
pub(crate) use record::{NewRoot, Place, Record, declarations};
#[cfg(test)]
pub(crate) use run::prompt;
pub(crate) use run::{
    Change as CloseChange, Completion, DecisionWriter, DiscoveryProposal, DiscoveryWriter,
    FunctionProposal, FunctionWriter, PlanProposal, PlanWriter, PracticeProposal, PracticeWriter,
    Scope as CloseScope, Toward, VoiceProposal, VoiceReader, VoiceWriter, Withdrawal, Withdrawer,
    Writer as CloseWriter, asked,
};

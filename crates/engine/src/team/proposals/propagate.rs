//! An editorial run that looks at the places still telling a version the author replaced and proposes,
//! for each one, the change that tells the new version. It reads the work and queues proposals; the
//! author decides each one, and nothing is written until they do.

use crate::base::error::EngineError;
use crate::team::closing::{self, CloseWriter as Writer, VoiceReader, VoiceWriter, Withdrawer};

/// What a propagation is given: the decision, the places to look at and how to keep what is proposed.
pub(crate) struct Given {
    /// The decision's root id.
    pub(crate) decision: String,
    /// The branches the run may read besides the decision.
    pub(crate) readable: Vec<String>,
    pub(crate) write: Writer,
    pub(crate) voice: VoiceWriter,
    pub(crate) read_voice: VoiceReader,
    pub(crate) withdraw: Withdrawer,
}

/// What its tools work on: a close's, over the decision instead of a part, which records nothing else a close does.
pub(crate) fn scope(
    Given {
        decision,
        readable,
        write,
        voice,
        read_voice,
        withdraw,
    }: Given,
) -> closing::CloseScope {
    closing::CloseScope {
        branch: decision,
        write,
        voice,
        read_voice,
        plan: None,
        practice: None,
        decision: Box::new(|_, _| {
            Err(EngineError::Invalid(
                "a propagation records no decision".to_owned(),
            ))
        }),
        function: Box::new(|_, _| {
            Err(EngineError::Invalid(
                "a propagation records no character function".to_owned(),
            ))
        }),
        discovery: Box::new(|_, _| {
            Err(EngineError::Invalid(
                "a propagation records nothing that is found out".to_owned(),
            ))
        }),
        withdraw,
        readable,
    }
}

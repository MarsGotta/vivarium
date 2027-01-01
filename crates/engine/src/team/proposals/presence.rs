//! An editorial run that reads some scenes and proposes who is present in them when no name says so
//! (a character only a pronoun refers to). It runs on the fast model of its task. Its only mutation
//! tool queues each proposal, with the quote that supports it, for the author to accept or dismiss.

use schemars::JsonSchema;
use serde::Deserialize;

use crate::base::error::EngineError;

#[cfg(test)]
use crate::team::runs;

#[cfg(test)]
use crate::team::tools::Vivarium;

#[cfg(test)]
use crate::team::runs::Errand;

/// What `propose_presence` takes: one character in one scene, and the words of the scene that show it.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct Presence {
    /// The part's branch identifier, as list_scenes gives it.
    pub(crate) branch: String,
    /// The scene's place in the part, from 0, as list_scenes gives it.
    pub(crate) scene: u32,
    /// The character's root id, as list_roots gives it.
    pub(crate) root: String,
    /// An exact quote from that scene's saved text that shows the character is there (for example
    /// «ella le sujetó la mano»). A quote that is not in the scene is refused.
    pub(crate) evidence: String,
}

/// What a proposal came to: kept for the author, or dropped because the names already say it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Outcome {
    Queued,
    Covered,
    Dismissed,
}

pub(crate) type Writer = Box<dyn Fn(Presence) -> Result<Outcome, EngineError> + Send + Sync>;

pub(crate) struct Scope {
    /// The parts the run may read.
    pub(crate) branches: Vec<String>,
    /// What the run is asked, written by the engine with the scenes and the characters in it.
    pub(crate) prompt: String,
    pub(crate) write: Writer,
}

/// The server as a presence check sees it, for the tests of what the check may read and propose.
#[cfg(test)]
pub(crate) fn checking(
    vivarium: Vivarium,
    branches: Vec<String>,
    write: Writer,
) -> Option<Vivarium> {
    let prompt = String::new();
    let scope = Scope {
        branches,
        prompt,
        write,
    };
    runs::serving(vivarium, Errand::Presence(scope))
}

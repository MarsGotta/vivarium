//! What the memory panel shows of the layer.

use serde::Serialize;
use ts_rs::TS;

use crate::team::memory::assemble::{AgentNotice, Piece, SentContext};
use crate::team::memory::entries::MemoryEntry;

/// The fixed layer as the next turn would send it, the author's memories and the last turn's context.
#[derive(Clone, Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AgentContext {
    /// Identity, author, work, the two memory indexes and the skills, each with its size against its cap.
    pub pieces: Vec<Piece>,
    /// What was wrong with a file of the layer, if anything, said calmly in the panel.
    pub notices: Vec<AgentNotice>,
    pub memories: Vec<MemoryEntry>,
    /// What the last turn of the latest conversation sent, with the text of «dónde estás».
    pub last: Option<SentContext>,
}

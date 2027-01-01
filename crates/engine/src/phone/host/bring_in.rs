//! What a paired phone asks of its Mac to bring a folder in, and what the Mac answers. The bringing in runs on the Mac: its
//! proposal needs the AI, and its record and the version from before live there. The phone copies the folder into its own space,
//! a sync carries it to the Mac, and then each step the desktop's bring-in screens call rides the hub's channel as one request:
//! the view, the decisions on groups, files and conflicts, the corrections, the kind, the day published, the title, the
//! proposal, applying and undoing. The Mac's engine does each one; the phone only draws the `Migration` the Mac sends, and the
//! result of applying reaches it by a sync. One implementation: the phone never converts a file itself.

use std::time::Duration;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::bring_in::migration::{
    BibleKind, ConflictChoice, FileDecision, GroupDecision, GroupKind,
};
use crate::phone::link::{ClientError, Session};

/// What the phone asks. Each step names the folder by its name inside the author space, which the Mac's engine resolves.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum BringInCall {
    /// The folders of the Mac's space that can be brought in, and those whose bringing in was cut off (`MigrationOffer[]`).
    Offers,
    /// Everything the bring-in screens draw of one folder (`Migration`), and how the request for its proposal stands.
    View {
        /// The folder.
        folder: String,
    },
    /// Asks the Mac's AI for the proposal by groups. `id` is the phone's own id for this request: the Mac starts one run for it.
    Propose {
        /// The phone's id for this request.
        id: String,
        /// The folder.
        folder: String,
    },
    /// Accepts or discards a group of the proposal.
    Group {
        /// The folder.
        folder: String,
        /// The group.
        kind: GroupKind,
        /// What she decided.
        decision: GroupDecision,
    },
    /// What happens to a file that cannot be read; none takes the decision back.
    File {
        /// The folder.
        folder: String,
        /// The file, relative to the folder.
        path: String,
        /// What she decided.
        decision: Option<FileDecision>,
    },
    /// What happens to a file that is already in the tree; none takes the decision back.
    Conflict {
        /// The folder.
        folder: String,
        /// The file, relative to the folder.
        path: String,
        /// What she chose.
        choice: Option<ConflictChoice>,
    },
    /// The file in the way and what the conversion would make in its place (`ConflictTexts`). Nothing is written.
    ConflictTexts {
        /// The folder.
        folder: String,
        /// The file, relative to the folder.
        path: String,
    },
    /// Corrects the name of an item of the proposal, and the label of a relationship.
    Correct {
        /// The folder.
        folder: String,
        /// The item.
        id: String,
        /// Its name.
        name: String,
        /// The label of a relationship.
        label: Option<String>,
    },
    /// What a file of the bible, a section of a cast or a type of graph notes becomes.
    Kind {
        /// The folder.
        folder: String,
        /// The item.
        id: String,
        /// What it becomes.
        kind: BibleKind,
    },
    /// The day a branch was published, as the desktop sends it: an empty day says it is a draft, and none takes the word back.
    Published {
        /// The folder.
        folder: String,
        /// The branch.
        id: String,
        /// The day, `AAAA-MM-DD`.
        day: Option<String>,
    },
    /// Names the work; an empty name takes the choice back.
    Title {
        /// The folder.
        folder: String,
        /// The title.
        title: String,
    },
    /// Starts the conversion, or takes it up where it stopped.
    Apply {
        /// The folder.
        folder: String,
    },
    /// Goes back to the version from before.
    Undo {
        /// The folder.
        folder: String,
    },
}

impl BringInCall {
    /// The phone's id of a request that starts a run, which the Mac remembers.
    #[must_use]
    pub fn request_id(&self) -> Option<&str> {
        match self {
            Self::Propose { id, .. } => Some(id),
            _ => None,
        }
    }
}

/// How the request for a folder's proposal stands on the Mac.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Asking {
    /// The AI is reading the folder now.
    pub running: bool,
    /// How the last run ended, as the desktop's `ReviewStage` words it (`done`, `missing`, `signedOut`…), when one did.
    pub ended: Option<String>,
}

/// What the Mac answers. Each payload is the desktop's own JSON for it, typed in `ui/src/engine/bindings.ts`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum BringInReply {
    /// The `MigrationOffer[]` of the Mac's space.
    Offers {
        /// The offers.
        #[ts(type = "Array<MigrationOffer>")]
        offers: serde_json::Value,
    },
    /// The folder as the Mac's engine sees it now (`Migration`), after the step that was asked, and how its proposal stands.
    View {
        /// The `Migration`.
        #[ts(type = "Migration")]
        migration: serde_json::Value,
        /// How the request for its proposal stands.
        asking: Asking,
    },
    /// The proposal is being asked, or the Mac had this request already and started nothing new.
    Started {
        /// Nothing new was started.
        repeated: bool,
    },
    /// The `ConflictTexts` of a file in the way.
    Texts {
        /// The two texts.
        #[ts(type = "ConflictTexts")]
        texts: serde_json::Value,
    },
    /// The conversion started, or the `MigrationProblem` that stops it.
    Applied {
        /// Why it could not go on, as the desktop words it.
        #[ts(type = "MigrationProblem | null")]
        problem: Option<serde_json::Value>,
    },
    /// The folder is back as it was, but for the files she edited after the conversion, which stay as they are.
    Undone {
        /// The files that stayed.
        kept: Vec<String>,
    },
    /// The Mac does not do it: `noSpace`, `busy`, `notFound`, `invalid` or `bad`.
    Refused {
        /// The reason, a word.
        reason: String,
        /// What the engine said, for a log and never for the author's eyes.
        detail: String,
    },
}

impl BringInReply {
    /// A refusal with its reason.
    #[must_use]
    pub fn refused(reason: &str) -> Self {
        Self::Refused {
            reason: reason.to_owned(),
            detail: String::new(),
        }
    }
}

/// The name the steps of bringing a folder in go by on the channel.
pub(crate) const CHANNEL: &str = "bringIn";

/// How long the Mac gets to answer a step of bringing a folder in: applying saves the version from before first.
const ANSWER: Duration = Duration::from_secs(120);

impl Session {
    /// Asks the Mac one step of bringing a folder in.
    ///
    /// # Errors
    /// When the connection breaks, or the Mac does not know the request.
    pub async fn bring_in(&mut self, call: BringInCall) -> Result<BringInReply, ClientError> {
        self.say(CHANNEL, &call, ANSWER).await
    }
}

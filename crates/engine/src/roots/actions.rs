//! What the author can do to a root beyond editing it: relate it, retire it, give it a type,
//! decide what the AI proposed for it, and see what it knows.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::roots::payload::RootView;

/// Why a root's header cannot be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum RootFault {
    /// The header reads but names no type: the author can choose one.
    MissingType,
    /// The header does not read: only the author's editor can fix it.
    Unreadable,
}

impl From<vivarium_core::HeaderFault> for RootFault {
    fn from(fault: vivarium_core::HeaderFault) -> Self {
        match fault {
            vivarium_core::HeaderFault::MissingType => Self::MissingType,
            vivarium_core::HeaderFault::Unreadable => Self::Unreadable,
        }
    }
}

/// The root a new relation made, or the one the pair already had.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NewRelation {
    /// The relationship root, open.
    pub view: RootView,
    /// Whether the pair already had this relationship, so nothing was written.
    pub existing: bool,
}

/// One field of a new root the AI filled in.
#[derive(Debug, Clone, Serialize, Deserialize, TS, schemars::JsonSchema)]
pub struct FilledField {
    /// The kit's key for the field.
    pub key: String,
    /// The text the AI proposes for it.
    pub value: String,
}

/// What the AI proposes for a root the author is creating. Nothing of it is written.
#[derive(Debug, Clone, Serialize, Deserialize, TS, schemars::JsonSchema)]
pub struct RootFill {
    /// Values for the type's text fields.
    pub fields: Vec<FilledField>,
    /// A short text for the root's body, in the author's language.
    pub prose: String,
}

pub(crate) fn declarations(config: &ts_rs::Config) -> [String; 4] {
    [
        RootFault::decl(config),
        NewRelation::decl(config),
        FilledField::decl(config),
        RootFill::decl(config),
    ]
}

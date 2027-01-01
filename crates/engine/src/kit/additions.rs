//! How a kit keeps what the author adds to a root from the text.

use serde::Deserialize;
use vivarium_core::Kit;

use crate::kit::file_of;

/// How the kit keeps what the author adds to a root from the text, and what «Quién sabe qué» is read from.
#[derive(Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct AdditionsConfig {
    /// The word after a footnote of something that comes from a part that is not published.
    pub(crate) draft_note: String,
    /// The words after a footnote of something the AI proposed and the author accepted.
    pub(crate) ai_note: String,
    /// The heading the quotations are kept under.
    pub(crate) quotes_heading: String,
    /// What the offer to note that someone learns a thing is called, for a type that keeps who knows it.
    pub(crate) learns_label: String,
    /// What the offer to note a scene of the two is called, for a type that relates two roots.
    pub(crate) together_label: String,
    /// The types whose roots can know things: the columns of who knows what.
    pub(crate) knower_types: Vec<String>,
    /// The fields that hold one value: keeping another asks which one stays.
    pub(crate) single_fields: Vec<String>,
}

/// How the kit words the facts a part establishes, when it keeps any.
pub(crate) fn additions(kit: &Kit) -> AdditionsConfig {
    file_of(kit)
        .map(|file| file.additions.clone())
        .unwrap_or_default()
}

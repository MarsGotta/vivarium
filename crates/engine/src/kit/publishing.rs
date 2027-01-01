//! How a work of a kit is released, and how the facts a part establishes are worded.

use std::path::Path;

use serde::Deserialize;
use vivarium_core::{GoesOut, Kit};

use crate::kit::file_of;
use crate::kit::files::KitFiles;

/// How the publish dialog words the facts a part establishes, as the kit writes them.
#[derive(Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PublishFacts {
    /// A root known by someone since the part; `{who}` and `{what}` are the two roots' names.
    pub(crate) known_by: String,
    /// A root that names the part as its source; `{name}` is the root's name.
    pub(crate) sourced: String,
    /// Someone who suspects a root since the part; `{who}` and `{what}` as in `known_by`.
    #[serde(default)]
    pub(crate) suspects: String,
}

pub(crate) fn publish_facts(kit: &Kit) -> Option<PublishFacts> {
    file_of(kit)?.publish_facts.clone()
}

/// Whether the work comes out in installments: [`KitFiles::installments`].
pub(crate) fn installments(kit: &Kit, work: &Path) -> bool {
    KitFiles::new(work).installments(kit)
}

/// How a work is released: what its species says, which today is its kit and its form.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Release {
    /// It comes out in installments, each published on its own; else together, each text approved.
    pub(crate) installments: bool,
    /// What goes out, block by block.
    pub(crate) goes_out: GoesOut,
}

/// What decides how the work at `work`, of the kit `kit`, is released.
pub(crate) fn release_of(kit: &Kit, work: &Path) -> Release {
    release_in(kit, &KitFiles::new(work))
}

/// [`release_of`] for who reads other things of the same files.
pub(crate) fn release_in(kit: &Kit, files: &KitFiles) -> Release {
    let Some(file) = file_of(kit) else {
        return Release::default();
    };
    let goes_out = if file.text_only {
        GoesOut::Text
    } else {
        GoesOut::All
    };
    // What the work itself says of it, when it says it.
    let chosen = files.species_word("x-vivarium-goes-out");
    Release {
        installments: files.installments(kit),
        goes_out: chosen.map_or(goes_out, |word| match word.as_str() {
            "text" => GoesOut::Text,
            _ => GoesOut::All,
        }),
    }
}

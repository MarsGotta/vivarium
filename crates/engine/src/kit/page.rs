//! How a kit writes a page: its scenes, the blocks it inserts and its dialogue.

use std::path::Path;

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::Kit;

use crate::kit::file_of;
use crate::kit::files::KitFiles;
use crate::kit::payload::InsertWords;

/// How the kit writes scenes: the scene break it gives a part and the kinds of scene it names.
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ScenesConfig {
    /// The line that breaks a scene, as the kit's writing writes it.
    #[serde(rename = "break")]
    pub(crate) break_line: String,
    /// The kinds of scene the author can say a scene is.
    #[serde(default)]
    pub(crate) kinds: Vec<SceneKind>,
    /// How scenes say where they sit in time.
    #[serde(default)]
    pub(crate) timeline: SceneTimeline,
    /// How the kit's writing marks dialogue.
    #[serde(default)]
    pub(crate) dialogue: SceneDialogue,
}

impl Default for ScenesConfig {
    fn default() -> Self {
        Self {
            break_line: "* * *".to_owned(),
            kinds: Vec::new(),
            timeline: SceneTimeline::default(),
            dialogue: SceneDialogue::default(),
        }
    }
}

/// What the kit says about the time of scenes: the level that covers a span of days, where the work
/// and the episode say it, and the phrases that announce a scene comes after or looks back.
#[derive(Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct SceneTimeline {
    /// The key of the work's index that says how many days one such level covers.
    pub(crate) span_days_key: String,
    /// The key of the span level's file that says where it starts.
    pub(crate) starts_key: String,
    pub(crate) after_cues: Vec<String>,
    pub(crate) before_cues: Vec<String>,
    pub(crate) retrospective_kinds: Vec<String>,
    pub(crate) cue_chars: usize,
}

/// The dashes, speech verbs and addressee words of the kit's dialogue.
#[derive(Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct SceneDialogue {
    pub(crate) dashes: Vec<String>,
    pub(crate) speech_verbs: Vec<String>,
    pub(crate) addressee: Vec<String>,
}

/// The scene break and the scene kinds of a kit; a kit that says nothing uses `* * *` and no kinds.
pub(crate) fn scenes(kit: &Kit) -> ScenesConfig {
    file_of(kit)
        .and_then(|file| file.scenes.clone())
        .unwrap_or_default()
}

/// What the menu that inserts a block says in a branch, when the kit says it.
fn insert_words(kit: &Kit) -> Option<InsertWords> {
    file_of(kit)?.insert.clone()
}

/// The same, with what the work itself says a hyphen does.
pub(crate) fn work_insert_words(kit: &Kit, files: &KitFiles) -> Option<InsertWords> {
    let mut words = insert_words(kit)?;
    if let Some(dash) = files.species_word("x-vivarium-dash") {
        words.dash = dash == "dialogue";
    }
    Some(words)
}

/// Whether the work writes dialogue, a hyphen being its dash: what is told about dialogue is told only then.
pub(crate) fn talks(kit: &Kit, work: &Path) -> bool {
    work_insert_words(kit, &KitFiles::new(work)).is_none_or(|words| words.dash)
}

/// One kind of scene the kit names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SceneKind {
    /// What the marker stores.
    pub id: String,
    /// What the author reads.
    pub label: String,
}

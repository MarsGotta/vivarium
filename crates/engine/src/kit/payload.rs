//! What the interface is told of this domain: the types it receives and sends.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::kit::CommentLabel;

/// The gender of a type's noun.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Gender {
    /// «episodio».
    Masculine,
    /// «parte».
    Feminine,
}

/// What a type's number counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum NumberingMode {
    /// No number: its nodes are known by their title.
    None,
    /// The position among the siblings of the same type.
    Siblings,
    /// The count of nodes of the type before it, in the whole work.
    Work,
}

/// How a type writes its number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum NumeralStyle {
    /// «Capítulo 5».
    Arabic,
    /// «Parte (II)».
    RomanParenthesized,
}

/// A type a node may have, with the words the author sees and what the app does with its nodes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TypeInfo {
    /// The identifier written in `x-vivarium-level`.
    pub id: String,
    /// The capitalized name that starts a label.
    pub label: String,
    /// The singular noun, lower case.
    pub noun: String,
    /// The plural noun, lower case.
    pub plural: String,
    /// The noun's gender.
    pub gender: Gender,
    /// What its number counts.
    pub numbering: NumberingMode,
    /// How its number is written.
    pub numerals: NumeralStyle,
    /// Whether its nodes are published.
    pub publishable: bool,
    /// Whether its nodes hold the plan of what they contain.
    pub holds_plan: bool,
    /// Whether its nodes mark a span of days of the story.
    pub spans_days: bool,
    /// Whether its nodes are the columns of metrics, mentions and relation counts.
    pub groups: bool,
    /// Whether its nodes hold scenes.
    pub has_scenes: bool,
    /// Whether its nodes are verse: a line break is a line of the poem.
    pub verse: bool,
    /// The types suggested for what goes inside a node of this type.
    pub children: Vec<String>,
}

/// Where a type of a work comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum TypeOrigin {
    /// The kit suggests it and the work has not changed it.
    Kit,
    /// The work changed a type of the kit.
    Changed,
    /// The work added it.
    Custom,
}

/// A type in the work's settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WorkType {
    /// The type.
    pub info: TypeInfo,
    /// Where it comes from.
    pub origin: TypeOrigin,
    /// How many branches have it.
    pub in_use: u32,
}

/// The types a work's branches may have.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WorkTypes {
    /// The kit's types and the work's own, in the order the kit gives them and the work's after.
    pub types: Vec<WorkType>,
}

/// What the kit gives the menu that inserts a block in a branch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, serde::Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct InsertWords {
    /// The title of the first group, such as «Para la historia».
    pub group: String,
    /// Whether a hyphen that opens a paragraph is a line of dialogue rather than a list.
    #[serde(default)]
    pub dash: bool,
}

impl From<&vivarium_core::NodeType> for TypeInfo {
    fn from(kind: &vivarium_core::NodeType) -> Self {
        TypeInfo {
            id: kind.id.clone(),
            label: kind.label.clone(),
            noun: kind.noun.clone(),
            plural: kind.plural.clone(),
            gender: match kind.gender {
                vivarium_core::Gender::Masculine => Gender::Masculine,
                vivarium_core::Gender::Feminine => Gender::Feminine,
            },
            numbering: match kind.numbering.mode {
                vivarium_core::NumberingMode::None => NumberingMode::None,
                vivarium_core::NumberingMode::Siblings => NumberingMode::Siblings,
                vivarium_core::NumberingMode::Work => NumberingMode::Work,
            },
            numerals: match kind.numbering.numerals {
                vivarium_core::Numerals::Arabic => NumeralStyle::Arabic,
                vivarium_core::Numerals::RomanParenthesized => NumeralStyle::RomanParenthesized,
            },
            publishable: kind.publishable,
            holds_plan: kind.holds_plan,
            spans_days: kind.spans_days,
            groups: kind.groups,
            has_scenes: kind.has_scenes,
            verse: kind.verse,
            children: kind.children.clone(),
        }
    }
}

/// One of the readings the author can ask the AI for (P8): some of the kit's lenses under one name.
#[derive(Debug, Clone, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ReviewReading {
    pub id: String,
    pub label: String,
    /// What it looks for, in the kit's words.
    pub about: String,
    /// Whether it is chosen until the author says otherwise.
    #[serde(default)]
    pub chosen: bool,
    pub lenses: Vec<String>,
    /// The labels its comments carry on disk.
    #[serde(default)]
    pub labels: Vec<CommentLabel>,
}

/// A lens of the kit: one thing a run looks for.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReviewLens {
    pub id: String,
    /// The lens is the copy-editing pass, which leaves alone what the fixed rules already say.
    #[serde(default)]
    pub at_check: bool,
    /// The lens reads the work's facts against the part. A kit with none has no such reading.
    #[serde(default)]
    pub consistency: bool,
}

/// A root type and its template, supplied by the work's kit.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RootType {
    #[serde(default, skip_serializing)]
    #[ts(skip)]
    pub(crate) tracks_return: bool,
    /// What a root of this type is in a scene: «present» (a character) or «place».
    #[serde(default, skip_serializing)]
    #[ts(skip)]
    pub(crate) scene_role: Option<String>,
    /// Whether roots of this type are the work's working memory, kept in the notebook, not what the
    /// text names.
    #[serde(default, skip_serializing)]
    #[ts(skip)]
    pub(crate) notebook: bool,
    /// Whether the kind is kept for the roots of it, and never offered for a new one.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[ts(optional, as = "Option<bool>")]
    pub unlisted: bool,
    /// The OKF type name.
    pub id: String,
    /// Singular and plural labels shown in the app.
    pub label: String,
    /// The navigator's group heading.
    pub plural: String,
    /// The icon shown in the navigator and card.
    pub icon: String,
    /// The icon the head of one of its roots shows in place of initials, when it is not a person (a secret's key).
    #[serde(default)]
    pub avatar: Option<String>,
    /// The heading the navigator gathers this type under with the other types that name the same one («Hilos y arcos»); each
    /// keeps its own icon. Without it the type stands under its plural.
    #[serde(default)]
    pub navigator_group: Option<String>,
    /// The folder under the work's roots directory.
    pub folder: String,
    /// The fields drawn by the template.
    pub fields: Vec<RootField>,
    /// The hint in the empty prose area.
    pub prose_hint: String,
    /// The appearance of a node in the map.
    #[serde(default)]
    pub map_style: MapStyle,
    /// Whether a type starts hidden in the general map's filters.
    #[serde(default)]
    pub map_hidden: bool,
    /// Where the roots of this type stand in the list of metrics, after those of the types that are relationship members (people):
    /// the lower first. A type without it stands after those that have one, in the kit's order.
    #[serde(default)]
    pub metrics_rank: Option<u32>,
    /// Whether roots of this type can be what a relationship is between.
    #[serde(default)]
    pub relation_member: bool,
    /// Whether this is the type that joins two roots with a label.
    #[serde(default)]
    pub relation: bool,
    /// The words the map suggests for a line from a root of this type to a character («vive aquí»).
    #[serde(default)]
    pub link_labels: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum MapStyle {
    #[default]
    Plain,
    Shaded,
    Dashed,
}

/// One field in a root template.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, TS)]
pub struct RootField {
    /// The OKF key at the top level of the front matter.
    pub key: String,
    /// The card label.
    pub label: String,
    /// Guidance for a new root.
    pub hint: String,
    /// A sequence of strings or mappings.
    #[serde(default)]
    pub structured: bool,
    /// Whether this structured field accepts manual edits.
    #[serde(default)]
    pub editable: bool,
    /// The named columns to show together for each record.
    #[serde(default)]
    pub columns: Vec<String>,
    /// Labels for the editable columns.
    #[serde(default, rename = "columnLabels")]
    pub column_labels: Vec<String>,
    /// Documents suggested in each editable column.
    #[serde(default)]
    pub references: Vec<RootReference>,
    /// Text between the columns of a record.
    pub separator: Option<String>,
    /// The other names a table in the root's text gives this field («rol» for «Papel»).
    #[serde(default, skip_serializing)]
    #[ts(skip)]
    pub(crate) words: Vec<String>,
    /// The name of the property this field is read as; its label when the kit names none.
    #[serde(default)]
    pub(crate) property: Option<String>,
    /// How the field was written before properties, when it is not plain words: «knowers»,
    /// «unaware», «members», «uses» or «label».
    #[serde(default, skip_serializing)]
    #[ts(skip)]
    pub(crate) old: Option<String>,
    /// What the property holds, when the way the field is written does not say it.
    #[serde(default, skip_serializing)]
    #[ts(skip)]
    pub(crate) holds: Option<String>,
}

/// A kind of document a root field can refer to.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum RootReference {
    /// Another root in the work.
    Root,
    /// A branch in the work.
    Branch,
}

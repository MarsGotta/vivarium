//! The changes to a work's templates and to the settings of its tree, as data.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// A property of a template and where it stands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ShownProperty {
    pub name: String,
    /// Whether a new root shows it.
    pub shown: bool,
}

/// A change to one template.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum TemplateChange {
    /// A new one, from nothing or as a copy of another.
    New {
        title: String,
        #[serde(default)]
        #[ts(optional)]
        group: Option<String>,
        #[serde(default)]
        #[ts(optional)]
        from: Option<String>,
    },
    Rename {
        title: String,
        #[serde(default)]
        #[ts(optional)]
        group: Option<String>,
    },
    /// All its properties, in their new order.
    Arrange {
        places: Vec<ShownProperty>,
    },
    AddProperty {
        name: String,
        holds: String,
        #[serde(default)]
        #[ts(optional)]
        help: Option<String>,
        #[serde(default)]
        #[ts(optional)]
        options: Option<Vec<String>>,
    },
    /// Its name, the words under it or its options: what is not given stays.
    ChangeProperty {
        name: String,
        #[serde(default)]
        #[ts(optional)]
        to: Option<String>,
        #[serde(default)]
        #[ts(optional)]
        help: Option<String>,
        #[serde(default)]
        #[ts(optional)]
        options: Option<Vec<String>>,
    },
    Holds {
        name: String,
        holds: String,
    },
    RemoveProperty {
        name: String,
    },
    /// As it came.
    Reset,
}

/// A setting of the tree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum TreeSetting {
    Set {
        #[serde(default)]
        #[ts(optional)]
        numbers: Option<String>,
        #[serde(default)]
        #[ts(optional)]
        outline_name: Option<String>,
        #[serde(default)]
        #[ts(optional)]
        material_name: Option<String>,
        #[serde(default)]
        #[ts(optional)]
        released: Option<String>,
        #[serde(default)]
        #[ts(optional)]
        goes_out: Option<String>,
        #[serde(default)]
        #[ts(optional)]
        dash: Option<String>,
    },
    /// What a level is called and whether its branches are numbered.
    Level {
        id: String,
        #[serde(default)]
        #[ts(optional)]
        singular: Option<String>,
        #[serde(default)]
        #[ts(optional)]
        plural: Option<String>,
        #[serde(default)]
        #[ts(optional)]
        gender: Option<String>,
        #[serde(default)]
        #[ts(optional)]
        numbered: Option<bool>,
    },
    /// One more level, above the others.
    AddLevel {
        singular: String,
        plural: String,
        gender: String,
        numbered: bool,
    },
}

impl TemplateChange {
    pub(super) fn words(&mut self) -> Option<&mut String> {
        match self {
            Self::New { title, .. } | Self::Rename { title, .. } => Some(title),
            Self::AddProperty { name, .. } => Some(name),
            Self::ChangeProperty { to, help, .. } => to.as_mut().or(help.as_mut()),
            _ => None,
        }
    }
}

impl TreeSetting {
    pub(super) fn words(&mut self) -> Option<&mut String> {
        match self {
            Self::Set {
                outline_name,
                material_name,
                ..
            } => outline_name.as_mut().or(material_name.as_mut()),
            Self::Level { singular, .. } => singular.as_mut(),
            Self::AddLevel { singular, .. } => Some(singular),
        }
    }
}

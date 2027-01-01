//! A type of branch as a kit file, or a work's own file of types, writes it.

use serde::Deserialize;
use vivarium_core::{Gender, Kit, LegacyMark, NodeType, Numbering, NumberingMode, Numerals};

/// A type as the kit file, or a work's own file of types, writes it.
#[derive(Clone, Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TypeFile {
    pub(crate) id: String,
    pub(crate) label: String,
    pub(crate) noun: String,
    pub(crate) plural: String,
    pub(crate) gender: GenderFile,
    #[serde(default)]
    pub(crate) compact_label: Option<String>,
    #[serde(default)]
    pub(crate) numbering: NumberingFile,
    #[serde(default)]
    pub(crate) publishable: bool,
    #[serde(default)]
    pub(crate) holds_plan: bool,
    #[serde(default)]
    pub(crate) spans_days: bool,
    #[serde(default)]
    pub(crate) groups: bool,
    #[serde(default)]
    pub(crate) has_scenes: bool,
    #[serde(default)]
    pub(crate) verse: bool,
    #[serde(default)]
    pub(crate) children: Vec<String>,
    #[serde(default)]
    pub(crate) bring_in_words: Vec<String>,
    #[serde(default)]
    pub(crate) legacy: Option<LegacyFile>,
    /// A type the kit no longer offers: only a work that has it keeps it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) retired: bool,
}

#[derive(Clone, Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LegacyFile {
    pub(crate) from: String,
    #[serde(default)]
    pub(crate) file_prefix: Option<String>,
    #[serde(default)]
    pub(crate) labelled_order: Option<u32>,
}

#[derive(Clone, Copy, Deserialize, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum GenderFile {
    Masculine,
    Feminine,
}

#[derive(Clone, Copy, Default, Deserialize, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum NumeralsFile {
    #[default]
    Arabic,
    RomanParenthesized,
}

#[derive(Clone, Copy, Default, Deserialize, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum ModeFile {
    #[default]
    None,
    Siblings,
    Work,
}

#[derive(Clone, Copy, Default, Deserialize, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct NumberingFile {
    #[serde(default)]
    pub(crate) mode: ModeFile,
    #[serde(default)]
    pub(crate) numerals: NumeralsFile,
}

/// A work's own file of types, with the name the author gives the work's outline (P19: «Se puede renombrar en Ajustes
/// de la obra»).
#[derive(Default, Deserialize, serde::Serialize)]
pub(crate) struct WorkTypesFile {
    #[serde(default)]
    pub(crate) types: Vec<TypeFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) outline: Option<WorkOutlineFile>,
}

/// What the author changed of the work's outline: its name.
#[derive(Clone, Default, Deserialize, serde::Serialize)]
pub(crate) struct WorkOutlineFile {
    pub(crate) name: String,
}

/// The kit with the work's types merged over its own by id: one with the id of a kit type replaces it,
/// the others are added after the kit's. A file that cannot be read changes nothing.
pub(crate) fn with_work_types(kit: &Kit, bytes: &[u8]) -> Kit {
    let Ok(file) = serde_json::from_slice::<WorkTypesFile>(bytes) else {
        return kit.clone();
    };
    let mut merged = kit.clone();
    for custom in file.types {
        if !vivarium_core::valid_type_id(&custom.id) {
            continue;
        }
        let mut kind = node_type(custom);
        if !merged.publishes {
            kind.publishable = false;
        }
        match merged.types.iter().position(|known| known.id == kind.id) {
            Some(at) => merged.types[at] = kind,
            None => merged.types.push(kind),
        }
    }
    merged
}

/// A kit type written back as a file entry.
pub(crate) fn type_file(kind: &NodeType) -> TypeFile {
    TypeFile {
        id: kind.id.clone(),
        label: kind.label.clone(),
        noun: kind.noun.clone(),
        plural: kind.plural.clone(),
        gender: match kind.gender {
            Gender::Masculine => GenderFile::Masculine,
            Gender::Feminine => GenderFile::Feminine,
        },
        compact_label: kind.compact_label.clone(),
        numbering: NumberingFile {
            mode: match kind.numbering.mode {
                NumberingMode::None => ModeFile::None,
                NumberingMode::Siblings => ModeFile::Siblings,
                NumberingMode::Work => ModeFile::Work,
            },
            numerals: match kind.numbering.numerals {
                Numerals::Arabic => NumeralsFile::Arabic,
                Numerals::RomanParenthesized => NumeralsFile::RomanParenthesized,
            },
        },
        publishable: kind.publishable,
        holds_plan: kind.holds_plan,
        spans_days: kind.spans_days,
        groups: kind.groups,
        has_scenes: kind.has_scenes,
        verse: kind.verse,
        children: kind.children.clone(),
        bring_in_words: kind.bring_in_words.clone(),
        legacy: kind.legacy.as_ref().map(|legacy| LegacyFile {
            from: legacy.from.clone(),
            file_prefix: legacy.file_prefix.clone(),
            labelled_order: legacy.labelled_order,
        }),
        retired: false,
    }
}

pub(crate) fn node_type(file: TypeFile) -> NodeType {
    NodeType {
        id: file.id,
        label: file.label,
        noun: file.noun,
        plural: file.plural,
        gender: match file.gender {
            GenderFile::Masculine => Gender::Masculine,
            GenderFile::Feminine => Gender::Feminine,
        },
        compact_label: file.compact_label,
        numbering: Numbering {
            mode: match file.numbering.mode {
                ModeFile::None => NumberingMode::None,
                ModeFile::Siblings => NumberingMode::Siblings,
                ModeFile::Work => NumberingMode::Work,
            },
            numerals: match file.numbering.numerals {
                NumeralsFile::Arabic => Numerals::Arabic,
                NumeralsFile::RomanParenthesized => Numerals::RomanParenthesized,
            },
        },
        publishable: file.publishable,
        holds_plan: file.holds_plan,
        spans_days: file.spans_days,
        groups: file.groups,
        has_scenes: file.has_scenes,
        verse: file.verse,
        children: file.children,
        bring_in_words: file.bring_in_words,
        legacy: file.legacy.map(|legacy| LegacyMark {
            from: legacy.from,
            file_prefix: legacy.file_prefix,
            labelled_order: legacy.labelled_order,
        }),
    }
}

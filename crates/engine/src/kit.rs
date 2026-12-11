//! The kits Vivarium knows, as data. A kit is not code: the engine reads the words and the levels
//! from a file and the rest of the app asks it.

use serde::Deserialize;
use vivarium_core::{Gender, Kit, Level, Numerals, yaml_text};

use crate::comments::CommentLabel;
use crate::error::EngineError;
use crate::payload::{ReviewLens, RootType};

const LONG_FORM_NARRATIVE: &str = include_str!("../kits/long-form-narrative.json");

pub(crate) fn matches_kit(front: &str, kit: &Kit) -> bool {
    yaml_text(front, "x-vivarium-kit").is_some_and(|id| id.trim() == kit.id)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct KitFile {
    id: String,
    name: String,
    levels: Vec<LevelFile>,
    publishable_level: Option<String>,
    root_types: Vec<RootType>,
    review_lenses: Vec<ReviewCriterion>,
}

pub(crate) struct KitData {
    pub(crate) kit: Kit,
    pub(crate) root_types: Vec<RootType>,
    pub(crate) review_lenses: Vec<ReviewCriterion>,
}

#[derive(Clone, Deserialize)]
pub(crate) struct ReviewCriterion {
    #[serde(flatten)]
    pub(crate) lens: ReviewLens,
    pub(crate) labels: Vec<CommentLabel>,
    pub(crate) criteria: String,
}

#[derive(Deserialize)]
struct LevelFile {
    id: String,
    label: String,
    noun: String,
    plural: String,
    gender: GenderFile,
    numerals: NumeralsFile,
    compact_label: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
enum GenderFile {
    Masculine,
    Feminine,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
enum NumeralsFile {
    Arabic,
    RomanParenthesized,
}

/// The kit every work uses in this version: «Narrativa larga», the long-form narrative kit.
pub(crate) fn default_kit() -> Result<KitData, EngineError> {
    let file: KitFile = serde_json::from_str(LONG_FORM_NARRATIVE)
        .map_err(|error| EngineError::Invalid(format!("the kit file: {error}")))?;
    let kit = Kit {
        id: file.id,
        name: file.name,
        levels: file.levels.into_iter().map(level).collect(),
        publishable_level: file.publishable_level,
    };
    Ok(KitData {
        kit,
        root_types: file.root_types,
        review_lenses: file.review_lenses,
    })
}

fn level(file: LevelFile) -> Level {
    Level {
        id: file.id,
        label: file.label,
        noun: file.noun,
        plural: file.plural,
        gender: match file.gender {
            GenderFile::Masculine => Gender::Masculine,
            GenderFile::Feminine => Gender::Feminine,
        },
        compact_label: file.compact_label,
        numerals: match file.numerals {
            NumeralsFile::Arabic => Numerals::Arabic,
            NumeralsFile::RomanParenthesized => Numerals::RomanParenthesized,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_work_selects_its_kit_through_yaml_scalar_syntax() -> Result<(), EngineError> {
        let KitData { kit, .. } = default_kit()?;
        for value in [
            "long-form-narrative",
            "'long-form-narrative'",
            "\"long-form-\\\n  narrative\"",
            ">-\n  long-form-narrative",
            "|\n  long-form-narrative",
            "!!str long-form-narrative",
        ] {
            let front = format!("---\nx-vivarium-kit: {value}\n---\n");
            assert!(matches_kit(&front, &kit), "{value}");
        }
        Ok(())
    }
}

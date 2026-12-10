//! The kits Vivarium knows, as data. A kit is not code: the engine reads the words and the levels
//! from a file and the rest of the app asks it.

use serde::Deserialize;
use vivarium_core::{Gender, Kit, Level, Numerals};

use crate::error::EngineError;

const LONG_FORM_NARRATIVE: &str = include_str!("../kits/long-form-narrative.json");

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct KitFile {
    id: String,
    name: String,
    levels: Vec<LevelFile>,
    publishable_level: Option<String>,
}

#[derive(Deserialize)]
struct LevelFile {
    id: String,
    label: String,
    noun: String,
    plural: String,
    gender: GenderFile,
    numerals: NumeralsFile,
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
pub(crate) fn default_kit() -> Result<Kit, EngineError> {
    let file: KitFile = serde_json::from_str(LONG_FORM_NARRATIVE)
        .map_err(|error| EngineError::Invalid(format!("the kit file: {error}")))?;
    Ok(Kit {
        id: file.id,
        name: file.name,
        levels: file.levels.into_iter().map(level).collect(),
        publishable_level: file.publishable_level,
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
        numerals: match file.numerals {
            NumeralsFile::Arabic => Numerals::Arabic,
            NumeralsFile::RomanParenthesized => Numerals::RomanParenthesized,
        },
    }
}

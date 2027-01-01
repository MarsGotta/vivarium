//! What the author chooses for dictation: the language and the shortcut. The space keeps it among its settings.

use std::path::Path;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{DEFAULT_LANGUAGE, LANGUAGES};
use crate::base::error::EngineError;
use crate::store::{Store, read_setting, write_setting};

/// What the author chose for dictation, kept in the space settings.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize, TS)]
#[serde(default)]
pub struct DictationSettings {
    /// The language the author dictates in, as an ISO 639-1 code the model understands.
    pub language: String,
    /// The keys that start and stop a dictation, as `Alt+Space`: modifiers, then a `KeyboardEvent.code`.
    pub shortcut: String,
}

/// The shortcut dictation has until the author changes it.
pub(crate) const DEFAULT_SHORTCUT: &str = "Alt+Space";

impl Default for DictationSettings {
    fn default() -> Self {
        Self {
            language: DEFAULT_LANGUAGE.to_owned(),
            shortcut: DEFAULT_SHORTCUT.to_owned(),
        }
    }
}

impl DictationSettings {
    fn valid(&self) -> bool {
        LANGUAGES.contains(&self.language.as_str()) && valid_shortcut(&self.shortcut)
    }
}

/// Whether `shortcut` is zero or more modifiers and one key, with a modifier that is not Shift alone,
/// so that it never types a character.
fn valid_shortcut(shortcut: &str) -> bool {
    let mut parts: Vec<&str> = shortcut.split('+').collect();
    let Some(key) = parts.pop() else { return false };
    let modifiers = ["Alt", "Ctrl", "Meta", "Shift"];
    let key_ok = !key.is_empty()
        && !modifiers.contains(&key)
        && key
            .chars()
            .all(|character| character.is_ascii_alphanumeric());
    let all_known = parts.iter().all(|part| modifiers.contains(part));
    let distinct = parts
        .iter()
        .enumerate()
        .all(|(at, part)| !parts[..at].contains(part));
    let strong = parts.iter().any(|part| *part != "Shift");
    key_ok && all_known && distinct && strong
}

/// Reads what the author chose for dictation, or changes it. A saved value that is not a choice
/// reads as the default.
pub(crate) fn choice(
    root: &Path,
    store: &mut Store,
    next: Option<DictationSettings>,
) -> Result<DictationSettings, EngineError> {
    if let Some(next) = next {
        if !next.valid() {
            return Err(EngineError::Invalid(
                "the dictation language or shortcut is not a choice".into(),
            ));
        }
        write_setting(root, store, "dictation", Some(&next))?;
        return Ok(next);
    }
    Ok(read_setting(root, "dictation")?
        .filter(DictationSettings::valid)
        .unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    type Tested = Result<(), Box<dyn std::error::Error>>;

    fn space() -> Result<tempfile::TempDir, std::io::Error> {
        let space = tempfile::tempdir()?;
        std::fs::write(space.path().join("vivarium.yml"), "")?;
        Ok(space)
    }

    #[test]
    fn dictation_defaults_to_spanish_and_option_space_and_keeps_the_author_choice() -> Tested {
        let space = space()?;
        let mut store = Store::default();
        assert_eq!(
            choice(space.path(), &mut store, None)?,
            DictationSettings::default()
        );
        let next = DictationSettings {
            language: "en".into(),
            shortcut: "Alt+KeyD".into(),
        };
        assert_eq!(choice(space.path(), &mut store, Some(next.clone()))?, next);
        assert_eq!(choice(space.path(), &mut store, None)?, next);
        let saved = std::fs::read_to_string(space.path().join(".vivarium/space.json"))?;
        assert!(
            saved.contains(r#""dictation":{"language":"en","shortcut":"Alt+KeyD"}"#),
            "{saved}"
        );
        Ok(())
    }

    #[test]
    fn a_dictation_language_the_model_lacks_or_a_shortcut_that_types_is_refused() -> Tested {
        let space = space()?;
        let mut store = Store::default();
        for (language, shortcut) in [
            ("ja", "Alt+Space"),
            ("es", "Space"),
            ("es", "Shift+KeyD"),
            ("es", "Alt+"),
            ("es", "Alt+Alt"),
            ("es", "Alt+Alt+Space"),
            ("es", "Bogus+Space"),
        ] {
            let next = DictationSettings {
                language: language.into(),
                shortcut: shortcut.into(),
            };
            assert!(
                choice(space.path(), &mut store, Some(next)).is_err(),
                "{language} {shortcut}"
            );
        }
        assert!(!space.path().join(".vivarium/space.json").exists());
        Ok(())
    }
}

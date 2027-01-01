//! What she chose and the space keeps in `.vivarium/space.json`: one value under each key. Each domain keeps the type, the key
//! and the default of its own, and what the file holds under other keys stays as it is.

use std::io;
use std::path::Path;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use super::review::{SPACE_SETTINGS, space_file, space_settings};
use super::{Directory, Store, WriteError};
use crate::base::trouble_log::{Level, Line, note};

/// The value under `key`, when there is one that reads as a `T`; one that does not is noted and stays in the file. Nothing is
/// locked while the file is there: it is replaced whole, never edited in place.
pub(crate) fn read_setting<T: DeserializeOwned>(root: &Path, key: &str) -> io::Result<Option<T>> {
    let file = space_file(&Directory::open(root)?, SPACE_SETTINGS)?;
    let held = file.decode::<Map<String, Value>>()?;
    Ok(held
        .and_then(|mut data| data.remove(key))
        .and_then(|value| {
            let read = serde_json::from_value(value).ok();
            if read.is_none() {
                note(
                    Level::Warn,
                    Line::new("settings", "unreadable").id("key", key),
                );
            }
            read
        }))
}

/// Keeps `value` under `key`, or takes the key out with none. Nothing is written when the file already says it, and a file that
/// cannot be read is left as it is.
pub(crate) fn write_setting<T: Serialize>(
    root: &Path,
    store: &mut Store,
    key: &str,
    value: Option<&T>,
) -> Result<(), WriteError> {
    let (_lock, mut file) = space_settings(root)?;
    let mut data = file.decode::<Map<String, Value>>()?.unwrap_or_default();
    let value = value
        .map(serde_json::to_value)
        .transpose()
        .map_err(io::Error::other)?;
    if data.get(key) == value.as_ref() {
        return Ok(());
    }
    match value {
        Some(value) => data.insert(key.to_owned(), value),
        None => data.remove(key),
    };
    file.save(store, &data)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::base::error::EngineError;
    use crate::store::read_mid_save;
    use crate::store::review::{lock_at, read_record};

    type Tested = Result<(), Box<dyn std::error::Error>>;

    fn space(settings: &str) -> Result<tempfile::TempDir, io::Error> {
        let space = tempfile::tempdir()?;
        fs::create_dir(space.path().join(".vivarium"))?;
        fs::write(space.path().join(SPACE_SETTINGS), settings)?;
        Ok(space)
    }

    #[test]
    fn a_value_that_does_not_read_is_none_and_stays_in_the_file() -> Tested {
        let space = space(r#"{"text":"large"}"#)?;
        assert_eq!(read_setting::<u8>(space.path(), "text")?, None);
        assert_eq!(read_setting::<u8>(space.path(), "layout")?, None);
        assert_eq!(
            fs::read_to_string(space.path().join(SPACE_SETTINGS))?,
            r#"{"text":"large"}"#
        );
        Ok(())
    }

    #[test]
    fn one_key_is_written_and_taken_out_and_the_others_stay() -> Tested {
        let written = "{ \"later\": 1, \"text\": 2 }";
        let space = space(written)?;
        let mut store = Store::default();
        let file = space.path().join(SPACE_SETTINGS);
        write_setting(space.path(), &mut store, "text", Some(&2)).map_err(EngineError::from)?;
        write_setting(space.path(), &mut store, "layout", None::<&u8>)
            .map_err(EngineError::from)?;
        assert_eq!(fs::read_to_string(&file)?, written, "it says it already");
        write_setting(space.path(), &mut store, "text", Some(&3)).map_err(EngineError::from)?;
        assert_eq!(fs::read_to_string(&file)?, "{\"later\":1,\"text\":3}\n");
        write_setting(space.path(), &mut store, "text", None::<&u8>).map_err(EngineError::from)?;
        assert_eq!(fs::read_to_string(&file)?, "{\"later\":1}\n");
        Ok(())
    }

    #[test]
    fn a_setting_read_while_it_is_replaced_is_never_the_default() -> Tested {
        let space = space("{\"text\":2}")?;
        let root = space.path().to_path_buf();
        let reader = root.clone();

        let read = read_mid_save(
            move || read_setting::<u8>(&reader, "text").ok().flatten(),
            || {
                Ok(write_setting(
                    &root,
                    &mut Store::default(),
                    "text",
                    Some(&3),
                )?)
            },
        )?;

        assert_eq!(read, Some(3));
        Ok(())
    }

    #[test]
    fn a_record_read_while_it_is_replaced_is_never_the_empty_one() -> Tested {
        let space = space("{}")?;
        let root = space.path().to_path_buf();
        fs::write(root.join(".vivarium/record.json"), "[2]\n")?;
        let folder = Directory::open(&root)?;
        let reader = folder.clone();

        let read = read_mid_save(
            move || {
                let read = read_record::<Vec<u8>>(&reader, ".vivarium/record.json");
                read.map(|(held, _)| held).ok()
            },
            || {
                let _files = lock_at(&folder)?;
                let mut file = space_file(&folder, ".vivarium/record.json")?;
                Ok(file.save(&mut Store::default(), &vec![3_u8])?)
            },
        )?;

        assert_eq!(read, Some(vec![3]));
        Ok(())
    }

    #[test]
    fn a_setting_that_is_not_there_is_read_by_who_holds_the_folder() -> Tested {
        let space = tempfile::tempdir()?;
        let _files = lock_at(&Directory::open(space.path())?)?;
        assert_eq!(read_setting::<u8>(space.path(), "text")?, None);
        Ok(())
    }

    #[test]
    fn a_settings_file_that_cannot_be_read_is_never_replaced() -> Tested {
        let space = space("{\"text\":")?;
        assert!(read_setting::<u8>(space.path(), "text").is_err());
        assert!(write_setting(space.path(), &mut Store::default(), "text", Some(&3)).is_err());
        assert_eq!(
            fs::read_to_string(space.path().join(SPACE_SETTINGS))?,
            "{\"text\":"
        );
        Ok(())
    }
}

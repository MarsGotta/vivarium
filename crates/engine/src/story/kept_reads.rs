//! What the whole work says, worked out once and kept until a file changes. The screens ask again whenever one did,
//! in the editor or outside it, and several of them at once: asking costs a look at the folder, not a reading of
//! every part and root.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::store::stamps::{FileStamp, file_stamp};

/// The state on disk of everything a reading of the work can come from: its own files, the ones of the author space
/// that decide how they are read, and what else the caller says it depends on.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct Sources {
    files: BTreeMap<PathBuf, FileStamp>,
    also: Vec<String>,
}

impl Sources {
    pub(crate) fn read(space: &Path, work: &Path, also: Vec<String>) -> Self {
        let mut files = BTreeMap::new();
        look(work, &mut files);
        look(&space.join(".vivarium"), &mut files);
        if let Ok(meta) = fs::symlink_metadata(space.join("vivarium.yml")) {
            files.insert(space.join("vivarium.yml"), file_stamp(&meta));
        }
        Self { files, also }
    }

    /// The state of the files of several works, and of nothing else of the space.
    pub(crate) fn of_works(works: &[PathBuf]) -> Self {
        let mut files = BTreeMap::new();
        for work in works {
            look(work, &mut files);
        }
        Self {
            files,
            also: Vec::new(),
        }
    }

    /// Whether something the readings of the work come from is there at all: a folder that went away keeps nothing.
    fn is_empty(&self) -> bool {
        self.files.is_empty()
    }
}

/// Notes the state of every file under a folder. Links are noted and never followed.
fn look(folder: &Path, files: &mut BTreeMap<PathBuf, FileStamp>) {
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        let name = entry.file_name();
        // The index is a cache of these same files, git's folder is not a source, and nothing is read from what Vivarium keeps
        // for its screens, such as the small copies of the pictures, nor from the copies a phone keeps to send to its Mac,
        // which only grow.
        let kept_for_screens = name == "cache" && folder.ends_with(".vivarium");
        let kept_to_send = name == "versions" && folder.ends_with(".vivarium/phone");
        let index = name.to_string_lossy().starts_with("index.sqlite");
        if name == ".git" || index || kept_for_screens || kept_to_send {
            continue;
        }
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        if meta.is_dir() {
            look(&entry.path(), files);
        } else {
            files.insert(entry.path(), file_stamp(&meta));
        }
    }
}

/// One reading of the work, kept with the state of the files it came from.
pub(crate) struct Kept<T>(Mutex<Option<(Sources, T)>>);

impl<T> Default for Kept<T> {
    fn default() -> Self {
        Self(Mutex::default())
    }
}

impl<T: Clone> Kept<T> {
    /// The reading kept, when nothing it came from changed; otherwise a new one. Whoever asks while it is being read
    /// waits for that same reading. A change that lands during the reading is seen the next time.
    pub(crate) fn get(
        &self,
        sources: impl FnOnce() -> Sources,
        read: impl FnOnce() -> Result<T, EngineError>,
    ) -> Result<T, EngineError> {
        let mut kept = lock(&self.0);
        let now = sources();
        if let Some((seen, value)) = kept.as_ref()
            && *seen == now
            && !now.is_empty()
        {
            return Ok(value.clone());
        }
        let value = read()?;
        *kept = Some((now, value.clone()));
        Ok(value)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    type Test = Result<(), Box<dyn std::error::Error>>;

    /// A space with one part, and a reading that counts how many times it was made.
    struct Counted {
        space: tempfile::TempDir,
        kept: Kept<u32>,
        times: Cell<u32>,
    }

    impl Counted {
        fn new() -> std::io::Result<Self> {
            let space = tempfile::tempdir()?;
            fs::create_dir_all(space.path().join("tidewater/branches"))?;
            fs::create_dir_all(space.path().join(".vivarium"))?;
            let new = Self {
                space,
                kept: Kept::default(),
                times: Cell::new(0),
            };
            fs::write(new.space.path().join("tidewater/index.md"), "# Tidewater\n")?;
            fs::write(new.part(), "Nora.\n")?;
            Ok(new)
        }

        fn part(&self) -> PathBuf {
            self.space.path().join("tidewater/branches/part.md")
        }

        fn ask(&self, also: &str) -> Result<u32, EngineError> {
            let work = self.space.path().join("tidewater");
            let sources = || Sources::read(self.space.path(), &work, vec![also.to_owned()]);
            self.kept.get(sources, || {
                self.times.set(self.times.get() + 1);
                Ok(self.times.get())
            })
        }
    }

    #[test]
    fn a_reading_is_kept_until_a_file_it_came_from_changes() -> Test {
        let counted = Counted::new()?;

        assert_eq!([counted.ask("today")?, counted.ask("today")?], [1, 1]);
        fs::write(counted.part(), "Iris.\n")?;
        assert_eq!([counted.ask("today")?, counted.ask("today")?], [2, 2]);
        fs::remove_file(counted.part())?;
        assert_eq!([counted.ask("today")?, counted.ask("today")?], [3, 3]);
        Ok(())
    }

    #[test]
    fn a_reading_is_made_again_with_other_settings_or_on_another_day() -> Test {
        let counted = Counted::new()?;

        assert_eq!(counted.ask("today")?, 1);
        fs::write(counted.space.path().join(".vivarium/settings.json"), "{}")?;
        assert_eq!([counted.ask("today")?, counted.ask("tomorrow")?], [2, 3]);
        Ok(())
    }

    #[test]
    fn neither_the_index_nor_git_makes_it_read_again() -> Test {
        let space = tempfile::tempdir()?;
        let work = space.path().join("tidewater");
        fs::create_dir_all(work.join(".vivarium"))?;
        fs::create_dir_all(work.join(".git"))?;
        fs::write(work.join("index.md"), "# Tidewater\n")?;
        let before = Sources::read(space.path(), &work, Vec::new());

        fs::write(work.join(".vivarium/index.sqlite"), "rows")?;
        fs::write(work.join(".git/HEAD"), "ref")?;

        assert!(before == Sources::read(space.path(), &work, Vec::new()));
        Ok(())
    }

    #[test]
    fn what_vivarium_keeps_for_its_screens_does_not_make_it_read_again() -> Test {
        let counted = Counted::new()?;
        assert_eq!(counted.ask("today")?, 1);
        let thumbs = counted.space.path().join(".vivarium/cache/thumbs");

        fs::create_dir_all(&thumbs)?;
        fs::write(thumbs.join("a-64.png"), "picture")?;

        assert_eq!(counted.ask("today")?, 1);
        Ok(())
    }

    #[test]
    fn the_copies_a_phone_keeps_to_send_are_not_walked() -> Test {
        let counted = Counted::new()?;
        assert_eq!(counted.ask("today")?, 1);

        let copy = counted.space.path().join(".vivarium/phone/versions/one");
        fs::create_dir_all(&copy)?;
        fs::write(copy.join("manifest.json"), "{}")?;

        assert_eq!(counted.ask("today")?, 1);
        Ok(())
    }

    #[test]
    fn a_work_with_no_files_keeps_nothing() -> Test {
        let counted = Counted::new()?;
        fs::remove_dir_all(counted.space.path().join("tidewater"))?;

        assert_eq!([counted.ask("today")?, counted.ask("today")?], [1, 2]);
        Ok(())
    }

    #[test]
    fn a_reading_that_failed_is_not_kept() -> Test {
        let space = tempfile::tempdir()?;
        fs::write(space.path().join("index.md"), "# Tidewater\n")?;
        let kept: Kept<u8> = Kept::default();
        let sources = || Sources::read(space.path(), space.path(), Vec::new());

        let failed = kept.get(sources, || Err(EngineError::NotFound("part".to_owned())));

        assert!(failed.is_err());
        assert_eq!(kept.get(sources, || Ok(7))?, 7);
        Ok(())
    }
}

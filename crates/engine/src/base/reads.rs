//! What a command costs, counted in tests alone: the files of the author's it reads and the processes it starts, so that one that
//! takes to reading the whole work again is seen by the number it gives. The store counts its own, and so does the little that
//! reads a file beside it.

use std::io;
use std::path::Path;

/// `std::fs::read_to_string`, counted.
pub(crate) fn read_to_string(path: impl AsRef<Path>) -> io::Result<String> {
    note_file(path.as_ref());
    std::fs::read_to_string(path)
}

/// `std::fs::read`, counted.
pub(crate) fn read(path: impl AsRef<Path>) -> io::Result<Vec<u8>> {
    note_file(path.as_ref());
    std::fs::read(path)
}

#[cfg(not(test))]
pub(crate) fn note_file(_: &Path) {}

#[cfg(not(test))]
pub(crate) fn note_process() {}

#[cfg(test)]
pub(crate) use counted::{note_file, note_process, of, under};

/// What one thread did, so that tests that run at once do not count each other's work.
#[cfg(test)]
mod counted {
    use std::cell::RefCell;
    use std::collections::BTreeMap;
    use std::path::{Path, PathBuf};

    #[derive(Debug, Default)]
    pub(crate) struct Cost {
        /// Each file read, as many times as it was.
        pub(crate) files: Vec<PathBuf>,
        pub(crate) processes: usize,
    }

    impl Cost {
        /// How many reads were of a file whose path ends as `file`.
        pub(crate) fn reads_of(&self, file: &str) -> usize {
            let ends = |read: &&PathBuf| read.ends_with(file);
            self.files.iter().filter(ends).count()
        }
    }

    thread_local! {
        static COST: RefCell<Cost> = RefCell::default();
    }

    pub(crate) fn note_file(path: &Path) {
        COST.with_borrow_mut(|cost| cost.files.push(path.to_owned()));
    }

    pub(crate) fn note_process() {
        COST.with_borrow_mut(|cost| cost.processes += 1);
    }

    /// What `run` answered and what it cost.
    pub(crate) fn of<T>(run: impl FnOnce() -> T) -> (T, Cost) {
        COST.take();
        let answer = run();
        (answer, COST.take())
    }

    /// What `run` answered, and how many times it read each file below `folder`, by its path there.
    pub(crate) fn under<T>(folder: &Path, run: impl FnOnce() -> T) -> (T, Vec<(String, usize)>) {
        let (answer, cost) = of(run);
        let mut times = BTreeMap::<String, usize>::new();
        for file in cost.files {
            if let Ok(inside) = file.strip_prefix(folder) {
                *times
                    .entry(inside.to_string_lossy().into_owned())
                    .or_default() += 1;
            }
        }
        (answer, times.into_iter().collect())
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use super::*;
    use crate::store::Directory;

    #[test]
    fn a_read_through_the_store_and_one_beside_it_are_both_counted() -> io::Result<()> {
        let folder = tempfile::tempdir()?;
        fs::write(folder.path().join("part.md"), "Nora.\n")?;

        let (read, cost) = of(|| -> io::Result<_> {
            let beside = read_to_string(folder.path().join("part.md"))?;
            let through = Directory::open(folder.path())?.read(Path::new("part.md"))?;
            Ok((beside, through))
        });

        assert_eq!(read?.0, "Nora.\n");
        assert_eq!((cost.reads_of("part.md"), cost.processes), (2, 0));
        Ok(())
    }
}

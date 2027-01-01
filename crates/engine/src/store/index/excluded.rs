//! Whether git was last heard to leave a work's cache out, kept by what that answer was made from: git is asked again only
//! when one of those is another.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::base::locks::lock;
use crate::store::git::head_at;
use crate::store::stamps::{FileStamp, file_stamp};

/// Where HEAD points, since each version is made on it, and every file that can have git see the cache: its ignore rules,
/// from the space's to the cache's own folder, and the author's index, where a cache added by force is tracked. The
/// excludes file of git's own settings cannot: the space's `info/exclude` stands over it.
#[derive(PartialEq, Eq)]
pub(super) struct Rules {
    head: Option<String>,
    files: [Option<FileStamp>; 5],
}

/// What each work's rules were when git answered that it leaves the cache out.
static KEPT: Mutex<BTreeMap<PathBuf, Rules>> = Mutex::new(BTreeMap::new());

impl Rules {
    pub(super) fn read(space: &Path, work: &Path) -> Self {
        let files = [
            space.join(super::EXCLUDE),
            space.join(".git/index"),
            space.join(".gitignore"),
            work.join(".gitignore"),
            work.join(".vivarium/.gitignore"),
        ];
        Self {
            head: head_at(space),
            files: files.map(|file| {
                fs::symlink_metadata(file)
                    .ok()
                    .map(|meta| file_stamp(&meta))
            }),
        }
    }

    /// Whether git left the cache of `work` out with these same rules.
    pub(super) fn excluded(&self, work: &Path) -> bool {
        self.head.is_some() && lock(&KEPT).get(work) == Some(self)
    }

    /// Notes that it does, as git has just answered.
    pub(super) fn keep(self, work: &Path) {
        lock(&KEPT).insert(work.to_owned(), self);
    }
}

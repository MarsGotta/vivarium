//! Tells what another program did to the texts of the open work from what Vivarium did. The store notes each of its own writes,
//! moves and removals; whoever looks at the folder takes them in first, and what is left is not Vivarium's.

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use super::git::Git;
use super::library::markdown_files;
use super::{Directory, SavedFile, Store, hash};

/// What Vivarium did to a text since the last look, by the file's whole path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Own {
    /// It holds these bytes now.
    Wrote(PathBuf, Vec<u8>),
    /// It is not there any more.
    Gone(PathBuf),
    /// It, or the folder it is in, is at another place.
    Moved(PathBuf, PathBuf),
}

/// What tells a file that may have changed from one that did not: a program can leave other bytes with the size and the time the
/// file had, but not with the moment its entry last changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TextStamp {
    inode: u64,
    changed: (i64, i64),
    length: u64,
}

impl TextStamp {
    /// When the file's entry last changed, in seconds since 1970.
    pub(crate) fn seconds(self) -> i64 {
        self.changed.0
    }

    /// Whether the file's entry last changed after `then`.
    pub(crate) fn changed_after(self, then: SystemTime) -> bool {
        let Ok(then) = then.duration_since(UNIX_EPOCH) else {
            return true;
        };
        let seconds = i64::try_from(then.as_secs()).unwrap_or(i64::MAX);
        self.changed > (seconds, i64::from(then.subsec_nanos()))
    }
}

/// The texts of a work, by their place in it, each with its stamp.
pub(crate) type Texts = BTreeMap<PathBuf, TextStamp>;

/// What the store remembers of its own writes.
#[derive(Default)]
pub(super) struct OwnTexts {
    /// The work somebody is watching. Nothing is kept for the others.
    work: Option<PathBuf>,
    done: Vec<Own>,
    /// The revision Vivarium last left each text at, since the app started: it may be in no version yet.
    written: BTreeMap<PathBuf, String>,
}

impl OwnTexts {
    pub(super) fn saved(&mut self, file: &SavedFile) {
        match file.held() {
            Some(bytes) => self.wrote(&file.path, bytes),
            None => self.gone(&file.path),
        }
    }

    pub(super) fn wrote(&mut self, path: &Path, bytes: &[u8]) {
        let text = path.extension();
        if !text.is_some_and(|extension| extension.eq_ignore_ascii_case("md")) {
            return;
        }
        self.written.insert(path.to_owned(), hash(bytes));
        self.note(path, || Own::Wrote(path.to_owned(), bytes.to_vec()));
    }

    pub(super) fn gone(&mut self, path: &Path) {
        self.written.remove(path);
        self.note(path, || Own::Gone(path.to_owned()));
    }

    pub(super) fn moved(&mut self, from: &Path, to: &Path) {
        self.note(from, || Own::Moved(from.to_owned(), to.to_owned()));
    }

    fn note(&mut self, path: &Path, own: impl FnOnce() -> Own) {
        if self
            .work
            .as_deref()
            .is_some_and(|work| path.starts_with(work))
        {
            self.done.push(own());
        }
    }
}

impl Store {
    /// From now on the store keeps what it does to the texts of `work`, until another one is watched or none is.
    pub(crate) fn watch_texts(&mut self, work: Option<&Path>) {
        self.own.work = work.map(Path::to_owned);
        self.own.done.clear();
    }

    pub(crate) fn watches_texts_in(&self, work: &Path) -> bool {
        self.own.work.as_deref() == Some(work)
    }

    /// What Vivarium did to the texts of the watched work since this was last asked, in order.
    pub(crate) fn own_since(&mut self) -> Vec<Own> {
        std::mem::take(&mut self.own.done)
    }

    /// The same, left where it is for whoever asks `own_since` next.
    pub(crate) fn own_so_far(&self) -> &[Own] {
        &self.own.done
    }

    /// The revision Vivarium last left the text at `path` at, since the app started.
    pub(crate) fn left_at(&self, path: &Path) -> Option<&str> {
        self.own.written.get(path).map(String::as_str)
    }

    /// Whether `bytes` are what Vivarium last wrote at `path` since the app started.
    pub(crate) fn wrote_these(&self, path: &Path, bytes: &[u8]) -> bool {
        self.left_at(path).is_some_and(|left| left == hash(bytes))
    }
}

/// The work's Markdown files, by their place in it, with what tells whether each may have changed. Links are not followed.
pub(crate) fn texts_now(work: &Directory) -> Texts {
    markdown_files(work, Path::new(""))
        .into_iter()
        .filter_map(|path| Some((path.clone(), text_stamp(&work.path().join(&path))?)))
        .collect()
}

/// What tells whether the file at `path` may have changed; none when there is no file.
pub(crate) fn text_stamp(path: &Path) -> Option<TextStamp> {
    let meta = fs::symlink_metadata(path).ok()?;
    meta.is_file().then(|| TextStamp {
        inode: meta.ino(),
        changed: (meta.ctime(), meta.ctime_nsec()),
        length: meta.len(),
    })
}

/// What the last version says of each Markdown file of a work, by its place there. None of a file it does not have and git does not
/// ignore: one no version has yet.
pub(crate) type LastVersion = BTreeMap<PathBuf, Option<Vec<u8>>>;

/// The work's Markdown files as the last version of the space has them. None when the space keeps no versions, or none has anything of
/// this work yet: then nothing says what it held before.
pub(crate) fn texts_in_versions(root: &Path, work_id: &str) -> Option<LastVersion> {
    let git = Git::new(root);
    if super::side::on_phone(root) || !git.keeps() {
        return None;
    }
    let inside = |path: &Path| path.strip_prefix(work_id).ok().map(Path::to_owned);
    let held: Vec<(PathBuf, String)> = git
        .versioned_markdown()
        .into_iter()
        .flatten()
        .filter_map(|(path, id)| Some((inside(&path)?, id)))
        .collect();
    if held.is_empty() {
        return None;
    }
    let ids = held.iter().map(|(_, id)| id.clone()).collect();
    let blobs: BTreeMap<String, Vec<u8>> = git.blobs(ids).into_iter().collect();
    let new = git.new_markdown(work_id);
    let mut texts: LastVersion = (new.iter())
        .filter_map(|path| Some((inside(path)?, None)))
        .collect();
    // One the author took out of git's index by hand is new to git, and the version has it all the same.
    texts.extend(
        held.into_iter()
            .filter_map(|(path, id)| Some((path, Some(blobs.get(&id)?.clone())))),
    );
    Some(texts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::creation::initialize_versions;

    #[test]
    fn a_text_that_no_version_has_is_named_unless_git_ignores_it() -> std::io::Result<()> {
        let space = tempfile::tempdir()?;
        let work = space.path().join("tidewater");
        fs::create_dir(&work)?;
        fs::write(work.join("part.md"), "The lamp stayed off.")?;
        initialize_versions(space.path())?;
        let part = SavedFile::new(&work.join("part.md"), b"The lamp stayed off.".to_vec());
        assert!(super::super::record(space.path(), &[part], true).is_recorded());
        fs::write(space.path().join(".gitignore"), "aside.md\n")?;
        for new in ["note.md", "aside.md", "picture.png"] {
            fs::write(work.join(new), "New.")?;
        }
        // Out of the index, the part is new to git too.
        fs::remove_file(space.path().join(".git/index"))?;

        let said = texts_in_versions(space.path(), "tidewater");

        let part = Some(b"The lamp stayed off.".to_vec());
        let expected = [("note.md".into(), None), ("part.md".into(), part)];
        assert_eq!(said, Some(BTreeMap::from(expected)));
        Ok(())
    }
}

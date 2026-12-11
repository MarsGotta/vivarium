//! Compares the library's Markdown with saved bytes without running Git's working-tree filters.

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
};

use super::{Directory, SavedFile, Store, git::Git, integrity::digest};

#[derive(Default)]
pub(super) struct LibraryFiles {
    files: BTreeMap<PathBuf, Observation>,
    written: BTreeMap<PathBuf, [u8; 32]>,
}

struct Observation {
    stamp: (u64, i64, i64, u64),
    oid: Option<String>,
    changed: bool,
}

impl LibraryFiles {
    pub(super) fn wrote(&mut self, file: &SavedFile) {
        if markdown_extension(&file.path) {
            self.written.insert(file.path.clone(), file.digest());
        }
    }

    fn observe(&mut self, scan: &Scan<'_>, relative: &Path, work_seen: bool) -> bool {
        let Some(stamp) = file_stamp(&scan.root.join(relative)) else {
            return false;
        };
        let oid = scan.versioned.get(relative);
        let previous = self.files.get(relative);
        if let Some(previous) = previous
            && previous.stamp == stamp
            && previous.oid.as_ref() == oid
            && !self.written.contains_key(&scan.root.join(relative))
        {
            return previous.changed;
        }
        let changed = self.differs(scan, relative, oid, work_seen);
        self.files.insert(
            relative.to_path_buf(),
            Observation {
                stamp,
                oid: oid.cloned(),
                changed,
            },
        );
        self.written.remove(&scan.root.join(relative));
        changed
    }

    fn differs(&self, scan: &Scan<'_>, relative: &Path, oid: Option<&String>, seen: bool) -> bool {
        let Ok(current) = scan.directory.read(relative) else {
            return false;
        };
        if let Some(expected) = self.written.get(&scan.root.join(relative))
            && *expected == digest(&current)
        {
            return false;
        }
        oid.map_or(seen, |oid| {
            scan.git
                .read(&["cat-file", "blob", oid], &[])
                .is_some_and(|saved| saved != current)
        })
    }

    fn missing(&mut self, path: &Path, present: &BTreeSet<PathBuf>) -> bool {
        let mut removed = false;
        self.files.retain(|file, state| {
            let vanished = file.starts_with(path) && !present.contains(file);
            if vanished {
                state.changed = true;
                removed = true;
            }
            true
        });
        removed
    }
}

struct Scan<'a> {
    root: &'a Path,
    directory: Directory,
    git: Git,
    versioned: BTreeMap<PathBuf, String>,
}

impl Store {
    pub(crate) fn outside_works<'a>(
        &mut self,
        root: &Path,
        works: impl Iterator<Item = &'a str>,
    ) -> BTreeSet<String> {
        let Ok(directory) = Directory::open(root) else {
            return BTreeSet::new();
        };
        let git = Git::new(root);
        let versioned = git.versioned_markdown().collect();
        let scan = Scan {
            root,
            directory,
            git,
            versioned,
        };
        works
            .filter(|id| self.work_changed(&scan, Path::new(id)))
            .map(str::to_owned)
            .collect()
    }

    fn work_changed(&mut self, scan: &Scan<'_>, work: &Path) -> bool {
        let present = markdown_files(&scan.directory, work);
        let seen = self
            .library_files
            .files
            .keys()
            .any(|file| file.starts_with(work))
            || scan.versioned.keys().any(|file| file.starts_with(work));
        let mut changed = self.library_files.missing(work, &present);
        for file in &present {
            changed |= self.library_files.observe(scan, file, seen);
        }
        changed
            || scan
                .versioned
                .keys()
                .any(|file| file.starts_with(work) && !present.contains(file))
    }
}

fn markdown_files(directory: &Directory, work: &Path) -> BTreeSet<PathBuf> {
    let mut files = BTreeSet::new();
    let mut folders = vec![work.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for (name, dir) in directory.entries(&folder).into_iter().flatten() {
            if name.as_encoded_bytes().starts_with(b".") {
                continue;
            }
            let child = folder.join(name);
            if dir {
                folders.push(child);
            } else if is_markdown(&child) {
                files.insert(child);
            }
        }
    }
    files
}

pub(super) fn is_markdown(path: &Path) -> bool {
    markdown_extension(path)
        && !path
            .components()
            .any(|part| part.as_os_str().as_encoded_bytes().starts_with(b"."))
}

fn markdown_extension(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
}

fn file_stamp(path: &Path) -> Option<(u64, i64, i64, u64)> {
    let meta = fs::symlink_metadata(path).ok()?;
    meta.is_file()
        .then(|| (meta.ino(), meta.ctime(), meta.ctime_nsec(), meta.len()))
}

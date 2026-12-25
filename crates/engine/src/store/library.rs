//! Which files of a folder are the author's Markdown.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::Directory;

pub(super) fn markdown_files(directory: &Directory, folder: &Path) -> BTreeSet<PathBuf> {
    let mut files = BTreeSet::new();
    let mut folders = vec![folder.to_path_buf()];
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
    path.extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("md"))
        && !path
            .components()
            .any(|part| part.as_os_str().as_encoded_bytes().starts_with(b"."))
}

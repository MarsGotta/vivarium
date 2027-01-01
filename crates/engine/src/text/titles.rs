//! What a file is called for the author.

use std::path::Path;

use vivarium_core::{RootHeader, split};

/// What a file is called for the author, never its path: the title of its front matter, its first
/// heading, or its file name in words.
pub(crate) fn title_of(source: &str, body: &str, file: &Path) -> String {
    let titled = RootHeader::read(split(source).front)
        .and_then(|header| header.text("title").map(str::to_owned));
    let heading = || {
        body.lines()
            .find_map(|line| line.strip_prefix("# "))
            .map(|text| text.trim().to_owned())
    };
    titled
        .filter(|title| !title.trim().is_empty())
        .or_else(heading)
        .filter(|title| !title.is_empty())
        .unwrap_or_else(|| {
            let stem = file
                .file_stem()
                .and_then(|stem| stem.to_str())
                .unwrap_or("");
            stem.replace(['-', '_'], " ")
        })
}

//! Where a thing of the material is used, and taking it out of the work without touching a word of what
//! uses it.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use vivarium_core::{RootHeader, split};

use super::MaterialUse;
use crate::base::error::EngineError;
use crate::base::trouble_log::Heeded;
use crate::material::canon;
use crate::store::{Directory, Store, remove_empty_dir};

/// The folders of a work whose files are not places that use material.
const NOT_PLACES: [&str; 3] = ["material", "canon", ".vivarium"];
const DEEPEST: usize = 12;
/// Where what is taken out waits, in case it is taken back.
const REMOVED: &str = ".vivarium/removed";

fn markdown_files(work: &Directory, folder: &Path, depth: usize, found: &mut Vec<PathBuf>) {
    for (name, is_directory) in work.entries(folder).unwrap_or_default() {
        let path = folder.join(&name);
        let text = name.to_string_lossy();
        if text.starts_with('.') || (depth == 0 && NOT_PLACES.contains(&&*text)) {
            continue;
        }
        if is_directory && depth < DEEPEST {
            markdown_files(work, &path, depth + 1, found);
        } else if !is_directory && text.ends_with(".md") {
            found.push(path);
        }
    }
}

/// Whether a link's destination is the thing, however many folders up it climbs.
fn points_at(destination: &str, id: &str) -> bool {
    let path = destination.split('#').next().unwrap_or_default();
    path.trim_start_matches("../").trim_start_matches("./") == id
}

/// How many `[words](destination)` links of a text point at the thing.
fn quotes_in(text: &str, id: &str) -> usize {
    text.match_indices("](")
        .filter(|(middle, _)| {
            let after = &text[middle + 2..];
            after
                .find(')')
                .is_some_and(|end| points_at(&after[..end], id))
        })
        .count()
}

/// How many values of the front matter name the thing as their source.
fn facts_in(front: &str, id: &str) -> usize {
    front
        .split(|c: char| c.is_whitespace() || "\"',[]{}".contains(c))
        .filter(|word| points_at(word, id))
        .count()
}

fn count(number: usize) -> u32 {
    u32::try_from(number).unwrap_or(u32::MAX)
}

/// The places that use a thing. `name_of` gives the name of a file as the app says it.
pub(crate) fn usage(
    work: &Directory,
    id: &str,
    name_of: &dyn Fn(&str) -> Option<String>,
) -> Vec<MaterialUse> {
    let mut files = Vec::new();
    markdown_files(work, Path::new(""), 0, &mut files);
    files.sort();
    files
        .into_iter()
        .filter_map(|path| {
            let text = String::from_utf8(work.read(&path).ok()?).ok()?;
            let parts = split(&text);
            let quotes = quotes_in(parts.body, id);
            let facts = facts_in(parts.front, id);
            let file = path.to_str()?.to_owned();
            (quotes + facts > 0).then(|| MaterialUse {
                title: name_of(&file)
                    .or_else(|| {
                        RootHeader::read(parts.front)?
                            .text("title")
                            .map(str::to_owned)
                    })
                    .unwrap_or_else(|| file.clone()),
                root: file.starts_with("roots/"),
                id: file,
                quotes: count(quotes),
                facts: count(facts),
            })
        })
        .collect()
}

/// The names a thing is made of, inside `folder`. A folder of its files that cannot be read as a real
/// folder stops the move: half a thing is never taken.
fn files_of(work: &Directory, stem: &str, folder: &str) -> Result<Vec<String>, EngineError> {
    let assets = format!("{stem}.assets");
    let mut files = vec![format!("{stem}.md")];
    match work.entries(&Path::new(folder).join(&assets)) {
        Ok(entries) => {
            for (name, is_directory) in entries {
                if let (false, Some(name)) = (is_directory, name.to_str()) {
                    files.push(format!("{assets}/{name}"));
                }
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
    }
    Ok(files)
}

fn stem_of(id: &str) -> Result<&str, EngineError> {
    canon::path_of(id)?;
    id.strip_prefix("material/")
        .and_then(|name| name.strip_suffix(".md"))
        .ok_or_else(|| EngineError::NotFound(id.to_owned()))
}

/// The names of what was taken out, which nothing else is given: those of the things that wait to be taken back, and those that a text
/// still links to, because what waits stays in the computer where it was taken out.
pub(super) fn names_left(work: &Directory) -> BTreeSet<String> {
    let waiting = work.entries(Path::new(REMOVED)).unwrap_or_default();
    let mut names: BTreeSet<_> = waiting
        .iter()
        .map(|(name, _)| name_in(&name.to_string_lossy()))
        .collect();
    let mut files = Vec::new();
    markdown_files(work, Path::new(""), 0, &mut files);
    for bytes in files.iter().filter_map(|path| work.read(path).ok()) {
        let text = String::from_utf8_lossy(&bytes);
        names.extend(text.split("material/").skip(1).map(name_in));
    }
    names
}

/// The name of a thing, its day and its number, that `text` begins with.
fn name_in(text: &str) -> String {
    let made_of = |c: &char| c.is_ascii_digit() || *c == '-';
    text.chars().take_while(made_of).collect()
}

/// Moves every file of a thing from one folder to another, or none: one that cannot move brings the
/// ones already moved back.
fn shift(
    store: &mut Store,
    work: &Directory,
    files: &[String],
    from: &str,
    to: &str,
) -> Result<(), EngineError> {
    for (moved, file) in files.iter().enumerate() {
        let (source, target) = (Path::new(from).join(file), Path::new(to).join(file));
        if let Err(error) = store.move_inside(work, &source, &target) {
            for back in &files[..moved] {
                store.move_inside(work, &Path::new(to).join(back), &Path::new(from).join(back))?;
            }
            return Err(error.into());
        }
    }
    Ok(())
}

/// The folder of a thing's files does not stay behind once they are all gone from it.
fn leave_no_folder(work: &Directory, folder: &str, stem: &str) {
    let assets = work.path().join(folder).join(format!("{stem}.assets"));
    remove_empty_dir(&assets).noted("material", "folder-left");
}

/// Takes a thing out of the work: its files and nothing else. What quotes it or names it as its source keeps
/// the link as it was written; with nothing to point at, the app shows its words and publishing leaves it out,
/// and taking the thing back is all it takes to have it again.
pub(crate) fn remove(store: &mut Store, work: &Directory, id: &str) -> Result<(), EngineError> {
    let stem = stem_of(id)?;
    let files = files_of(work, stem, "material")?;
    if work
        .read(&Path::new("material").join(format!("{stem}.md")))
        .is_err()
    {
        return Err(EngineError::NotFound(id.to_owned()));
    }
    shift(store, work, &files, "material", REMOVED)?;
    leave_no_folder(work, "material", stem);
    Ok(())
}

/// Takes back a thing that was just taken out.
pub(crate) fn restore(store: &mut Store, work: &Directory, id: &str) -> Result<(), EngineError> {
    let stem = stem_of(id)?;
    if work
        .read(&Path::new(REMOVED).join(format!("{stem}.md")))
        .is_err()
    {
        return Err(EngineError::NotFound(id.to_owned()));
    }
    let files = files_of(work, stem, REMOVED)?;
    shift(store, work, &files, REMOVED, "material")?;
    leave_no_folder(work, REMOVED, stem);
    Ok(())
}

//! The file of a root: made at the first free name for its title, and removed over the bytes the author saw.

use std::path::{Path, PathBuf};

use vivarium_core::quote;

use super::{OpenRoot, groups};
use crate::base::error::EngineError;
use crate::base::names::folder_slug;
use crate::kit::payload::RootType;
use crate::store::layout::is_root_file;
use crate::store::{self, Store};

/// The bytes of the root `id` as they are saved, when they are the ones the author saw (`base`).
/// The id names the file itself: a root that was replaced by another is not followed to it.
pub(crate) fn removal(
    work: &store::Directory,
    id: &str,
    base: &str,
) -> Result<Vec<u8>, EngineError> {
    let path = Path::new(id);
    if !is_root_file(path) {
        return Err(EngineError::NotFound(id.to_owned()));
    }
    let bytes = work.read(path)?;
    if store::hash(&bytes) != base {
        return Err(EngineError::ExternalEditConflict);
    }
    Ok(bytes)
}

/// Deletes a root: its file, over the bytes the author saw. The folder it was in stays.
pub(crate) fn delete(
    store: &mut Store,
    work: &store::Directory,
    id: &str,
    base: &str,
) -> Result<(), EngineError> {
    let bytes = removal(work, id, base)?;
    let change = store::Change {
        path: PathBuf::from(id),
        before: Some(bytes),
        after: None,
        permissions: None,
    };
    store.reorder(work, &[change]).map_err(EngineError::from)
}

pub(crate) fn create(
    store: &mut Store,
    work: &Path,
    kind: &RootType,
    group: Option<&str>,
    name: &str,
    date: &str,
) -> Result<OpenRoot, EngineError> {
    let text = template(kind, name.trim(), date);
    create_text(store, work, kind, group, name, text)
}

/// Writes a new root whose whole text is given, at the first free file name for its title.
pub(crate) fn create_text(
    store: &mut Store,
    work: &Path,
    kind: &RootType,
    group: Option<&str>,
    name: &str,
    text: String,
) -> Result<OpenRoot, EngineError> {
    let text = crate::roots::born(kind, &text);
    let directory = store::Directory::open(work)?;
    let folder = groups::folder_for(&directory, kind, group)?;
    let mut candidates = candidates(folder, name)?;
    candidates
        .find_map(|id| {
            match store.create_inside(&directory, &id, text.as_bytes(), group.is_none()) {
                Ok(()) => {
                    let id = id.to_string_lossy().into_owned();
                    Some(Ok(OpenRoot::holding(work, id, text.as_bytes())))
                }
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => None,
                Err(error) => Some(Err(error.into())),
            }
        })
        .unwrap_or_else(no_filename)
}

pub(super) fn no_filename<T>() -> Result<T, EngineError> {
    Err(EngineError::Invalid(
        "no root filename was available".to_owned(),
    ))
}

fn candidates(dir: PathBuf, name: &str) -> Result<impl Iterator<Item = PathBuf>, EngineError> {
    if name.trim().is_empty() {
        return Err(EngineError::Invalid("a root needs a name".to_owned()));
    }
    let stem = root_slug(name);
    Ok((1..=u32::MAX).map(move |n| {
        if n == 1 {
            dir.join(format!("{stem}.md"))
        } else {
            dir.join(format!("{stem}-{n}.md"))
        }
    }))
}

pub(crate) fn root_slug(name: &str) -> String {
    let stem = folder_slug(name);
    match stem.as_str() {
        "" => "root".to_owned(),
        "index" | "log" => format!("root-{stem}"),
        _ => stem,
    }
}

pub(crate) fn proposed_root(
    kind: &RootType,
    name: &str,
    body: &str,
    (date, by): (&str, &str),
) -> String {
    let mut document = root_template(kind, name, date, by, true);
    document.push_str(body);
    if !document.ends_with('\n') {
        document.push('\n');
    }
    document
}

pub(crate) fn template(kind: &RootType, name: &str, date: &str) -> String {
    root_template(kind, name, date, "human:author", false)
}

fn root_template(
    kind: &RootType,
    name: &str,
    date: &str,
    generated_by: &str,
    verified: bool,
) -> String {
    let mut text = format!(
        "---\ntype: {}\ntitle: {}\nx-vivarium-alias: []\nstatus: draft\ngenerated: {{ by: {}, at: {} }}\n",
        quote(&kind.id),
        quote(name),
        quote(generated_by),
        quote(date)
    );
    if verified {
        text.push_str(&format!(
            "verified: {{ by: \"human:author\", at: {} }}\n",
            quote(date)
        ));
    }
    for field in &kind.fields {
        let empty = if field.structured { "[]" } else { "\"\"" };
        text.push_str(&format!("{}: {empty}\n", field.key));
    }
    text.push_str("---\n\n");
    text
}

#[cfg(test)]
mod tests {
    use super::super::unreadable;
    use super::*;
    use crate::kit::default_kit;
    use std::fs;

    #[test]
    fn a_template_collision_creates_a_distinct_draft_and_keeps_the_first_file()
    -> Result<(), EngineError> {
        let work = tempfile::tempdir()?;
        let types = default_kit()?.root_types;
        let kind = types
            .iter()
            .find(|kind| kind.id == "Place")
            .ok_or_else(unreadable)?;
        let mut store = Store::default();
        let first = create(
            &mut store,
            work.path(),
            kind,
            None,
            "El puerto",
            "2026-12-10",
        )?;
        let next = create(
            &mut store,
            work.path(),
            kind,
            None,
            "El puerto",
            "2026-12-11",
        )?;
        assert_eq!(first.id, "roots/places/el-puerto.md");
        assert_eq!(next.id, "roots/places/el-puerto-2.md");
        let expected = first.document.source();
        assert_eq!(fs::read_to_string(work.path().join(first.id))?, expected);
        assert!(expected.contains("generated: { by: \"human:author\", at: \"2026-12-10\" }"));
        assert_eq!(next.view(&types).status.as_deref(), Some("draft"));
        Ok(())
    }
}

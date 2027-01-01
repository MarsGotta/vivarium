//! The pre-image of an accepted proposal, kept so that the author can take the acceptance back while the file
//! still holds exactly what the acceptance wrote, or, for a change to the header alone, the header it left.
//! Everything goes through the store; nothing is deleted.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use vivarium_core::split;

use crate::base::error::EngineError;
use crate::store::review::Sidecar;
use crate::store::{self, Directory, Store};

const FOLDER: &str = ".vivarium/proposals/undo";

#[derive(Serialize, Deserialize)]
pub(crate) struct PreImage {
    /// The work-relative file the acceptance wrote.
    pub(crate) target: String,
    /// What the file held before.
    pub(crate) before: String,
    /// The hash of what the acceptance wrote.
    pub(crate) after: String,
    /// Taken back already.
    #[serde(default)]
    used: bool,
    /// The hash of the header that was left, when only the header was changed: the text under it may move on.
    #[serde(default)]
    header: Option<String>,
}

/// What stands before the text of a file.
fn header(source: &str) -> &str {
    &source[..source.len() - split(source).body.len()]
}

impl PreImage {
    /// The file taken back, when it holds `current`: as it was, or its earlier header over the text it has now.
    fn taken_back(&self, current: &[u8]) -> Option<String> {
        if store::hash(current) == self.after {
            return Some(self.before.clone());
        }
        let current = std::str::from_utf8(current).ok()?;
        let left = self.header.as_deref()?;
        (store::hash(header(current).as_bytes()) == left)
            .then(|| format!("{}{}", header(&self.before), split(current).body))
    }
}

fn file(work: &Directory, id: &str) -> Result<Sidecar, EngineError> {
    if id.is_empty()
        || !id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'~')
    {
        return Err(EngineError::Invalid("invalid proposal id".to_owned()));
    }
    let relative: PathBuf = Path::new(FOLDER).join(format!("{id}.json"));
    Ok(store::review::read_sidecar(work, relative)?)
}

/// Keeps what `target` held before an acceptance, and the hash of what the acceptance wrote.
pub(crate) fn keep(
    store: &mut Store,
    work: &Directory,
    id: &str,
    target: &str,
    before: &str,
    after: &str,
) -> Result<(), EngineError> {
    let mut file = file(work, id)?;
    let data = PreImage {
        target: target.to_owned(),
        before: before.to_owned(),
        after: after.to_owned(),
        used: false,
        header: None,
    };
    file.save(store, &data).map_err(EngineError::from)
}

/// Says that the change kept as `id` wrote the header alone, so that the text may move on before it is taken back. One that wrote the
/// text too can only be taken back whole.
pub(crate) fn of_header(store: &mut Store, work: &Directory, id: &str) -> Result<(), EngineError> {
    let mut file = file(work, id)?;
    let mut data = file
        .decode::<PreImage>()?
        .ok_or_else(|| EngineError::NotFound(id.to_owned()))?;
    let left = work.read(Path::new(&data.target))?;
    // A file written since it was kept says nothing of the header that was left.
    if store::hash(&left) == data.after {
        data.header = std::str::from_utf8(&left)
            .ok()
            .filter(|left| split(left).body == split(&data.before).body)
            .map(|left| store::hash(header(left).as_bytes()));
        file.save(store, &data)?;
    }
    Ok(())
}

/// What an acceptance wrote, while it has not been taken back.
pub(crate) fn pre_image(work: &Directory, id: &str) -> Result<PreImage, EngineError> {
    file(work, id)?
        .decode::<PreImage>()?
        .filter(|data| !data.used)
        .ok_or_else(|| EngineError::NotFound(id.to_owned()))
}

/// The pre-image was put back: it is not put back twice. Returns the file it is of.
pub(crate) fn spend(store: &mut Store, work: &Directory, id: &str) -> Result<String, EngineError> {
    let mut file = file(work, id)?;
    let mut data = file
        .decode::<PreImage>()?
        .ok_or_else(|| EngineError::NotFound(id.to_owned()))?;
    data.used = true;
    file.save(store, &data)?;
    Ok(data.target)
}

/// Puts the pre-image back, only when the file still holds exactly what the acceptance wrote.
/// Returns the file's work-relative path.
pub(crate) fn restore(
    store: &mut Store,
    work: &Directory,
    id: &str,
) -> Result<String, EngineError> {
    let data = pre_image(work, id)?;
    let current = work.read(Path::new(&data.target))?;
    let Some(restored) = data.taken_back(&current) else {
        return Err(EngineError::ExternalEditConflict);
    };
    store
        .write_proposal(
            work,
            Path::new(&data.target),
            restored.as_bytes(),
            Some(&store::hash(&current)),
        )
        .map_err(|_| EngineError::ExternalEditConflict)?;
    spend(store, work, id)
}

/// The pre-images that exist for a proposal, whatever revision of its id it has now: they go in the version
/// with the file they belong to.
pub(crate) fn kept(work: &Directory, id: &str) -> Vec<PathBuf> {
    let base = id.split('~').next().unwrap_or(id);
    let last = id
        .rsplit_once('~')
        .and_then(|(_, n)| n.parse::<u32>().ok())
        .unwrap_or(1);
    std::iter::once(base.to_owned())
        .chain((2..=last).map(|n| format!("{base}~{n}")))
        .map(|name| Path::new(FOLDER).join(format!("{name}.json")))
        .filter(|path| work.read(path).is_ok())
        .collect()
}

/// The id a proposal has when it is open again after an undo: `<id>~2`, then `<id>~3`.
/// A new id, so that its second acceptance is a decision of its own in the log.
pub(crate) fn next_id(id: &str) -> String {
    match id
        .rsplit_once('~')
        .and_then(|(base, n)| Some((base, n.parse::<u32>().ok()?)))
    {
        Some((base, n)) => format!("{base}~{}", n + 1),
        None => format!("{id}~2"),
    }
}

#[cfg(test)]
mod tests {
    use super::{keep, next_id, restore};
    use crate::base::error::EngineError;
    use crate::store::{self, Directory, Store};

    #[test]
    fn a_reopened_proposal_gets_the_next_revision_of_its_id() {
        assert_eq!(next_id("abc-123"), "abc-123~2");
        assert_eq!(next_id("abc-123~2"), "abc-123~3");
    }

    #[test]
    fn an_acceptance_is_taken_back_only_while_the_file_holds_what_it_wrote()
    -> Result<(), Box<dyn std::error::Error>> {
        let folder = tempfile::tempdir()?;
        let path = folder.path().join("raiz.md");
        std::fs::write(&path, "nuevo")?;
        let work = Directory::open(folder.path())?;
        let mut store = Store::default();
        keep(
            &mut store,
            &work,
            "p1",
            "raiz.md",
            "viejo",
            &store::hash(b"nuevo"),
        )?;
        std::fs::write(&path, "otro")?;
        assert!(matches!(
            restore(&mut store, &work, "p1"),
            Err(EngineError::ExternalEditConflict)
        ));
        assert_eq!(
            std::fs::read_to_string(&path)?,
            "otro",
            "a changed file is left alone"
        );
        std::fs::write(&path, "nuevo")?;
        assert_eq!(restore(&mut store, &work, "p1")?, "raiz.md");
        assert_eq!(std::fs::read_to_string(&path)?, "viejo");
        assert!(
            restore(&mut store, &work, "p1").is_err(),
            "an undo is taken once"
        );
        Ok(())
    }
}

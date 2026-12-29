//! The pre-image of an accepted proposal, kept so that the author can take the acceptance back while the file
//! still holds exactly what the acceptance wrote. Everything goes through the store; nothing is deleted.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::EngineError;
use crate::store::{self, Directory, Store, review::Sidecar};

const FOLDER: &str = ".vivarium/proposals/undo";

#[derive(Serialize, Deserialize)]
struct PreImage {
    /// The work-relative file the acceptance wrote.
    target: String,
    /// What the file held before.
    before: String,
    /// The hash of what the acceptance wrote.
    after: String,
    /// Taken back already.
    #[serde(default)]
    used: bool,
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
    };
    file.save(store, &data).map_err(EngineError::from)
}

/// The file a kept pre-image is of.
pub(crate) fn target(work: &Directory, id: &str) -> Result<String, EngineError> {
    file(work, id)?
        .decode::<PreImage>()?
        .map(|data| data.target)
        .ok_or_else(|| EngineError::NotFound(id.to_owned()))
}

/// The file a kept pre-image is of, while the file still holds exactly what the acceptance wrote.
pub(crate) fn stands(work: &Directory, id: &str) -> Option<String> {
    let data = file(work, id)
        .ok()?
        .decode::<PreImage>()
        .ok()?
        .filter(|data| !data.used)?;
    let current = work.read(Path::new(&data.target)).ok()?;
    (store::hash(&current) == data.after).then_some(data.target)
}

/// Puts the pre-image back, only when the file still holds exactly what the acceptance wrote.
/// Returns the file's work-relative path.
pub(crate) fn restore(
    store: &mut Store,
    work: &Directory,
    id: &str,
) -> Result<String, EngineError> {
    let mut file = file(work, id)?;
    let mut data = file
        .decode::<PreImage>()?
        .filter(|data| !data.used)
        .ok_or_else(|| EngineError::NotFound(id.to_owned()))?;
    let current = work.read(Path::new(&data.target))?;
    if store::hash(&current) != data.after {
        return Err(EngineError::ExternalEditConflict);
    }
    store
        .write_proposal(
            work,
            Path::new(&data.target),
            data.before.as_bytes(),
            Some(&data.after),
        )
        .map_err(|_| EngineError::ExternalEditConflict)?;
    data.used = true;
    file.save(store, &data)?;
    Ok(data.target)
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
    use crate::error::EngineError;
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

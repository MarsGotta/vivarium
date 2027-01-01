//! What the domain knows of its maps.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use vivarium_core::order_between;

use crate::base::error::EngineError;
use crate::store::Directory;
use crate::store::review::MENTION_DISMISSALS;
use crate::store::stamps::{FileStamp, file_stamp};
use crate::story::index::{Placement, Timeline};

/// The order that puts the event before `before`, or after every placed event when there is none.
pub(crate) fn arranged_order(
    timeline: &Timeline,
    event_id: &str,
    before: Option<&str>,
) -> Result<i64, EngineError> {
    let event = timeline
        .events
        .iter()
        .find(|event| event.root.id == event_id)
        .ok_or_else(|| EngineError::NotFound(event_id.to_owned()))?;
    if event.placement == Placement::Words {
        return Err(EngineError::Invalid(
            "the words of this event already place it".to_owned(),
        ));
    }
    let others: Vec<_> = timeline
        .events
        .iter()
        .filter(|other| other.root.id != event_id)
        .collect();
    let at = match before {
        Some(id) => others
            .iter()
            .position(|other| other.root.id == id)
            .ok_or_else(|| EngineError::NotFound(id.to_owned()))?,
        None => others.len(),
    };
    let after = others.get(at).and_then(|other| other.order);
    let previous = others[..at].iter().rev().find_map(|other| other.order);
    Ok(order_between(previous, after))
}

#[derive(PartialEq, Eq)]
pub(crate) struct MapSources(BTreeMap<PathBuf, FileStamp>);

impl MapSources {
    pub(crate) fn read(work: &Directory) -> Self {
        let mut sources = Self(BTreeMap::new());
        sources.scan(work, Path::new("roots"));
        sources.scan(work, Path::new("branches"));
        sources.record(work, PathBuf::from("index.md"));
        sources.record(work, Path::new(".vivarium").join(MENTION_DISMISSALS));
        sources
    }

    fn scan(&mut self, work: &Directory, folder: &Path) {
        for (name, directory) in work.entries(folder).unwrap_or_default() {
            if name.to_str().is_none_or(|name| name.starts_with('.')) {
                continue;
            }
            let path = folder.join(name);
            if directory {
                self.scan(work, &path);
            } else if path.extension().is_some_and(|ext| ext == "md") {
                self.record(work, path);
            }
        }
    }

    fn record(&mut self, work: &Directory, path: PathBuf) {
        // Asked several times a second: the state of the file is enough, without opening it.
        if let Ok(metadata) = std::fs::symlink_metadata(work.path().join(&path))
            && metadata.is_file()
        {
            self.0.insert(path, file_stamp(&metadata));
        }
    }
}

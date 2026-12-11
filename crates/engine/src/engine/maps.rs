use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

use crate::{
    EngineError,
    index::{MapView, read_map},
    store::{Directory, review::MENTION_DISMISSALS},
};

use super::{
    Engine, lock,
    mentions::{FileStamp, file_stamp},
};

impl Engine {
    /// Reads the indexed relationships and appearances for the work or one grouping branch.
    ///
    /// # Errors
    /// If the work or the requested scope cannot be read.
    pub fn work_map(
        &self,
        work_id: &str,
        group: Option<&str>,
        current: Option<&str>,
    ) -> Result<MapView, EngineError> {
        let (space, work) = {
            let state = lock(&self.state);
            (state.root()?.to_owned(), state.work(work_id)?)
        };
        let watching = lock(&self.mention_work).clone();
        if let Some(watching) = watching.filter(|watching| watching.directory.path() == work) {
            watching.watch_map();
        }
        read_map(&space, &work, &self.kit, &self.root_types, group, current)
    }
}

#[derive(PartialEq, Eq)]
pub(super) struct MapSources(BTreeMap<PathBuf, FileStamp>);

impl MapSources {
    pub(super) fn read(work: &Directory) -> Self {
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
        if let Ok(metadata) = work.open_regular(&path).and_then(|file| file.metadata()) {
            self.0.insert(path, file_stamp(&metadata));
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{fs, sync::mpsc};

    use super::*;

    const GROUP: &str = "branches/setup/branch.md";

    #[test]
    fn maps_2_counts_prose_in_the_levels_declared_by_another_work()
    -> Result<(), Box<dyn std::error::Error>> {
        let space = tempfile::tempdir()?;
        fs::write(space.path().join("vivarium.yml"), "")?;
        write_manual(&space.path().join("manual"))?;
        let (events, _inbox) = mpsc::channel();
        let engine = Engine::start(events, String::new)?;
        engine.open_space(space.path());
        engine.open_work("manual")?;

        let map = engine.work_map("manual", Some(GROUP), None)?;
        assert_eq!(map.groups[0].label, "Setup");
        assert_eq!(map.nodes.len(), 1);
        assert_eq!(map.nodes[0].root.name, "Fuse");
        assert_eq!(map.nodes[0].mentions, 1);
        Ok(())
    }

    fn write_manual(work: &Path) -> std::io::Result<()> {
        fs::create_dir_all(work.join("roots/glossary"))?;
        fs::create_dir_all(work.join("branches/setup"))?;
        for (path, source) in [
            (
                "index.md",
                "---\nokf_version: \"0.3\"\ntitle: Guide\nx-vivarium-kit: workshop-manual\n---\n",
            ),
            (
                "roots/glossary/fuse.md",
                "---\ntype: Term\ntitle: Fuse\n---\n",
            ),
            (
                "roots/glossary/relay.md",
                "---\ntype: Term\ntitle: Relay\n---\n",
            ),
            (
                GROUP,
                "---\ntype: Branch\nx-vivarium-level: chapter\ntitle: Setup\n---\n",
            ),
            (
                "branches/setup/safety.md",
                "---\ntype: Branch\nx-vivarium-level: section\nstatus: stable\n---\n\nCheck the fuse.\n",
            ),
        ] {
            fs::write(work.join(path), source)?;
        }
        Ok(())
    }
}

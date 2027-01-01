//! What is kept of the opened work and the thread that watches it: the names its roots go by, the mentions, and the readings
//! of the whole work that stand until a file changes.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::engine::{Engine, EngineEvent, State};
use crate::kit::templates::{self, root_types_of};
use crate::roots::concepts::KEPT_ALIASES;
use crate::roots::event::RootsEvent;
use crate::roots::payload::RootCatalogue;
use crate::roots::{self, RootNames};
use crate::store;
use crate::store::index::Cache;
use crate::store::stamps::{FileStamp, file_stamp};
use crate::story::continuity::LinkFile;
use crate::story::discoveries::Discoveries;
use crate::story::event::StoryEvent;
use crate::story::functions::StoryFunctions;
use crate::story::index::{HealthFinding, HealthIndex, Mentions, WorkMetrics};
use crate::story::kept_reads::{Kept, Sources};
use crate::story::maps::MapSources;
use crate::story::setups::StorySetups;

impl Engine {
    /// The state on disk of what the readings of the whole work come from, and the day they were made.
    pub(crate) fn work_sources(&self, open: &Work, mut also: Vec<String>) -> Sources {
        let space = self.root().unwrap_or_default();
        also.push(self.today());
        Sources::read(&space, open.directory.path(), also)
    }

    pub(crate) fn index_work(&self, id: &str) -> Result<Arc<Work>, EngineError> {
        lock(&self.mention_work)
            .as_ref()
            .filter(|work| work.id == id && work.directory.is_current())
            .cloned()
            .ok_or_else(|| EngineError::NotFound(id.to_owned()))
    }

    pub(crate) fn root_names(&self, path: &Path) -> Result<Arc<RootNames>, EngineError> {
        let work = lock(&self.mention_work)
            .clone()
            .filter(|work| work.directory.path() == path);
        if let Some(names) = work.and_then(|work| lock(&work.rules).names.clone()) {
            return Ok(names);
        }
        roots::catalogue(path, &root_types_of(path))
            .map(|catalogue| Arc::new(RootNames::new(catalogue)))
    }

    /// Tells the page of the open root at what revision Vivarium left its file, which only the page can compare with its own.
    pub(crate) fn tell_the_page(&self, state: &State) {
        let Some(open) = &state.open_root else {
            return;
        };
        if let Some(revision) = state.store.left_at(&open.path()) {
            self.tell(RootsEvent::Written {
                root: open.id().to_owned(),
                revision: revision.to_owned(),
            });
        }
    }

    /// Tells the screens what a write may have changed: the page of the open root, the names the texts mention and the map.
    pub(crate) fn refresh_mentions(&self, work: &Path, work_id: &str) {
        self.tell_the_page(&self.state());
        let watched = lock(&self.mention_work)
            .clone()
            .filter(|watched| watched.directory.path() == work);
        let Some(watched) = watched else {
            return;
        };
        if watched.refresh(&self.events) {
            self.tell(StoryEvent::MentionRules(work_id.to_owned()));
        }
        // What the author just wrote may draw a new line, so the open map need not wait for the next look.
        if watched.map_changed() {
            self.tell(StoryEvent::Graph(work_id.to_owned()));
        }
    }
}

const POLL: Duration = Duration::from_millis(650);
/// How many looks go by for one at everything the readings come from, which walks the whole work.
const WHOLE_EVERY: u32 = 3;
pub(crate) type CurrentWork = Arc<Mutex<Option<Arc<Work>>>>;

pub(crate) struct Work {
    pub(super) id: String,
    pub(crate) directory: store::Directory,
    space: PathBuf,
    /// What the readings of the whole work came from at the last look, taken first when the work is opened.
    seen: Mutex<Sources>,
    rules: Mutex<Rules>,
    pub(super) health: Mutex<HealthIndex>,
    map_sources: Mutex<Option<MapSources>>,
    /// The work's files with links that lead nowhere, as last read, and the stamps of the files they were read from.
    links: Mutex<Option<(Stamps, Vec<LinkFile>)>>,
    /// What the screens ask about the whole work, kept until one of its files changes.
    pub(crate) kept: KeptReads,
}

#[derive(Default)]
pub(crate) struct KeptReads {
    pub(super) metrics: Kept<WorkMetrics>,
    pub(super) findings: Kept<Vec<HealthFinding>>,
    pub(crate) functions: Kept<StoryFunctions>,
    pub(crate) setups: Kept<StorySetups>,
    pub(crate) discoveries: Kept<Discoveries>,
}

/// The stamps of a work's Markdown files, by path; a file that could not be stamped has none.
type Stamps = Vec<(PathBuf, Option<FileStamp>)>;

#[derive(Default)]
struct Rules {
    stamps: Vec<(PathBuf, FileStamp)>,
    /// The list of the roots as the last reading had it: what the windows that show it have heard of.
    listed: Option<RootCatalogue>,
    names: Option<Arc<RootNames>>,
    mentions: Option<Arc<Mentions>>,
}

impl Work {
    pub(crate) fn new(id: &str, space: &Path, directory: store::Directory) -> Arc<Self> {
        Arc::new(Self {
            id: id.to_owned(),
            seen: Mutex::new(sources_of(space, &directory)),
            space: space.to_owned(),
            directory,
            rules: Mutex::default(),
            map_sources: Mutex::default(),
            health: Mutex::default(),
            links: Mutex::default(),
            kept: KeptReads::default(),
        })
    }

    /// The files with links that lead nowhere: read again only when a Markdown file of the work changed, came or went, so
    /// that asking often costs a look at the folder and not a reading of every file.
    pub(super) fn links(
        &self,
        stamps: Stamps,
        read: impl FnOnce() -> Vec<LinkFile>,
    ) -> Vec<LinkFile> {
        let mut kept = lock(&self.links);
        if let Some((seen, files)) = kept.as_ref()
            && *seen == stamps
        {
            return files.clone();
        }
        let files = read();
        *kept = Some((stamps, files.clone()));
        files
    }

    pub(crate) fn watch_map(&self) {
        lock(&self.map_sources).get_or_insert_with(|| MapSources::read(&self.directory));
    }

    pub(crate) fn map_changed(&self) -> bool {
        let mut sources = lock(&self.map_sources);
        let Some(previous) = sources.as_mut() else {
            return false;
        };
        let current = MapSources::read(&self.directory);
        let changed = *previous != current;
        *previous = current;
        changed
    }

    /// The same work opened again: its list and its readings are still compared with what was last heard of them.
    pub(crate) fn takes_over(&self, before: &Work) {
        if before.directory.path() == self.directory.path() {
            lock(&self.rules).listed = lock(&before.rules).listed.clone();
            lock(&self.seen).clone_from(&lock(&before.seen));
        }
    }

    /// Whether what the health, the metrics and the story's checks come from changed since the last look. No screen has to
    /// ask again while nothing did.
    fn readings_changed(&self) -> bool {
        let now = sources_of(&self.space, &self.directory);
        let mut seen = lock(&self.seen);
        let changed = *seen != now;
        *seen = now;
        changed
    }

    fn poll(&self, events: &Sender<EngineEvent>, whole: bool) -> bool {
        let told = |event: StoryEvent| events.send(event.into()).is_ok();
        (!self.refresh(events) || told(StoryEvent::MentionRules(self.id.clone())))
            && (!self.map_changed() || told(StoryEvent::Graph(self.id.clone())))
            && (!(whole && self.readings_changed()) || told(StoryEvent::Readings(self.id.clone())))
    }

    pub(crate) fn snapshot(&self) -> Option<Arc<Mentions>> {
        lock(&self.rules).mentions.clone()
    }

    fn stamps(&self) -> Result<Vec<(PathBuf, FileStamp)>, EngineError> {
        let work = self.directory.path();
        let mut paths = roots::root_files(work)?;
        paths.push(
            work.join(".vivarium")
                .join(store::review::MENTION_DISMISSALS),
        );
        // The aliases the author kept in Salud decide which aliases count, and so does which kinds of root are people.
        paths.push(work.join(KEPT_ALIASES));
        let kinds = templates::kind_files(&self.directory);
        paths.extend(kinds.iter().map(|file| work.join(file)));
        // A group is in the list from the moment its folder is named, before any root is in it.
        let groups = roots::group_files(&self.directory);
        paths.extend(groups.iter().map(|file| work.join(file)));
        paths.sort_unstable();
        Ok(paths
            .into_iter()
            .filter_map(|path| {
                let metadata = fs::symlink_metadata(&path).ok()?;
                Some((path, file_stamp(&metadata)))
            })
            .collect())
    }

    /// Only the watcher reads changed rules. Editor requests take the current immutable snapshot. What the reading finds
    /// changed in the list of roots is told to `events`; true when the names or the mentions are others.
    pub(crate) fn refresh(&self, events: &Sender<EngineEvent>) -> bool {
        let Ok(stamps) = self.stamps() else {
            return false;
        };
        let Some((before, catalogue, mentions)) = self.read_rules(&stamps) else {
            return false;
        };
        if !self.stamps().is_ok_and(|after| after == stamps) {
            return false;
        }
        let mut rules = lock(&self.rules);
        if rules.stamps != before {
            return false;
        }
        // Told while the lock is held, so that an older reading is never heard after a newer one.
        let news = (rules.listed.as_ref())
            .and_then(|heard| RootsEvent::of_the_list(&self.id, heard, &catalogue));
        if let Some(news) = news {
            // Nobody to tell is the app on its way out.
            let _ = events.send(news.into());
        }
        let names = Arc::new(RootNames::new(catalogue.clone()));
        rules.listed = Some(catalogue);
        let names_changed = rules.names.as_ref().is_none_or(|old| {
            old.entries() != names.entries() || old.former().entries() != names.former().entries()
        });
        rules.names = Some(names);
        if mentions.is_some() {
            rules.stamps = stamps;
        }
        let previous = rules.mentions.as_deref().map(Mentions::fingerprint);
        let mentions_changed = previous != mentions.as_deref().map(Mentions::fingerprint);
        rules.mentions = mentions;
        names_changed || mentions_changed
    }

    fn read_rules(&self, stamps: &[(PathBuf, FileStamp)]) -> Option<ReadRules> {
        let before = {
            let rules = lock(&self.rules);
            if rules.mentions.is_some() && rules.stamps == stamps {
                return None;
            }
            rules.stamps.clone()
        };
        let work = self.directory.path();
        let catalogue = roots::catalogue(work, &templates::root_types_of(work)).ok()?;
        let names = Arc::new(RootNames::new(catalogue.clone()));
        let mentions = Mentions::read_at(self.directory.clone(), names)
            .ok()
            .map(Arc::new);
        Some((before, catalogue, mentions))
    }
}

/// The files of the work and of the space, and the index, which says whether it is behind them.
fn sources_of(space: &Path, work: &store::Directory) -> Sources {
    Sources::read(space, work.path(), Cache::state(work))
}

type ReadRules = (
    Vec<(PathBuf, FileStamp)>,
    RootCatalogue,
    Option<Arc<Mentions>>,
);

pub(crate) fn watch(events: Sender<EngineEvent>) -> io::Result<CurrentWork> {
    let current = CurrentWork::default();
    let weak = Arc::downgrade(&current);
    thread::Builder::new()
        .name("vivarium-mention-rules".to_owned())
        .spawn(move || {
            for look in (1..=WHOLE_EVERY).cycle() {
                thread::sleep(POLL);
                let Some(current) = weak.upgrade() else {
                    return;
                };
                let work = lock(&current).clone();
                if work.is_some_and(|work| !work.poll(&events, look == WHOLE_EVERY)) {
                    return;
                }
            }
        })?;
    Ok(current)
}

#[cfg(test)]
mod tests {
    use super::*;

    type Test = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn a_work_says_when_what_its_readings_come_from_changed() -> Test {
        let space = tempfile::tempdir()?;
        let folder = space.path().join("tidewater");
        fs::create_dir_all(folder.join("branches"))?;
        fs::write(folder.join("index.md"), "# Tidewater\n")?;
        fs::write(folder.join("branches/lighthouse.png"), "picture")?;
        let work = Work::new("tidewater", space.path(), store::Directory::open(&folder)?);
        assert!(!work.readings_changed(), "nothing changed since it opened");

        // A picture deleted outside, which changes no text.
        fs::remove_file(folder.join("branches/lighthouse.png"))?;
        assert!(work.readings_changed());
        assert!(!work.readings_changed(), "it is said once");

        fs::create_dir_all(space.path().join(".vivarium/cache/thumbs"))?;
        fs::write(space.path().join(".vivarium/cache/thumbs/a.png"), "small")?;
        assert!(!work.readings_changed(), "a thumbnail is no source");
        Ok(())
    }

    #[test]
    fn a_work_opened_again_says_what_changed_since_the_last_look_of_the_one_before() -> Test {
        let space = tempfile::tempdir()?;
        let folder = space.path().join("tidewater");
        fs::create_dir_all(&folder)?;
        fs::write(folder.join("index.md"), "# Tidewater\n")?;
        let open = || store::Directory::open(&folder);
        let first = Work::new("tidewater", space.path(), open()?);

        // What Vivarium itself wrote before it opened the work again, which no later look finds new.
        fs::write(folder.join("species.md"), "# Levels\n")?;
        let again = Work::new("tidewater", space.path(), open()?);
        again.takes_over(&first);
        assert!(again.readings_changed());
        assert!(!again.readings_changed(), "it is said once");
        Ok(())
    }
}

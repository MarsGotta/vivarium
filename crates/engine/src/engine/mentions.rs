use std::{
    fs::{self, Metadata},
    io,
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, mpsc::Sender},
    thread,
    time::Duration,
};

use crate::{
    EngineError, EngineEvent, MentionDraft, MentionMark, MentionParagraph, RelationScenes,
    RootMentions, TogetherMember,
    decisions::PlaceKind,
    index::{DraftBranch, HealthIndex, Mentions, Relation, told_rich},
    payload::RootType,
    roots::{self, RootNames},
    store::{self, index::Cache},
};

use super::{
    Engine,
    kept_reads::{Kept, Sources},
    lock,
    maps::MapSources,
};

impl Engine {
    /// Finds appearances in changed editor paragraphs without saving any of the prose.
    ///
    /// # Errors
    /// If this is no longer the open branch or the work's roots cannot be read.
    pub fn branch_mentions(
        &self,
        work_id: &str,
        branch_id: &str,
        paragraphs: Vec<MentionParagraph>,
    ) -> Result<Vec<MentionMark>, EngineError> {
        let document = {
            let state = lock(&self.state);
            state
                .open
                .as_ref()
                .filter(|open| open.work_id == work_id && open.branch_id == branch_id)
                .ok_or_else(|| EngineError::NotFound(branch_id.to_owned()))?
                .document
                .clone()
        };
        let work = lock(&self.mention_work)
            .clone()
            .filter(|work| work.id == work_id);
        let snapshot = work.as_ref().and_then(|work| work.snapshot());
        let paragraphs = told_rich(paragraphs, &document);
        Ok(snapshot.map_or_else(Vec::new, |mentions| {
            mentions.marks(branch_id, &paragraphs, &document)
        }))
    }

    /// Lists the appearances of a root in the current work.
    ///
    /// # Errors
    /// If the work or its root data cannot be read.
    pub fn root_mentions(
        &self,
        work_id: &str,
        root_id: &str,
        draft: Option<MentionDraft>,
    ) -> Result<RootMentions, EngineError> {
        let (space, work, base) = {
            let state = lock(&self.state);
            let base = draft.as_ref().and_then(|draft| {
                state
                    .open
                    .as_ref()
                    .filter(|open| {
                        open.work_id == work_id
                            && open.branch_id == draft.branch_id
                            && open.hash == draft.revision
                    })
                    .map(|open| open.document.clone())
            });
            (state.root()?.to_owned(), state.work(work_id)?, base)
        };
        let draft = draft
            .zip(base)
            .map(|(draft, document)| DraftBranch::new(draft, &document));
        self.refresh_mentions(&work, work_id);
        let names = self.root_names(&work)?;
        Mentions::read(&work, names)
            .map(|mentions| mentions.report(&space, &self.work_kit(&work), root_id, draft.as_ref()))
    }

    /// Lists the scenes where a relationship happens: the ones that name both of its members, by name
    /// or alias, in every part in reading order. A root that is not a relationship happens nowhere.
    ///
    /// # Errors
    /// If the work or its root data cannot be read.
    pub fn relation_scenes(
        &self,
        work_id: &str,
        root_id: &str,
    ) -> Result<RelationScenes, EngineError> {
        let (space, work) = {
            let state = lock(&self.state);
            (state.root()?.to_owned(), state.work(work_id)?)
        };
        self.refresh_mentions(&work, work_id);
        let directory = store::Directory::open(&work)?;
        let types = &self.root_types_for(&work);
        let catalogue = roots::catalogue(&work, types)?;
        let relation = roots::live_id(&directory, root_id)
            .zip(crate::kit::preparation(self.kit_for(&work)))
            .and_then(|(id, config)| {
                roots::relation_pairs(&directory, types, &config)
                    .into_iter()
                    .find(|(found, _)| *found == id)
            })
            .and_then(|(id, members)| Relation::new(&id, &members));
        let Some(relation) = relation else {
            return Ok(RelationScenes::empty(Vec::new(), None));
        };
        let members = relation
            .members
            .iter()
            .map(|id| {
                let root = catalogue.roots.iter().find(|root| root.id == *id);
                TogetherMember {
                    id: id.clone(),
                    name: root.map_or_else(|| id.clone(), |root| root.name.clone()),
                    picture: root.and_then(|root| root.picture.clone()),
                }
            })
            .collect();
        let names = self.root_names(&work)?;
        Ok(Mentions::read(&work, names)?.together(
            &space,
            &self.work_kit(&work),
            &relation,
            members,
        ))
    }

    /// Reads the open work's consistency and craft measurements.
    ///
    /// # Errors
    /// If the work or its root data cannot be read.
    pub fn work_metrics(
        &self,
        work_id: &str,
        draft: Option<crate::MetricsDraft>,
    ) -> Result<crate::WorkMetrics, EngineError> {
        let open = self.index_work(work_id)?;
        let draft = draft.and_then(|draft| self.compose_metrics_draft(work_id, draft));
        // What she is still writing is not in a file: that count is hers alone and is not kept.
        if draft.is_some() {
            return self.read_metrics(&open, draft.as_ref());
        }
        let sources = || self.work_sources(&open, Vec::new());
        open.kept
            .metrics
            .get(sources, || self.read_metrics(&open, None))
    }

    /// The state on disk of what the readings of the whole work come from, and the day they were made.
    pub(super) fn work_sources(&self, open: &Work, mut also: Vec<String>) -> Sources {
        let space = self.root().unwrap_or_default();
        also.push(self.today());
        Sources::read(&space, open.directory.path(), also)
    }

    fn read_metrics(
        &self,
        open: &Work,
        draft: Option<&(String, String, vivarium_core::Document)>,
    ) -> Result<crate::WorkMetrics, EngineError> {
        let space = self.root()?;
        let catalogue = roots::catalogue(open.directory.path(), &open.types)?;
        let names = Arc::new(RootNames::new(catalogue.clone()));
        let index = Mentions::read_at(open.directory.clone(), names)?;
        let overlay = draft.map(|(id, base, document)| (id.as_str(), base.as_str(), document));
        let tracked = self.crutch_words(None)?;
        let kit = self.work_kit(open.directory.path());
        Ok(index.metrics(&space, &kit, catalogue, overlay, &tracked))
    }

    /// Sets aside something of Métricas, or takes it back, in the work's own file.
    ///
    /// # Errors
    /// If the work is not there or the file cannot be written.
    pub fn set_metrics_aside(
        &self,
        work_id: &str,
        change: crate::AsideChange,
    ) -> Result<(), EngineError> {
        let mut state = lock(&self.state);
        let directory = crate::store::Directory::open(&state.work(work_id)?)?;
        crate::metrics_aside::change(&mut state.store, &directory, change)
    }

    fn compose_metrics_draft(
        &self,
        work_id: &str,
        draft: crate::MetricsDraft,
    ) -> Option<(String, String, vivarium_core::Document)> {
        let document = {
            let state = lock(&self.state);
            let open = state.open.as_ref().filter(|open| {
                open.work_id == work_id
                    && open.branch_id == draft.branch_id
                    && open.hash == draft.base
            })?;
            open.document.clone()
        };
        let edits = draft.edits.into_iter().map(super::edit).collect::<Vec<_>>();
        let composed = document.compose(&edits).ok()?;
        Some((draft.branch_id, draft.base, composed))
    }

    /// Reads the current health findings for the open work.
    ///
    /// # Errors
    /// If the work or its root index cannot be read.
    pub fn project_health(&self, work_id: &str) -> Result<Vec<crate::HealthFinding>, EngineError> {
        let Ok(open) = self.index_work(work_id) else {
            let findings = self.with_missing_covers(work_id, self.read_health(work_id)?)?;
            return Ok(self.with_unreadable_notes(work_id, findings));
        };
        // What the index holds decides whether it is behind the files.
        let sources = || self.work_sources(&open, Cache::state(&open.directory));
        let findings = open
            .kept
            .findings
            .get(sources, || self.read_health(work_id))?;
        let findings = self.with_unreadable(work_id, self.with_missing_covers(work_id, findings)?);
        Ok(self.with_unreadable_notes(work_id, findings))
    }

    /// Adds the notes of the notebook that cannot be read, which no index keeps.
    fn with_unreadable_notes(
        &self,
        work_id: &str,
        mut findings: Vec<crate::HealthFinding>,
    ) -> Vec<crate::HealthFinding> {
        let notes = || -> Result<_, EngineError> {
            let path = self.work(work_id)?;
            let config = self.notebook_config(&path)?;
            let work = store::Directory::open(&path)?;
            Ok(crate::notebook::unreadable_notes(&work, &config))
        };
        for note in notes().unwrap_or_default() {
            let said = findings.iter().any(|found| {
                matches!(found, crate::HealthFinding::Unreadable { id, .. } if *id == note.id)
            });
            if !said {
                findings.push(crate::HealthFinding::Unreadable {
                    place: PlaceKind::Entry,
                    id: note.id,
                    title: note.title,
                });
            }
        }
        findings
    }

    /// Adds the header images that parts name and that are not there. It is asked of the disk every time: a picture deleted outside
    /// changes no text, so nothing the index keeps would tell.
    fn with_missing_covers(
        &self,
        work_id: &str,
        mut findings: Vec<crate::HealthFinding>,
    ) -> Result<Vec<crate::HealthFinding>, EngineError> {
        let work = self.work(work_id)?;
        let directory = store::Directory::open(&work)?;
        let nodes = crate::tree::scan_open(&directory, &self.work_kit(&work));
        findings.extend(
            nodes
                .into_iter()
                .filter(|node| super::part_cover::cover_is_missing(&directory, &node.id))
                .map(|node| crate::HealthFinding::MissingCover {
                    branch_id: node.id,
                    title: node.label,
                }),
        );
        Ok(findings)
    }

    fn read_health(&self, work_id: &str) -> Result<Vec<crate::HealthFinding>, EngineError> {
        let mut findings = match self.index_work(work_id) {
            Ok(open) => {
                let mut findings = lock(&open.health).query(&open.directory, &open.types)?;
                let stale = self.stale_branches(&open).unwrap_or_default();
                if !stale.is_empty() {
                    findings.push(crate::HealthFinding::IndexStale {
                        branches: u32::try_from(stale.len()).unwrap_or(u32::MAX),
                    });
                }
                findings
            }
            // A tree that is not open is read as it is on disk: its cache is only read while it is open.
            Err(_) => {
                let path = self.work(work_id)?;
                let directory = store::Directory::open(&path)?;
                HealthIndex::default().query(&directory, &self.root_types_for(&path))?
            }
        };
        let links = self.links_nowhere(work_id, &findings)?;
        findings.extend(links);
        Ok(findings)
    }

    /// The files of a work whose links lead nowhere, each said once: a root whose links the checks of its
    /// fields and text already name is not said again.
    fn links_nowhere(
        &self,
        work_id: &str,
        found: &[crate::HealthFinding],
    ) -> Result<Vec<crate::HealthFinding>, EngineError> {
        let root = self.root()?;
        let space = store::Directory::open(&root)?;
        let files = crate::continuity::work_files(&space, work_id);
        let stamps: Vec<_> = files
            .iter()
            .map(|file| {
                let stamp = space
                    .open_regular(file)
                    .and_then(|opened| opened.metadata());
                (file.clone(), stamp.ok().map(|meta| file_stamp(&meta)))
            })
            .collect();
        let read = || crate::continuity::links_of(&space, &root, &files);
        let linked = match self.index_work(work_id) {
            Ok(open) => open.links(stamps, read),
            Err(_) => read(),
        };
        let named: Vec<&str> = found
            .iter()
            .filter_map(|finding| match finding {
                crate::HealthFinding::BrokenLink { root_id, .. } => Some(root_id.as_str()),
                _ => None,
            })
            .collect();
        let branches = self.branch_ids(work_id, &linked)?;
        Ok(linked
            .into_iter()
            .filter(|file| !named.contains(&file.id.as_str()))
            .map(|file| crate::HealthFinding::LinksNowhere {
                opens: file.kind != PlaceKind::Branch || branches.contains(&file.id),
                place: file.kind,
                id: file.id,
                title: file.title,
                links: u32::try_from(file.problems.len()).unwrap_or(u32::MAX),
            })
            .collect())
    }

    /// The ids of the work's branches, read only when one of `files` is a branch's: what the editor can open.
    fn branch_ids(
        &self,
        work_id: &str,
        files: &[crate::continuity::LinkFile],
    ) -> Result<Vec<String>, EngineError> {
        if !files.iter().any(|file| file.kind == PlaceKind::Branch) {
            return Ok(Vec::new());
        }
        let work = self.work(work_id)?;
        Ok(crate::tree::scan(&work, &self.work_kit(&work))
            .into_iter()
            .map(|node| node.id)
            .collect())
    }

    /// Rebuilds what the index kept of the branches that changed since: its rows are forgotten and
    /// the next read makes them again from the files. Nothing of the author's is written.
    ///
    /// # Errors
    /// If the work is not the open one.
    pub fn rebuild_index(&self, work_id: &str) -> Result<(), EngineError> {
        let open = self.index_work(work_id)?;
        let space = self.root()?;
        if let (Some(stale), Some(cache)) = (
            self.stale_branches(&open),
            Cache::open(&space, &open.directory),
        ) {
            cache.forget(&stale);
        }
        Ok(())
    }

    fn stale_branches(&self, open: &Work) -> Option<Vec<String>> {
        // Asking must not make a cache that is not there, nor ask git about it.
        let cache = Cache::peek(&open.directory)?;
        Some(cache.stale_branches(&open.directory))
    }

    pub(super) fn index_work(&self, id: &str) -> Result<Arc<Work>, EngineError> {
        lock(&self.mention_work)
            .as_ref()
            .filter(|work| work.id == id && work.directory.is_current())
            .cloned()
            .ok_or_else(|| EngineError::NotFound(id.to_owned()))
    }

    pub(super) fn root_names(&self, path: &Path) -> Result<Arc<RootNames>, EngineError> {
        let work = lock(&self.mention_work)
            .clone()
            .filter(|work| work.directory.path() == path);
        if let Some(names) = work.and_then(|work| lock(&work.rules).names.clone()) {
            return Ok(names);
        }
        roots::catalogue(path, &self.root_types_for(path))
            .map(|catalogue| Arc::new(RootNames::new(catalogue)))
    }

    /// Reads the card for a preview without replacing the open root.
    ///
    /// # Errors
    /// If the work or root cannot be read.
    pub fn mention_preview(
        &self,
        work_id: &str,
        root_id: &str,
    ) -> Result<PreviewRoot, EngineError> {
        let work = self.work(work_id)?;
        let view = roots::OpenRoot::read(&work, root_id)?.view(&self.root_types_for(&work));
        let type_label = self
            .root_types_for(&work)
            .iter()
            .find(|kind| kind.id == view.summary.type_id)
            .map_or(view.summary.type_id, |kind| kind.label.clone());
        let prose = view
            .blocks
            .into_iter()
            .find_map(|block| match block {
                crate::Block::Paragraph { runs, .. } => {
                    Some(runs.into_iter().map(|run| run.text).collect())
                }
                crate::Block::Rich { .. }
                | crate::Block::Media { .. }
                | crate::Block::Fixed { .. } => None,
            })
            .unwrap_or_default();
        Ok(PreviewRoot {
            id: view.summary.id,
            picture: view.summary.picture,
            name: view.summary.name,
            type_label,
            status: view.status,
            prose,
        })
    }

    /// Remembers one dismissal at the editor's saved revision, through the store.
    ///
    /// # Errors
    /// If the occurrence disappeared, the revision changed, or the sidecar cannot be saved.
    pub fn dismiss_mention(
        &self,
        work_id: &str,
        branch_id: &str,
        revision: &str,
        mark: MentionMark,
    ) -> Result<(), EngineError> {
        let work = self.work(work_id)?;
        let names = Arc::new(RootNames::new(roots::catalogue(
            &work,
            &self.root_types_for(&work),
        )?));
        let directory = store::Directory::open(&work)?;
        self.save_dismissal(&directory, (work_id, branch_id, revision), names, &mark)?;
        self.refresh_mentions(&work, work_id);
        Ok(())
    }

    fn save_dismissal(
        &self,
        work: &store::Directory,
        editor: (&str, &str, &str),
        names: Arc<RootNames>,
        mark: &MentionMark,
    ) -> Result<(), EngineError> {
        let (work_id, branch_id, revision) = editor;
        let mut state = lock(&self.state);
        if state.work(work_id)? != work.path() {
            return Err(EngineError::ExternalEditConflict);
        }
        let _files = store::review::lock_at(work)?;
        let super::State { open, store, .. } = &mut *state;
        let open = open
            .as_ref()
            .filter(|open| {
                open.work_id == work_id && open.branch_id == branch_id && open.hash == revision
            })
            .ok_or(EngineError::ExternalEditConflict)?;
        open.read_revision(revision)?;
        Mentions::read_at(work.clone(), names)?.dismiss(store, branch_id, &open.document, mark)
    }

    pub(super) fn refresh_mentions(&self, work: &Path, work_id: &str) {
        let watched = lock(&self.mention_work)
            .clone()
            .filter(|watched| watched.directory.path() == work);
        let Some(watched) = watched else {
            return;
        };
        if watched.refresh() {
            let _ = self
                .events
                .send(EngineEvent::MentionRulesChanged(work_id.to_owned()));
        }
        // What the author just wrote may draw a new line, so the open map need not wait for the next look.
        if watched.map_changed() {
            let _ = self
                .events
                .send(EngineEvent::GraphChanged(work_id.to_owned()));
        }
    }
}

/// The readable parts of a root card used in the editor's preview.
#[derive(serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct PreviewRoot {
    /// The root's id, which its picture's link is relative to.
    pub id: String,
    /// Its picture, relative to the root file, when it has one.
    pub picture: Option<String>,
    /// The root's title.
    pub name: String,
    /// Its type name from the kit.
    pub type_label: String,
    /// The root's status.
    pub status: Option<String>,
    /// Its first prose paragraph.
    pub prose: String,
}

const POLL: Duration = Duration::from_millis(650);
pub(super) type CurrentWork = Arc<Mutex<Option<Arc<Work>>>>;

pub(super) struct Work {
    id: String,
    pub(super) directory: store::Directory,
    types: Vec<RootType>,
    rules: Mutex<Rules>,
    health: Mutex<crate::index::HealthIndex>,
    map_sources: Mutex<Option<MapSources>>,
    /// The work's files with links that lead nowhere, as last read, and the stamps of the files they were read from.
    links: Mutex<Option<(Stamps, Vec<crate::continuity::LinkFile>)>>,
    /// What the screens ask about the whole work every couple of seconds, kept until one of its files changes.
    pub(super) kept: KeptReads,
}

#[derive(Default)]
pub(super) struct KeptReads {
    metrics: Kept<crate::WorkMetrics>,
    findings: Kept<Vec<crate::HealthFinding>>,
    pub(super) functions: Kept<crate::functions::StoryFunctions>,
    pub(super) setups: Kept<crate::setups::StorySetups>,
    pub(super) discoveries: Kept<crate::discoveries::Discoveries>,
}

/// The stamps of a work's Markdown files, by path; a file that could not be stamped has none.
type Stamps = Vec<(PathBuf, Option<FileStamp>)>;

#[derive(Default)]
struct Rules {
    stamps: Vec<(PathBuf, FileStamp)>,
    names: Option<Arc<RootNames>>,
    mentions: Option<Arc<Mentions>>,
}

// Include inode and change time to catch replacements and edits that keep their modification time.
pub(crate) type FileStamp = (u64, u64, i64, i64, i64, i64);

pub(crate) fn file_stamp(meta: &Metadata) -> FileStamp {
    (
        meta.ino(),
        meta.len(),
        meta.mtime(),
        meta.mtime_nsec(),
        meta.ctime(),
        meta.ctime_nsec(),
    )
}

impl Work {
    pub(super) fn new(id: &str, directory: store::Directory, types: &[RootType]) -> Arc<Self> {
        Arc::new(Self {
            id: id.to_owned(),
            directory,
            types: types.to_vec(),
            rules: Mutex::default(),
            map_sources: Mutex::default(),
            health: Mutex::default(),
            links: Mutex::default(),
            kept: KeptReads::default(),
        })
    }

    /// The files with links that lead nowhere: read again only when a Markdown file of the work changed, came or went, so
    /// that asking often costs a look at the folder and not a reading of every file.
    fn links(
        &self,
        stamps: Stamps,
        read: impl FnOnce() -> Vec<crate::continuity::LinkFile>,
    ) -> Vec<crate::continuity::LinkFile> {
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

    pub(super) fn watch_map(&self) {
        lock(&self.map_sources).get_or_insert_with(|| MapSources::read(&self.directory));
    }

    pub(super) fn map_changed(&self) -> bool {
        let mut sources = lock(&self.map_sources);
        let Some(previous) = sources.as_mut() else {
            return false;
        };
        let current = MapSources::read(&self.directory);
        let changed = *previous != current;
        *previous = current;
        changed
    }

    fn poll(&self, events: &Sender<EngineEvent>) -> bool {
        (!self.refresh()
            || events
                .send(EngineEvent::MentionRulesChanged(self.id.clone()))
                .is_ok())
            && (!self.map_changed()
                || events
                    .send(EngineEvent::GraphChanged(self.id.clone()))
                    .is_ok())
    }

    pub(super) fn snapshot(&self) -> Option<Arc<Mentions>> {
        lock(&self.rules).mentions.clone()
    }

    fn stamps(&self) -> Result<Vec<(PathBuf, FileStamp)>, EngineError> {
        let mut paths = roots::root_files(self.directory.path())?;
        paths.push(
            self.directory
                .path()
                .join(".vivarium")
                .join(store::review::MENTION_DISMISSALS),
        );
        // The aliases the author kept in Salud decide which aliases count.
        paths.push(self.directory.path().join(crate::index::KEPT_ALIASES));
        paths.sort_unstable();
        Ok(paths
            .into_iter()
            .filter_map(|path| {
                let metadata = fs::symlink_metadata(&path).ok()?;
                Some((path, file_stamp(&metadata)))
            })
            .collect())
    }

    /// Only the watcher reads changed rules. Editor requests take the current immutable snapshot.
    pub(super) fn refresh(&self) -> bool {
        let Ok(stamps) = self.stamps() else {
            return false;
        };
        let Some((before, names, mentions)) = self.read_rules(&stamps) else {
            return false;
        };
        if !self.stamps().is_ok_and(|after| after == stamps) {
            return false;
        }
        let mut rules = lock(&self.rules);
        if rules.stamps != before {
            return false;
        }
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
        let catalogue = roots::catalogue(self.directory.path(), &self.types).ok()?;
        let names = Arc::new(RootNames::new(catalogue));
        let mentions = Mentions::read_at(self.directory.clone(), names.clone())
            .ok()
            .map(Arc::new);
        Some((before, names, mentions))
    }
}

type ReadRules = (
    Vec<(PathBuf, FileStamp)>,
    Arc<RootNames>,
    Option<Arc<Mentions>>,
);

pub(super) fn watch(events: Sender<EngineEvent>) -> io::Result<CurrentWork> {
    let current = CurrentWork::default();
    let weak = Arc::downgrade(&current);
    thread::Builder::new()
        .name("vivarium-mention-rules".to_owned())
        .spawn(move || {
            loop {
                thread::sleep(POLL);
                let Some(current) = weak.upgrade() else {
                    return;
                };
                let work = lock(&current).clone();
                if work.is_some_and(|work| !work.poll(&events)) {
                    return;
                }
            }
        })?;
    Ok(current)
}

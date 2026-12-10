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
    EngineError, EngineEvent, MentionDraft, MentionMark, MentionParagraph, RootMentions,
    index::{DraftBranch, Mentions},
    payload::RootType,
    roots::{self, RootNames},
    store,
};

use super::{Engine, lock};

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
            .map(|mentions| mentions.report(&space, &self.kit, root_id, draft.as_ref()))
    }

    pub(super) fn root_names(&self, path: &Path) -> Result<Arc<RootNames>, EngineError> {
        let work = lock(&self.mention_work)
            .clone()
            .filter(|work| work.path == path);
        if let Some(names) = work.and_then(|work| lock(&work.rules).names.clone()) {
            return Ok(names);
        }
        roots::catalogue(path, self.root_types_for(path))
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
        let view = roots::OpenRoot::read(&work, root_id)?.view(self.root_types_for(&work));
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
                crate::Block::Fixed { .. } => None,
            })
            .unwrap_or_default();
        Ok(PreviewRoot {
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
            self.root_types_for(&work),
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
            .filter(|watched| watched.path == work);
        if let Some(watched) = watched
            && watched.refresh()
        {
            let _ = self
                .events
                .send(EngineEvent::MentionRulesChanged(work_id.to_owned()));
        }
    }
}

/// The readable parts of a root card used in the editor's preview.
#[derive(serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct PreviewRoot {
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
    path: PathBuf,
    types: Vec<RootType>,
    rules: Mutex<Rules>,
}

#[derive(Default)]
struct Rules {
    stamps: Vec<(PathBuf, FileStamp)>,
    names: Option<Arc<RootNames>>,
    mentions: Option<Arc<Mentions>>,
}

// Include inode and change time to catch replacements and edits that keep their modification time.
type FileStamp = (u64, u64, i64, i64, i64, i64);

fn file_stamp(meta: &Metadata) -> FileStamp {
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
    pub(super) fn new(id: &str, path: &Path, types: &[RootType]) -> Arc<Self> {
        Arc::new(Self {
            id: id.to_owned(),
            path: path.to_owned(),
            types: types.to_vec(),
            rules: Mutex::default(),
        })
    }

    pub(super) fn snapshot(&self) -> Option<Arc<Mentions>> {
        lock(&self.rules).mentions.clone()
    }

    fn stamps(&self) -> Result<Vec<(PathBuf, FileStamp)>, EngineError> {
        let mut paths = roots::root_files(&self.path)?;
        paths.push(
            self.path
                .join(".vivarium")
                .join(store::review::MENTION_DISMISSALS),
        );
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
        let names_changed = rules
            .names
            .as_ref()
            .is_none_or(|old| old.entries() != names.entries());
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
        let catalogue = roots::catalogue(&self.path, &self.types).ok()?;
        let names = Arc::new(RootNames::new(catalogue));
        let mentions = Mentions::read(&self.path, names.clone()).ok().map(Arc::new);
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
                if let Some(work) = work
                    && work.refresh()
                    && events
                        .send(EngineEvent::MentionRulesChanged(work.id.clone()))
                        .is_err()
                {
                    return;
                }
            }
        })?;
    Ok(current)
}

use std::path::Path;

use vivarium_core::GoesOut;

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::base::trouble_log::{Level, Line, gave_up, note};
use crate::documents::outline_views;
use crate::engine::{Engine, State};
use crate::kit::files::KitFiles;
use crate::kit::payload::TypeInfo;
use crate::kit::{self, species};
use crate::library::space;
use crate::store::{self, Moment, Store};
use crate::story::api::work_index::Work;
use crate::team::api::service::WorkServer;
use crate::tree;
use crate::tree::nodes::{archived_branches, branch_node, firm_statuses};
use crate::tree::payload::WorkView;

/// Finishes what a closed app left half done in a work; what cannot be finished stays, and is recorded.
pub(crate) fn recover_work(
    store: &mut Store,
    work_id: &str,
    work: &Path,
    directory: &store::Directory,
) {
    note(Level::Info, Line::new("work", "opened").id("work", work_id));
    if store::recover_branch_move(directory).is_err() {
        gave_up("work", "branch-move-recovery", work_id);
    }
    store::restore_interrupted_saves(work);
    if store.recover_root_move(directory).is_err() {
        gave_up("work", "root-move-recovery", work_id);
    }
}

impl Engine {
    /// Opens a work: its title, whether the space keeps versions, and its branches in tree order.
    ///
    /// A part that an interrupted save left under its aside name is put back first. What recovery
    /// cannot read or move is left as it is and never keeps the work from opening.
    ///
    /// # Errors
    /// When the app was not launched on a space, or the work is not there.
    pub fn open_work(&self, work_id: &str) -> Result<WorkView, EngineError> {
        self.open_work_and(work_id, |server, directory| {
            server.opening = Some((work_id.to_owned(), directory));
            Ok(())
        })
    }

    /// Opens a work as `open_work` does and, while nobody else can move the work served, lets `then` do with it what it is opened for.
    pub(crate) fn open_work_and(
        &self,
        work_id: &str,
        then: impl FnOnce(&mut WorkServer, store::Directory) -> Result<(), EngineError>,
    ) -> Result<WorkView, EngineError> {
        let mut server = lock(&self.server);
        // Hold the same lock as a save so recovery cannot pick up a file still being saved.
        let mut state = self.state();
        let work = state.work(work_id)?;
        let root = state.root()?.to_path_buf();
        if work != root.join(work_id) {
            return Err(EngineError::NotFound(work_id.to_owned()));
        }
        let directory = store::Directory::open(&work)?;
        let last_here = space::last_here(&work);
        let _files = store::review::lock_at(&directory)?;
        let State { launch, store, .. } = &mut *state;
        let keeps_versions = store.keeps_versions(launch.space()?);
        recover_work(store, work_id, &work, &directory);
        // Before the app reads any text, so that no change made since is taken for what it showed.
        self.watch_texts(&mut state, work_id, &directory, last_here);
        let view = self.work_view(work_id, &work, &directory, keeps_versions);
        let mentions = Work::new(work_id, &root, directory.clone());
        drop(_files);
        drop(state);
        then(&mut server, directory)?;
        if let Some(before) = lock(&self.mention_work).replace(mentions.clone()) {
            mentions.takes_over(&before);
        }
        drop(server);
        mentions.refresh(&self.events);
        if let Some(snapshot) = mentions.snapshot() {
            snapshot.rebuild(&root, &self.work_kit(&work));
        }
        Ok(view)
    }

    /// A work as it is opened: its title, the types its branches may have, its tree and its documents.
    pub(crate) fn work_view(
        &self,
        work_id: &str,
        work: &Path,
        directory: &store::Directory,
        keeps_versions: bool,
    ) -> WorkView {
        let title = space::title(work);
        // What the view says of the work's own kit files comes from one reading of them.
        let files = KitFiles::new(work);
        let kit = self.kit_in(&files);
        let nodes = tree::scan(work, &kit);
        let release = kit::release_in(&kit, &files);
        WorkView {
            id: work_id.to_owned(),
            title: title.unwrap_or_else(|| work_id.to_owned()),
            kit_name: files.data().map(|data| data.kit.name.clone()),
            readings: self.work_readings(work),
            story_time: kit::story(&kit).is_some(),
            point_of_view: kit::outline(&kit, None).is_none_or(|outline| outline.point_of_view),
            insert: kit::work_insert_words(&kit, &files),
            text_only: release.goes_out == GoesOut::Text,
            installments: release.installments,
            firm_statuses: firm_statuses(release.installments),
            types: species::offered(&kit, work, |id| {
                nodes.iter().any(|node| node.level.id == id)
            })
            .iter()
            .map(TypeInfo::from)
            .collect(),
            nodes: (0..nodes.len())
                .map(|index| branch_node(&nodes, index, &kit))
                .collect(),
            archived: archived_branches(directory, &kit),
            documents: outline_views::named_documents(work, &kit),
            keeps_versions,
        }
    }

    /// The work open in the main window, if one is: Settings starts its per-work sections there.
    #[must_use]
    pub fn open_work_id(&self) -> Option<String> {
        let server = lock(&self.server);
        server.work_id.clone().filter(|_| !server.for_phone)
    }

    /// Closes the work: nothing stays open. What was saved and is in no version yet goes into one first.
    pub fn close_work(&self) {
        let server = self.leave_work();
        let mut state = self.state();
        state.open = None;
        state.open_root = None;
        *lock(&self.mention_work) = None;
        state.outside = None;
        state.store.watch_texts(None);
        drop(state);
        drop(server);
        self.version(Moment::Now);
        self.move_what_waited();
    }
}

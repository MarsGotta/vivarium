use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::kit::templates::root_types_of;
use crate::roots;
use crate::store;
use crate::tree;
use crate::writing::point_of_view::{
    self, PointOfView, PointOfViewReceipt, PointOfViewRoot, teller_path,
};

impl Engine {
    /// Says who tells a branch: its point of view, and the one it takes from its chapter when it has
    /// none of its own.
    ///
    /// # Errors
    /// When the work or the branch is not there.
    pub fn branch_point_of_view(
        &self,
        work_id: &str,
        branch_id: &str,
    ) -> Result<PointOfView, EngineError> {
        let work = self.work(work_id)?;
        let directory = store::Directory::open(&work)?;
        let nodes = tree::scan_open(&directory, &self.work_kit(&work));
        let index = nodes
            .iter()
            .position(|node| node.id == branch_id)
            .ok_or_else(|| EngineError::NotFound(branch_id.to_owned()))?;
        let narrators = point_of_view::Narrators::read(&directory, &nodes);
        let catalogue = roots::catalogue(&work, &root_types_of(&work))?;
        Ok(PointOfView {
            own: narrators.own(index).map(str::to_owned),
            tells: narrators.of(index).map(|(id, own)| PointOfViewRoot {
                id: id.to_owned(),
                name: catalogue
                    .roots
                    .iter()
                    .find(|root| root.id == id)
                    .map_or_else(|| id.to_owned(), |root| root.name.clone()),
                inherited: !own,
            }),
        })
    }

    /// Sets the point of view of the open branch to a character root, or clears it when `root` is
    /// `None`: the branch's front matter holds the root's path, and no other byte changes.
    ///
    /// # Errors
    /// When the branch is not the open one, when its file changed outside since it was read, when the
    /// root is not a character of the work, or when the folder does not let the file be written.
    pub fn set_branch_point_of_view(
        &self,
        work_id: &str,
        branch_id: &str,
        root: Option<&str>,
        base: &str,
    ) -> Result<PointOfViewReceipt, EngineError> {
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        let written = root
            .map(|root| teller_path(work.path(), root))
            .transpose()?;
        let (open, store) = state.editing(work_id, branch_id)?;
        point_of_view::set(store, open, written.as_deref(), base)
    }
}

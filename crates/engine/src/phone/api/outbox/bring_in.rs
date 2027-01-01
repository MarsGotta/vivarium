//! Bringing a folder in from the phone: the copy of the folder the author picked in Files, and the steps the phone asks
//! its Mac.
//!
//! The phone copies the picked folder into its own author space, one file at a time through the store, as a folder to bring in
//! where the desktop expects one: a folder of the space. It is put together in the phone's own hidden folder first and moved into
//! place whole, so a copy cut off halfway never travels. Nothing in the picked folder is changed, moved or deleted; no link is
//! followed (each component is opened without following one); the name in the space is the picked folder's own name, never a
//! title; and a folder that is more than the phone and the Mac send each other is refused before anything of it is copied. The
//! bringing in itself runs on the Mac, whose engine does each step and whose result reaches the phone by a sync: the phone never
//! converts a file.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::base::error::EngineError;
use crate::base::trouble_log::Heeded;
use crate::bring_in::migration;
use crate::engine::Engine;
use crate::phone::bring_in::{
    BROUGHT, CopiedFolder, LeftWhy, Listing, SHOWN, STAGING, clear, destination, listed, one_copy,
};
use crate::phone::host::bring_in::{BringInCall, BringInReply};
use crate::phone::link::{Identity, MacTarget};
use crate::phone::rounds::told::SyncError;
use crate::store::layout::MAX_FILE;
use crate::store::{self, Directory};

impl Engine {
    /// Copies the folder the author picked in Files into this phone's author space, as a folder to bring in, and says under which
    /// name and what stayed behind. `shown_as` is how the screen names where it came from. Each file is read without following a
    /// link and written through the store; the picked folder is only read. Only a phone copies a folder in.
    ///
    /// # Errors
    /// When this is not a phone, the folder cannot be read, it is more than travels to the Mac, it is not a folder the desktop
    /// brings in, or its copy cannot be made.
    pub fn copy_in_folder(
        &self,
        source: &Path,
        shown_as: &str,
        progress: &dyn Fn(u32, u32),
    ) -> Result<CopiedFolder, EngineError> {
        if !self.phone {
            return Err(EngineError::Invalid(
                "only a phone copies a folder in".to_owned(),
            ));
        }
        let root = self.root()?;
        let _one = one_copy(&root)?;
        let picked = Directory::open(source)?;
        let folder = destination(&root, source)?;
        let mut listing = listed(&root, &picked, &folder)?;
        let staged = self.stage(&root, &picked, &mut listing, progress)?;
        self.move_into_place(&root, &staged, &folder)?;
        // The folder is in the space: a name of where it came from that cannot be kept does not undo that.
        self.note_where_from(&root, &folder, shown_as)
            .noted("device", "brought-from-not-noted");
        Ok(CopiedFolder {
            folder,
            copied: u32::try_from(listing.files.len()).unwrap_or(u32::MAX),
            left: listing.left,
        })
    }

    /// Puts the copy together in the phone's hidden folder, one file at a time, and says where it is.
    fn stage(
        &self,
        root: &Path,
        picked: &Directory,
        listing: &mut Listing,
        progress: &dyn Fn(u32, u32),
    ) -> Result<PathBuf, EngineError> {
        let staged = root.join(STAGING).join(&listing.folder);
        clear(&mut self.state().store, &staged)?;
        store::create_dir(&staged)?;
        self.copy_each(picked, &Directory::open(&staged)?, listing, progress)?;
        // Only a folder the desktop would bring in goes into the space; anything else stays out, and its copy goes.
        if !migration::is_candidate(&staged) {
            clear(&mut self.state().store, &staged)?;
            return Err(EngineError::Invalid("not a folder to bring in".to_owned()));
        }
        Ok(staged)
    }

    /// Copies each listed file, one at a time; a file that changed into one too big or unreadable since it was listed stays.
    fn copy_each(
        &self,
        picked: &Directory,
        staging: &Directory,
        listing: &mut Listing,
        progress: &dyn Fn(u32, u32),
    ) -> Result<(), EngineError> {
        let total = u32::try_from(listing.files.len()).unwrap_or(u32::MAX);
        let mut copied = Vec::with_capacity(listing.files.len());
        for (done, path) in std::mem::take(&mut listing.files).into_iter().enumerate() {
            progress(u32::try_from(done).unwrap_or(u32::MAX), total);
            match picked.read(Path::new(&path)) {
                Ok(bytes) if bytes.len() as u64 <= MAX_FILE => {
                    self.stage_one(staging, &path, &bytes)?;
                    copied.push(path);
                }
                Ok(_) => listing.leave(Path::new(&path), LeftWhy::TooBig),
                Err(_) => listing.leave(Path::new(&path), LeftWhy::Unreadable),
            }
        }
        progress(total, total);
        listing.files = copied;
        Ok(())
    }

    fn stage_one(&self, staging: &Directory, path: &str, bytes: &[u8]) -> Result<(), EngineError> {
        let relative = Path::new(path);
        staging.parent_of(relative, true)?;
        self.state()
            .store
            .write_proposal(staging, relative, bytes, None)?;
        Ok(())
    }

    /// Moves the whole copy into the space in one step, never over anything that is there.
    fn move_into_place(&self, root: &Path, staged: &Path, folder: &str) -> Result<(), EngineError> {
        self.state().store.archive(staged, &root.join(folder))?;
        store::remove_empty_dir(&root.join(STAGING))?;
        Ok(())
    }

    /// Where each folder the phone copied in came from, by its name in the space, as the screen names it.
    ///
    /// # Errors
    /// When the app was not launched on a space.
    pub fn brought_from(&self) -> Result<BTreeMap<String, String>, EngineError> {
        let known = store::phone_record(&self.root()?, BROUGHT);
        Ok(known
            .noted("device", "brought-from-unreadable")
            .unwrap_or_default())
    }

    fn note_where_from(
        &self,
        root: &Path,
        folder: &str,
        shown_as: &str,
    ) -> Result<(), EngineError> {
        let space = Directory::open(root)?;
        let path = Path::new(BROUGHT);
        // One that cannot be read is put aside, so what it holds is read after that.
        let mut known: BTreeMap<String, String> = store::phone_record_anew(root, BROUGHT)?;
        let held = space.read(path).ok();
        known.insert(folder.to_owned(), shown_as.chars().take(SHOWN).collect());
        let bytes =
            serde_json::to_vec_pretty(&known).map_err(|e| EngineError::Io(e.to_string()))?;
        space.parent_of(path, true)?;
        let base = held.map(|bytes| store::hash(&bytes));
        self.state()
            .store
            .write_proposal(&space, path, &bytes, base.as_deref())?;
        Ok(())
    }

    /// Asks the Mac one step of bringing a folder in, after a sync when `sync_first` is asked, so that the Mac has the folder and
    /// her latest decisions' ground; the result of applying comes back by the next sync.
    ///
    /// # Errors
    /// When the Mac cannot be reached or refuses the sync.
    pub async fn ask_mac_bring_in(
        &self,
        identity: &Identity,
        target: &MacTarget,
        device: &str,
        call: BringInCall,
        sync_first: bool,
    ) -> Result<BringInReply, SyncError> {
        // A phone that does not know which space it holds learns it by a sync.
        if sync_first || self.linked_space().is_none() {
            self.sync_with_mac(identity, target, device, &|_| {})
                .await?;
        }
        let mut session = self.session(identity, target).await?;
        Ok(session.bring_in(call).await?)
    }
}

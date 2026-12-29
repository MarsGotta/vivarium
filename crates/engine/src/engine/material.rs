//! The material of a work, as the app asks for it. A web page is fetched before anything is locked, so
//! nothing waits on the network.

use std::io::Read as _;
use std::path::{Component, Path, PathBuf};

use super::{Engine, lock};
use crate::error::EngineError;
use crate::material::{self, Fetched, MaterialPreview, MaterialUse, Page};
use crate::store::{self, Directory, Store};
use crate::tree;

impl Engine {
    fn change_material<T>(
        &self,
        work_id: &str,
        change: impl FnOnce(&mut Store, &Directory) -> Result<T, EngineError>,
    ) -> Result<T, EngineError> {
        let mut state = lock(&self.state);
        let work = Directory::open(&state.work(work_id)?)?;
        let _files = store::review::lock_at(&work)?;
        change(&mut state.store, &work)
    }

    /// What a file would be, before it is added. `pages` is the text of a PDF's pages.
    ///
    /// # Errors
    /// When the file cannot be read.
    pub fn material_preview(
        &self,
        name: &str,
        bytes: &[u8],
        pages: Option<&[String]>,
    ) -> Result<MaterialPreview, EngineError> {
        material::preview(name, bytes, pages)
    }

    /// Adds a file the author chose to the material of a work, and returns its id.
    ///
    /// # Errors
    /// When the file cannot be read or written; nothing is added then.
    pub fn add_material_file(
        &self,
        work_id: &str,
        name: &str,
        bytes: &[u8],
        pages: Option<&[String]>,
    ) -> Result<String, EngineError> {
        let day = self.today();
        self.change_material(work_id, |store, work| {
            material::add_file(store, work, name, bytes, pages, &day)
        })
    }

    /// Adds an interview recorded on this device, with its sound beside it, and returns its id.
    ///
    /// # Errors
    /// When the sound is no m4a or cannot be written; nothing is added then.
    pub fn add_material_recording(
        &self,
        work_id: &str,
        who: &str,
        lines: &[material::Spoken],
        sound: &[u8],
    ) -> Result<String, EngineError> {
        let day = self.today();
        self.change_material(work_id, |store, work| {
            material::add_recording(store, work, who, lines, sound, &day)
        })
    }

    /// Adds several pictures as one thing.
    ///
    /// # Errors
    /// When one of them is not a picture or cannot be written; nothing is added then.
    pub fn add_material_pictures(
        &self,
        work_id: &str,
        title: &str,
        files: &[(String, Vec<u8>)],
    ) -> Result<String, EngineError> {
        let day = self.today();
        self.change_material(work_id, |store, work| {
            material::add_pictures(store, work, title, files, &day)
        })
    }

    /// Adds a web page with its text of today, or its link alone when there is no connection.
    ///
    /// # Errors
    /// When the link is not a page of the public web, or the page holds no text.
    pub fn add_material_link(&self, work_id: &str, link: &str) -> Result<String, EngineError> {
        let page = fetched_page(link)?;
        let day = self.today();
        self.change_material(work_id, |store, work| {
            material::add_link(store, work, link.trim(), page, &day)
        })
    }

    /// Keeps a web page again; false when there was no connection and nothing changed.
    ///
    /// # Errors
    /// When the thing is not a web page or the page cannot be kept.
    pub fn keep_material_again(&self, work_id: &str, id: &str) -> Result<bool, EngineError> {
        let link = self
            .canon_document(work_id, id)?
            .document
            .origin
            .ok_or_else(|| EngineError::NotFound(id.to_owned()))?;
        let Some(page) = fetched_page(&link)? else {
            return Ok(false);
        };
        let day = self.today();
        self.change_material(work_id, |store, work| {
            material::keep_again(store, work, id, page, &day)
        })?;
        Ok(true)
    }

    /// Underlines a line of a thing, or takes the underlining away.
    ///
    /// # Errors
    /// When the thing is not there or cannot be written.
    pub fn underline_material(
        &self,
        work_id: &str,
        id: &str,
        line: &str,
        on: bool,
    ) -> Result<(), EngineError> {
        self.change_material(work_id, |store, work| {
            material::underline(store, work, id, line, on)
        })
    }

    /// The places of the work that use a thing.
    ///
    /// # Errors
    /// When the work is not there.
    pub fn material_usage(&self, work_id: &str, id: &str) -> Result<Vec<MaterialUse>, EngineError> {
        crate::canon::path_of(id)?;
        let path = self.work(work_id)?;
        let work = Directory::open(&path)?;
        let nodes = tree::scan_open(&work, &self.work_kit(&path));
        let name_of = |file: &str| {
            nodes
                .iter()
                .find(|node| node.id == file)
                .map(|node| node.label.clone())
        };
        Ok(material::usage(&work, id, &name_of))
    }

    /// Takes a thing out of the material; what quotes it keeps its name and loses the link.
    ///
    /// # Errors
    /// When the thing is not of `material/` or a file cannot be written.
    pub fn remove_material(&self, work_id: &str, id: &str) -> Result<(), EngineError> {
        self.change_material(work_id, |store, work| material::remove(store, work, id))
    }

    /// Takes back a thing just taken out.
    ///
    /// # Errors
    /// When there is nothing to take back.
    pub fn restore_material(&self, work_id: &str, id: &str) -> Result<(), EngineError> {
        self.change_material(work_id, |store, work| material::restore(store, work, id))
    }

    /// The address of a kept web page, to open in the browser.
    ///
    /// # Errors
    /// When the thing came from no web page.
    pub fn material_address(&self, work_id: &str, id: &str) -> Result<String, EngineError> {
        self.canon_document(work_id, id)?
            .document
            .origin
            .and_then(|origin| material::openable(&origin).map(str::to_owned))
            .ok_or_else(|| EngineError::NotFound(id.to_owned()))
    }

    /// Where a file of the material is, to be shown: inside the work, a plain file and never a link, and one that may be opened.
    ///
    /// # Errors
    /// When it is not there or is not a picture or a PDF by its own first bytes.
    pub fn material_path(&self, work_id: &str, media: &str) -> Result<PathBuf, EngineError> {
        let folder = self.work(work_id)?;
        let missing = || EngineError::NotFound(media.to_owned());
        let relative = Path::new(media);
        let inside = relative
            .components()
            .all(|part| matches!(part, Component::Normal(_)));
        if !inside {
            return Err(missing());
        }
        let file = Directory::open(&folder)?
            .open_regular(relative)
            .map_err(|_| missing())?;
        let mut start = Vec::new();
        file.take(material::OPENING as u64)
            .read_to_end(&mut start)?;
        material::may_be_opened(media, &start)
            .then(|| folder.join(relative))
            .ok_or_else(missing)
    }

    /// The bytes of the file kept beside a thing, for the app to draw. Read through the work's folder,
    /// never a link.
    ///
    /// # Errors
    /// When the thing keeps no file or it is not a regular file of the work.
    pub fn material_bytes(&self, work_id: &str, id: &str) -> Result<Vec<u8>, EngineError> {
        let work = Directory::open(&self.work(work_id)?)?;
        let media = self
            .canon_document(work_id, id)?
            .document
            .media
            .ok_or_else(|| EngineError::NotFound(id.to_owned()))?;
        Ok(work.read(Path::new(&media))?)
    }
}

fn fetched_page(link: &str) -> Result<Option<Page>, EngineError> {
    Ok(match material::fetch(link)? {
        Fetched::Page(page) => Some(page),
        Fetched::Offline => None,
    })
}

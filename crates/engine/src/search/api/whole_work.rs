//! «Buscar en toda la obra» (P24), for the screens of the Mac and of the phone. A search reads the saved
//! files; the part open in the editor is looked at as saved. Nothing is written into the author's folder.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use vivarium_core::{Phrase, words_alone};

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::documents::outline_views;
use crate::engine::Engine;
use crate::kit;
use crate::kit::templates::root_types_of;
use crate::search::work_search::{
    Found, Reading, SearchArea, SearchPage, SearchRecheck, SearchReport, SearchResult, Turn, gather,
};
use crate::store::Directory;
use crate::team::chat::{self, Conversation};

impl Engine {
    /// Looks for `text` in the whole work: whole words, one after another. None when a newer search started
    /// while this one ran, so that its answer is not wanted.
    ///
    /// # Errors
    /// When the work is not there.
    pub fn search_work(
        &self,
        work_id: &str,
        text: &str,
    ) -> Result<Option<SearchReport>, EngineError> {
        let turn = self.search.begin();
        let Some(found) = self.find_in_work(work_id, text, Some(&turn))? else {
            return Ok(None);
        };
        let words = if found.count() == 0 {
            found.words(words_alone(text))
        } else {
            Vec::new()
        };
        if turn.is_over() {
            return Ok(None);
        }
        self.search.keep(work_id, text, &found);
        Ok(Some(found.report(words)))
    }

    /// Fifty results of a search from `offset`: of one place or of all, and of one of its groups. It comes
    /// from the answer `search_work` gave, so the list does not move under the author.
    ///
    /// # Errors
    /// When the work is not there.
    pub fn search_page(
        &self,
        work_id: &str,
        text: &str,
        area: Option<SearchArea>,
        group: Option<&str>,
        offset: u32,
    ) -> Result<SearchPage, EngineError> {
        let found = match self.search.kept(work_id, text) {
            Some(found) => found,
            None => {
                let found = self.searched_anew(work_id, text)?;
                self.search.keep(work_id, text, &found);
                found
            }
        };
        Ok(found.page(area, group, offset as usize))
    }

    /// What became of a result of the search for `text`: the same, changed, silent or gone.
    ///
    /// # Errors
    /// When the work is not there.
    pub fn search_recheck(
        &self,
        work_id: &str,
        text: &str,
        result: &SearchResult,
    ) -> Result<SearchRecheck, EngineError> {
        Ok(self.searched_anew(work_id, text)?.recheck(result))
    }

    /// The conversation of a result of the search, as this device's own files hold it: a phone shows it when the Mac that
    /// wrote it is away. None when the file is not there or cannot be read.
    ///
    /// # Errors
    /// When the work is not there.
    pub fn stored_conversation(
        &self,
        work_id: &str,
        conversation_id: &str,
    ) -> Result<Option<Conversation>, EngineError> {
        let work = Directory::open(&self.work(work_id)?)?;
        Ok(chat::stored(&work, conversation_id))
    }

    fn searched_anew(&self, work_id: &str, text: &str) -> Result<Arc<Found>, EngineError> {
        self.find_in_work(work_id, text, None)?
            .ok_or_else(|| EngineError::Invalid("the search was replaced".to_owned()))
    }

    fn find_in_work(
        &self,
        work_id: &str,
        text: &str,
        turn: Option<&Turn<'_>>,
    ) -> Result<Option<Arc<Found>>, EngineError> {
        let path = self.work(work_id)?;
        let space = self.root()?;
        let kit = self.work_kit(&path);
        let reading = Reading {
            memory: &self.search,
            space: &space,
            work: Directory::open(&path)?,
            kit: &kit,
            types: &root_types_of(&path),
            notebook: kit::decisions(self.kit_for(&path)),
            documents: outline_views::named_documents(&path, &kit),
        };
        let phrase = Phrase::parse(text);
        Ok(gather(&reading, turn).map(|gathered| Arc::new(Found::new(gathered, phrase.as_ref()))))
    }

    /// The last five searches of a tree on this computer, the newest first.
    ///
    /// # Errors
    /// When the work is not there.
    pub fn recent_searches(&self, work_id: &str) -> Result<Vec<String>, EngineError> {
        let (settings, tree) = self.recent_place(work_id)?;
        Ok(lock(&self.search.recent).of(settings.as_ref(), &tree))
    }

    /// Keeps a search the author made (not each letter of it) and answers with the list.
    ///
    /// # Errors
    /// When the work is not there or the list cannot be written.
    pub fn remember_search(&self, work_id: &str, text: &str) -> Result<Vec<String>, EngineError> {
        let (settings, tree) = self.recent_place(work_id)?;
        lock(&self.search.recent).remember(settings.as_ref(), &tree, text)
    }

    /// «Olvidar»: the tree has no last searches.
    ///
    /// # Errors
    /// When the work is not there or the list cannot be written.
    pub fn forget_searches(&self, work_id: &str) -> Result<(), EngineError> {
        let (settings, tree) = self.recent_place(work_id)?;
        lock(&self.search.recent).forget(settings.as_ref(), &tree)
    }

    /// Where this device keeps what is its own, for an app with no settings file of its own (the phone).
    ///
    /// # Errors
    /// When the folder is inside the author's folder, which travels.
    pub fn keep_device_files_in(&self, folder: &Path) -> Result<(), EngineError> {
        let folder = fs::canonicalize(folder)?;
        if self.root().is_ok_and(|space| folder.starts_with(space)) {
            return Err(EngineError::Invalid(
                "the device's files stay outside the author's folder".to_owned(),
            ));
        }
        lock(&self.search.recent).folder = Some(folder);
        Ok(())
    }

    /// The folder of the app's settings, and the name the tree is remembered by. A tree of a space beside the
    /// device's folder is named from there: a phone's folders move when the app is updated.
    fn recent_place(&self, work_id: &str) -> Result<(Option<PathBuf>, String), EngineError> {
        let path = self.work(work_id)?;
        let settings = self.state().library.settings.clone();
        let settings = settings.and_then(|file| file.parent().map(Path::to_path_buf));
        let device = lock(&self.search.recent).folder.clone();
        let named = device
            .and_then(|folder| beside(&folder, &path))
            .unwrap_or(path);
        Ok((settings, named.to_string_lossy().into_owned()))
    }
}

/// `path` as it is named from the folder that holds the device's one, both as the disk says them.
fn beside(device: &Path, path: &Path) -> Option<PathBuf> {
    let path = fs::canonicalize(path).ok()?;
    let named = path.strip_prefix(device.parent()?).ok()?;
    Some(named.to_path_buf())
}

//! «Buscar en toda la obra» through the bridge. Each call is the engine function the desktop's command of the
//! same name calls, and answers its payload as JSON (the types in `ui/src/engine/bindings.ts`).

use std::path::Path;

use vivarium_engine::{SearchArea, SearchResult};

use super::docs::parsed;
use super::link::runtime;
use super::{MobileError, Space, json};

/// Runs `read` on a thread of the bridge's own, so that the screen goes on answering while it lasts.
async fn off_screen(
    read: impl FnOnce() -> Result<String, MobileError> + Send + 'static,
) -> Result<String, MobileError> {
    let failed = |error: &dyn std::fmt::Display| MobileError::Failed {
        detail: error.to_string(),
    };
    let task = runtime()
        .map_err(|error| failed(&error))?
        .spawn_blocking(read);
    task.await.map_err(|error| failed(&error))?
}

#[uniffi::export]
impl Space {
    /// Where the phone keeps what is its own, outside the space: the last searches live there.
    pub fn keep_device_files_in(&self, folder: String) -> Result<(), MobileError> {
        self.engine.keep_device_files_in(Path::new(&folder))?;
        Ok(())
    }

    /// `SearchReport`, or `null` when a newer search started. It reads off the screen's thread.
    pub async fn search_work(&self, work_id: String, text: String) -> Result<String, MobileError> {
        let engine = self.engine.clone();
        off_screen(move || json(&engine.search_work(&work_id, &text)?)).await
    }

    /// `SearchPage`. `area` is a `SearchArea` as a word, or none for every place.
    pub async fn search_page(
        &self,
        work_id: String,
        text: String,
        area: Option<String>,
        group: Option<String>,
        offset: u32,
    ) -> Result<String, MobileError> {
        let area = area
            .map(|word| parsed::<SearchArea>(&serde_json::Value::String(word).to_string()))
            .transpose()?;
        let engine = self.engine.clone();
        off_screen(move || {
            json(&engine.search_page(&work_id, &text, area, group.as_deref(), offset)?)
        })
        .await
    }

    /// `SearchRecheck` for a `SearchResult` given as JSON.
    pub async fn search_recheck(
        &self,
        work_id: String,
        text: String,
        result: String,
    ) -> Result<String, MobileError> {
        let result = parsed::<SearchResult>(&result)?;
        let engine = self.engine.clone();
        off_screen(move || json(&engine.search_recheck(&work_id, &text, &result)?)).await
    }

    /// The conversation a result of the search is in (`Conversation`), as this device's own files hold it, or `null`.
    pub fn stored_conversation(
        &self,
        work_id: String,
        conversation_id: String,
    ) -> Result<String, MobileError> {
        json(
            &self
                .engine
                .stored_conversation(&work_id, &conversation_id)?,
        )
    }

    /// The last five searches of a tree, as a JSON list, the newest first.
    pub fn recent_searches(&self, work_id: String) -> Result<String, MobileError> {
        json(&self.engine.recent_searches(&work_id)?)
    }

    /// Keeps a search and answers the list, as JSON.
    pub fn remember_search(&self, work_id: String, text: String) -> Result<String, MobileError> {
        json(&self.engine.remember_search(&work_id, &text)?)
    }

    /// «Olvidar».
    pub fn forget_searches(&self, work_id: String) -> Result<(), MobileError> {
        self.engine.forget_searches(&work_id)?;
        Ok(())
    }
}

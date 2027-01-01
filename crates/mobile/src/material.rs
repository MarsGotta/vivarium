//! Material on the phone and the tablet: each call is the engine function the desktop's command calls. The list and what a thing
//! holds are read with `canon_documents` and `canon_document`, as the desktop reads them. A file never crosses the bridge as
//! bytes: the app names the file a picker left in its own folder, and the engine reads it.

use std::path::Path;

use vivarium_engine::{EngineError, MAX_MATERIAL_BYTES, RevealTarget, Spoken};

use super::ai::decoded;
use super::{MobileError, Space, json};

/// What a picker left, up to the most a file of the material may weigh on the Mac: its size is asked before a byte is read.
fn read(source: &str) -> Result<Vec<u8>, MobileError> {
    let failed = |detail: String| MobileError::Failed { detail };
    let weighs = std::fs::metadata(source).map_err(|error| failed(error.to_string()))?;
    if weighs.len() > MAX_MATERIAL_BYTES as u64 {
        return Err(failed("the file is over the limit".to_owned()));
    }
    std::fs::read(source).map_err(|error| failed(error.to_string()))
}

/// A link of a part that names a file beside it: plain names only, nothing that climbs or starts at a root.
fn beside(part_id: &str, link: &str) -> Option<String> {
    let link = link.strip_prefix("./").unwrap_or(link);
    let plain = Path::new(link)
        .components()
        .all(|part| matches!(part, std::path::Component::Normal(_)));
    let folder = Path::new(part_id).parent()?;
    (plain && !link.is_empty() && !link.contains(':'))
        .then(|| folder.join(link).to_string_lossy().into_owned())
}

#[uniffi::export]
impl Space {
    /// Adds a file she chose to the material of a work, and answers its id. `pages` is the text of a PDF, read by the device.
    pub fn add_material_file(
        &self,
        work_id: String,
        name: String,
        source: String,
        pages: Option<Vec<String>>,
    ) -> Result<String, MobileError> {
        let bytes = read(&source)?;
        Ok(self
            .engine
            .add_material_file(&work_id, &name, &bytes, pages.as_deref())?)
    }

    /// Adds an interview recorded here, with its sound, and answers its id. `lines_json` is `[{"time", "text"}]`.
    pub fn add_material_recording(
        &self,
        work_id: String,
        who: String,
        lines_json: String,
        sound: String,
    ) -> Result<String, MobileError> {
        let lines: Vec<Spoken> = decoded(&lines_json)?;
        let bytes = read(&sound)?;
        Ok(self
            .engine
            .add_material_recording(&work_id, &who, &lines, &bytes)?)
    }

    /// Adds pictures she chose together as one thing, and answers its id.
    pub fn add_material_pictures(
        &self,
        work_id: String,
        title: String,
        names: Vec<String>,
        sources: Vec<String>,
    ) -> Result<String, MobileError> {
        let mut files = Vec::new();
        for (name, source) in names.into_iter().zip(&sources) {
            files.push((name, read(source)?));
        }
        Ok(self
            .engine
            .add_material_pictures(&work_id, &title, &files)?)
    }

    /// Adds a web page with its text of today, or its link alone with no connection, and answers its id.
    pub async fn add_material_link(
        &self,
        work_id: String,
        link: String,
    ) -> Result<String, MobileError> {
        self.away(move |engine| engine.add_material_link(&work_id, &link))
            .await
    }

    /// Keeps a web page again; false when there was no connection.
    pub async fn keep_material_again(
        &self,
        work_id: String,
        id: String,
    ) -> Result<bool, MobileError> {
        self.away(move |engine| engine.keep_material_again(&work_id, &id))
            .await
    }

    /// The places of the work that use a thing (`MaterialUse[]`).
    pub fn material_usage(&self, work_id: String, id: String) -> Result<String, MobileError> {
        json(&self.engine.material_usage(&work_id, &id)?)
    }

    /// «Quitar»: what quotes it keeps its words.
    pub fn remove_material(&self, work_id: String, id: String) -> Result<(), MobileError> {
        Ok(self.engine.remove_material(&work_id, &id)?)
    }

    /// «Deshacer» after «Quitar».
    pub fn restore_material(&self, work_id: String, id: String) -> Result<(), MobileError> {
        Ok(self.engine.restore_material(&work_id, &id)?)
    }

    /// The address of a kept web page, checked before it is opened.
    pub fn material_address(&self, work_id: String, id: String) -> Result<String, MobileError> {
        Ok(self.engine.material_address(&work_id, &id)?)
    }

    /// Where a picture or a PDF the material keeps is on this device, or null when it is not here or is neither by its own first
    /// bytes. `media` is a path inside the work, as the document names it.
    pub fn material_file(&self, work_id: String, media: String) -> Option<String> {
        let found = self.engine.material_path(&work_id, &media);
        found.ok().map(|file| file.to_string_lossy().into_owned())
    }

    /// Of the files a part links beside it, those that are not on this device.
    pub fn missing_beside(
        &self,
        work_id: String,
        part_id: String,
        links: Vec<String>,
    ) -> Vec<String> {
        let missing = |link: &String| {
            let Some(inside) = beside(&part_id, link) else {
                return false;
            };
            let target = RevealTarget::File {
                path: format!("{work_id}/{inside}"),
            };
            matches!(
                self.engine.reveal_path(&target),
                Err(EngineError::NotFound(_))
            )
        };
        links.into_iter().filter(missing).collect()
    }
}

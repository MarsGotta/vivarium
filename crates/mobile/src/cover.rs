//! The header image of a part and its HTML and PDF on the phone. Each call is the engine function the desktop's Tauri command
//! calls, and every write goes through the engine's store. A picture never crosses the bridge as bytes: the app names the file a
//! picker left in its own folder, and the engine reads it.

use std::path::Path;

use serde_json::json;
use vivarium_engine::{EngineError, PartCoverView, RevealTarget};

use super::review::{Reviewed, decoded};
use super::{MobileError, Space, json as as_json};

/// The answer of a change to the header image: what went wrong is one word the app switches on.
fn changed<T: serde::Serialize>(result: Result<T, EngineError>) -> Reviewed {
    let detail = match result.map(|payload| as_json(&payload)) {
        Ok(Ok(json)) => return Reviewed::Done { json },
        Err(EngineError::ExternalEditConflict) => return Reviewed::Stale,
        Err(EngineError::MediaUnsupported | EngineError::MediaHeic) => "notImage",
        Err(EngineError::MediaTooBig) => "tooBig",
        _ => "save",
    };
    Reviewed::Failed {
        detail: detail.to_owned(),
    }
}

#[uniffi::export]
impl Space {
    /// The header image of a part, as `{"cover": PartCoverView|null, "file": string|null}`: `file` is where the picture is on this
    /// device, to be drawn and to be given to Photos, and is null when it is not there.
    pub fn part_cover(&self, work_id: String, part_id: String) -> Result<String, MobileError> {
        let cover = self.engine.peek_branch(&work_id, &part_id)?.cover;
        let target = RevealTarget::PartCover {
            work_id,
            branch_id: part_id,
        };
        let file = cover
            .as_ref()
            .and_then(|_| self.engine.reveal_path(&target).ok());
        as_json(&json!({ "cover": cover, "file": file }))
    }

    /// Copies the picture at `source` in beside the open part and makes it the part's header image (`PartCoverReceipt`).
    pub fn put_part_cover(
        &self,
        work_id: String,
        part_id: String,
        source: String,
        file_name: String,
        revision: String,
    ) -> Reviewed {
        let engine = &self.engine;
        changed(
            engine
                .import_part_cover_file(&work_id, &part_id, &file_name, Path::new(&source))
                .and_then(|path| engine.set_part_cover(&work_id, &part_id, Some(&path), &revision)),
        )
    }

    /// Takes the header image away (`PartCoverReceipt`); its file stays in the part's folder.
    pub fn remove_part_cover(
        &self,
        work_id: String,
        part_id: String,
        revision: String,
    ) -> Reviewed {
        changed(
            self.engine
                .set_part_cover(&work_id, &part_id, None, &revision),
        )
    }

    /// Gives the part back the header image and the words it had (`PartCoverView` as JSON), for «Deshacer».
    pub fn restore_part_cover(
        &self,
        work_id: String,
        part_id: String,
        cover_json: String,
        revision: String,
    ) -> Result<Reviewed, MobileError> {
        let cover: PartCoverView = decoded(&cover_json)?;
        Ok(changed(self.engine.restore_part_cover(
            &work_id,
            &part_id,
            Some(&cover),
            &revision,
        )))
    }

    /// Says what the header image shows.
    pub fn describe_part_cover(
        &self,
        work_id: String,
        part_id: String,
        alt: String,
        revision: String,
    ) -> Reviewed {
        changed(
            self.engine
                .describe_part_cover(&work_id, &part_id, &alt, &revision),
        )
    }

    /// The folder last chosen for the HTML and PDF of a work, for Files to open there.
    pub fn outputs_folder(&self, work_id: String) -> Result<Option<String>, MobileError> {
        Ok(self.engine.outputs_folder(&work_id)?)
    }

    /// Writes the HTML and the PDF of the saved, open part into `folder`, which she chose in Files, or into the one chosen before
    /// when none is given (`OutputsReceipt`). A folder inside the work is answered `Failed` with `inside`.
    pub fn save_outputs(
        &self,
        work_id: String,
        part_id: String,
        revision: String,
        folder: Option<String>,
        date: String,
    ) -> Reviewed {
        if let Some(folder) = folder
            && let Err(error) = self
                .engine
                .choose_outputs_folder(&work_id, Path::new(&folder))
        {
            let detail = match error {
                EngineError::Invalid(_) => "inside",
                _ => "failed",
            };
            return Reviewed::Failed {
                detail: detail.to_owned(),
            };
        }
        changed(
            self.engine
                .write_outputs(&work_id, &part_id, &revision, &date),
        )
    }
}

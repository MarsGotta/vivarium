use serde::Serialize;
use thiserror::Error;
use ts_rs::TS;

/// What went wrong, named after the domain and not after the library that failed.
#[derive(Debug, Error)]
pub enum EngineError {
    /// The folder is not an author space.
    #[error("the folder is not an author space")]
    NotASpace,
    /// A work or branch the author asked for is not there.
    #[error("not found: {0}")]
    NotFound(String),
    /// The file changed on disk since Vivarium read it, so nothing was written.
    #[error("the file changed outside Vivarium")]
    ExternalEditConflict,
    /// The text could not be written to its file; nothing was written.
    #[error("the text could not be saved: {0}")]
    SaveFailed(String),
    /// The comment can no longer be applied at its original quote.
    #[error("the comment anchor has changed")]
    StaleComment,
    /// A new folder would replace an existing entry.
    #[error("the folder already exists")]
    FolderTaken,
    /// The branch's text is approved or published and locked: nothing was written.
    #[error("the text is locked until the author unlocks it")]
    Locked,
    /// Something has to end first: a run of the AI, or a conversion.
    #[error("something else is still under way")]
    Busy,
    /// The request does not make sense.
    #[error("invalid request: {0}")]
    Invalid(String),
    /// A file could not be read or created.
    #[error("input/output error: {0}")]
    Io(String),
    /// A picture in HEIC, which the author can export as JPEG.
    #[error("HEIC pictures are not shown")]
    MediaHeic,
    /// A file in a format that is not shown.
    #[error("the file is not a picture, sound or film that is shown")]
    MediaUnsupported,
    /// A file over 50 MB.
    #[error("the file is over 50 MB")]
    MediaTooBig,
    /// A folder picked on the phone is more than travels to the Mac: nothing was copied.
    #[error("the folder is too big to travel: {bytes} bytes in {files} files")]
    FolderTooBig {
        /// What its files weigh.
        bytes: u64,
        /// How many files the author space would hold with it.
        files: usize,
        /// The most a folder may weigh.
        most_bytes: u64,
        /// The most files the author space may hold.
        most_files: usize,
    },
}

impl EngineError {
    /// The shape the UI receives: a stable code and details for logs.
    #[must_use]
    pub fn to_api(&self) -> ApiError {
        let (code, detail) = match self {
            EngineError::NotASpace => (ErrorCode::NotASpace, None),
            EngineError::NotFound(what) => (ErrorCode::NotFound, Some(what.clone())),
            EngineError::ExternalEditConflict => (ErrorCode::ExternalEditConflict, None),
            EngineError::Locked => (ErrorCode::Locked, None),
            EngineError::Busy => (ErrorCode::Busy, None),
            EngineError::StaleComment => (ErrorCode::StaleComment, None),
            EngineError::SaveFailed(why) => (ErrorCode::SaveFailed, Some(why.clone())),
            EngineError::Invalid(why) => (ErrorCode::Invalid, Some(why.clone())),
            EngineError::Io(why) => (ErrorCode::Io, Some(why.clone())),
            EngineError::FolderTooBig { .. }
            | EngineError::FolderTaken
            | EngineError::MediaHeic
            | EngineError::MediaUnsupported
            | EngineError::MediaTooBig => self.refused_files(),
        };
        ApiError { code, detail }
    }

    /// The word a paired phone is told for it.
    pub(crate) fn phone_word(&self) -> &'static str {
        match self {
            EngineError::NotASpace => "noSpace",
            EngineError::NotFound(_) => "notFound",
            EngineError::ExternalEditConflict | EngineError::StaleComment => "stale",
            EngineError::Locked => "locked",
            EngineError::Busy => "busy",
            EngineError::Invalid(_) => "invalid",
            _ => "bad",
        }
    }
}

impl EngineError {
    /// The code and details of a refusal of a media file or of a folder of them.
    fn refused_files(&self) -> (ErrorCode, Option<String>) {
        if let EngineError::FolderTooBig { .. } = self {
            return (ErrorCode::Invalid, Some(self.to_string()));
        }
        (self.media_code(), None)
    }

    /// The code of a refusal of a media file, or of a folder whose name is taken.
    fn media_code(&self) -> ErrorCode {
        match self {
            EngineError::MediaHeic => ErrorCode::MediaHeic,
            EngineError::MediaTooBig => ErrorCode::MediaTooBig,
            EngineError::FolderTaken => ErrorCode::FolderTaken,
            _ => ErrorCode::MediaUnsupported,
        }
    }
}

impl From<std::io::Error> for EngineError {
    fn from(error: std::io::Error) -> Self {
        match error.kind() {
            std::io::ErrorKind::AlreadyExists => EngineError::FolderTaken,
            std::io::ErrorKind::NotFound => EngineError::NotFound(error.to_string()),
            _ => EngineError::Io(error.to_string()),
        }
    }
}

impl From<vivarium_core::EditError> for EngineError {
    fn from(error: vivarium_core::EditError) -> Self {
        EngineError::Invalid(error.to_string())
    }
}

/// A stable code the UI can switch on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ErrorCode {
    /// The folder is not an author space.
    NotASpace,
    /// A work or branch is not there.
    NotFound,
    /// The file changed outside Vivarium; nothing was written.
    ExternalEditConflict,
    /// The text could not be written; nothing was written.
    SaveFailed,
    /// The comment can no longer be applied at its original quote.
    StaleComment,
    /// The destination folder is already taken.
    FolderTaken,
    /// The branch's text is approved or published and locked; nothing was written.
    Locked,
    /// Something has to end first, a run of the AI or a conversion; nothing changed.
    Busy,
    /// The request does not make sense.
    Invalid,
    /// A file could not be read or created.
    Io,
    /// A HEIC picture: the author can export it as JPEG.
    MediaHeic,
    /// A file that is not a picture, sound or film Vivarium shows.
    MediaUnsupported,
    /// A file over 50 MB.
    MediaTooBig,
}

/// What a failed command returns.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ApiError {
    /// The stable code.
    pub code: ErrorCode,
    /// Details for logs, never shown as they are.
    pub detail: Option<String>,
}

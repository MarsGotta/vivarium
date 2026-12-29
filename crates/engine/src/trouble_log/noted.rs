//! For what the program goes on without: the error is written by its kind, never by its words.

use std::io;

use super::{Level, Line, note};
use crate::error::EngineError;
use crate::store::WriteError;

/// What an error may add to a line: fixed words and numbers.
pub(crate) trait Why {
    /// The line with why, or none when nothing was lost: what was to be removed was not there.
    fn why(&self, line: Line) -> Option<Line>;
}

impl Why for io::Error {
    fn why(&self, line: Line) -> Option<Line> {
        if self.kind() == io::ErrorKind::NotFound {
            return None;
        }
        let line = line.code(&format!("{:?}", self.kind()));
        Some(match self.raw_os_error() {
            Some(number) => line.num("os-error", number),
            None => line,
        })
    }
}

impl Why for rustix::io::Errno {
    fn why(&self, line: Line) -> Option<Line> {
        io::Error::from(*self).why(line)
    }
}

impl Why for EngineError {
    fn why(&self, line: Line) -> Option<Line> {
        Some(line.code(&format!("{:?}", self.to_api().code)))
    }
}

/// The name of the variant alone: what it carries may be anything.
fn variant(error: &impl std::fmt::Debug) -> String {
    let whole = format!("{error:?}");
    whole
        .split(['(', ' ', '{'])
        .next()
        .unwrap_or_default()
        .to_owned()
}

impl Why for crate::engine::SyncError {
    fn why(&self, line: Line) -> Option<Line> {
        Some(line.code(&variant(self)))
    }
}

impl Why for crate::engine::LandingNotDone {
    fn why(&self, line: Line) -> Option<Line> {
        Some(line.code(&variant(self)))
    }
}

impl Why for crate::store::cloud::RemoteError {
    fn why(&self, line: Line) -> Option<Line> {
        Some(line.code(&variant(self)))
    }
}

impl Why for serde_json::Error {
    fn why(&self, line: Line) -> Option<Line> {
        Some(line.code("unreadable").num("at-line", self.line() as u32))
    }
}

/// A result whose failure does not stop anything, but is worth knowing about afterwards.
pub(crate) trait Heeded<T> {
    /// The value, with a warning written when there is none.
    fn noted(self, area: &'static str, what: &'static str) -> Option<T>;
}

impl<T> Heeded<T> for Option<T> {
    fn noted(self, area: &'static str, what: &'static str) -> Option<T> {
        if self.is_none() {
            note(Level::Warn, Line::new(area, what));
        }
        self
    }
}

impl Why for WriteError {
    fn why(&self, line: Line) -> Option<Line> {
        match self {
            WriteError::Changed => Some(line.code("changed-outside")),
            WriteError::Io(error) => error.why(line),
        }
    }
}

impl<T, E: Why> Heeded<T> for Result<T, E> {
    fn noted(self, area: &'static str, what: &'static str) -> Option<T> {
        match self {
            Ok(value) => Some(value),
            Err(error) => {
                if let Some(line) = error.why(Line::new(area, what)) {
                    note(Level::Warn, line);
                }
                None
            }
        }
    }
}

/// Writes that something was given up about the file or work `id`.
pub(crate) fn gave_up(area: &'static str, what: &'static str, id: &str) {
    note(Level::Warn, Line::new(area, what).id("id", id));
}

//! The record of what goes wrong: one file a day outside the author's space, read after an error.
//!
//! This module is the only thing that writes there. Nothing the author writes reaches it: a line is
//! made of fixed words, codes, numbers and ids, and every value that is not a fixed word goes through
//! `clean`, which drops whatever does not look like an id or a path. Writing is done by one thread:
//! nothing waits for the disk, and what the disk refuses is dropped in silence.

mod clean;
mod files;
mod line;
mod noted;
mod panics;
mod screen;
#[cfg(test)]
mod tests;

pub use clean::{error_kind, git_kind};
pub use line::{Level, Line};
pub(crate) use noted::{Heeded, Why, gave_up, variant};
pub use screen::{ScreenTrouble, note_from_screen};

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError, SyncSender, sync_channel};
use std::sync::{Arc, OnceLock};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use files::{Book, Stamp};

/// The offset from UTC, in seconds east, at a number of seconds since 1970: the app's own zone.
pub type Offset = fn(i64) -> i32;

/// Lines waiting for the writer; past these they are dropped, so that no caller ever waits.
const WAITING: usize = 512;
/// How often the writer looks for repeated lines whose minute is over.
const TICK: Duration = Duration::from_secs(5);
/// The longest a close or a panic waits for the lines already sent.
const DRAIN: Duration = Duration::from_millis(500);

enum Message {
    Line(Box<(Stamp, Level, Line)>),
    Flush(SyncSender<()>),
}

struct Sink {
    send: SyncSender<Message>,
    offset: Offset,
    folder: PathBuf,
}

static SINK: OnceLock<Arc<Sink>> = OnceLock::new();

/// Starts the record in `folder`; until then every line is dropped. Only the first call counts. From
/// here on a panic is written too.
pub fn open(folder: &Path, home: Option<&Path>, offset: Offset) {
    if let Some(home) = home {
        clean::keep_home(home);
    }
    let (send, inbox) = sync_channel(WAITING);
    let sink = Arc::new(Sink {
        send,
        offset,
        folder: folder.to_owned(),
    });
    if SINK.set(sink).is_err() {
        return;
    }
    let book = Book::new(folder.to_owned());
    let spawned = thread::Builder::new()
        .name("vivarium-record".to_owned())
        .spawn(move || write_from(book, &inbox));
    // Without its thread the record keeps nothing: there is nowhere to say so.
    drop(spawned);
    panics::watch();
}

#[cfg(test)]
thread_local! {
    static HEARD: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// The lines this thread noted, wherever the record is.
#[cfg(test)]
pub(crate) fn heard() -> Vec<String> {
    HEARD.with_borrow(Clone::clone)
}

/// Writes one line, without waiting.
pub fn note(level: Level, line: Line) {
    #[cfg(test)]
    HEARD.with_borrow_mut(|heard| heard.push(format!("{line:?}")));
    let Some(sink) = SINK.get() else { return };
    let message = Message::Line(Box::new((now(sink.offset), level, line)));
    // A full queue means a disk that does not answer: the line is let go.
    drop(sink.send.try_send(message));
}

/// Waits, for a moment at most, until the lines already sent are in their file.
pub fn flush() {
    let Some(sink) = SINK.get() else { return };
    let (done, wait) = sync_channel(1);
    if sink.send.try_send(Message::Flush(done)).is_ok() {
        wait.recv_timeout(DRAIN).ok();
    }
}

/// The file of today, if the record is open and has one.
#[must_use]
pub fn todays_file() -> Option<PathBuf> {
    flush();
    let sink = SINK.get()?;
    files::latest_of(&sink.folder, &now(sink.offset).day)
}

/// The folder the record is kept in.
#[must_use]
pub fn folder() -> Option<PathBuf> {
    SINK.get().map(|sink| sink.folder.clone())
}

/// Every line still kept, oldest first, for the author to hand over.
#[must_use]
pub fn everything() -> String {
    flush();
    folder().map_or_else(String::new, |folder| files::whole(&folder))
}

/// Says that the app is running, and writes a warning when the last run never said it had closed.
pub fn mark_running() {
    let Some(folder) = folder() else { return };
    if files::mark_running(&folder) {
        note(Level::Warn, Line::new("app", "last-run-did-not-close"));
    }
}

/// Writes the close of the app and takes the mark of a running app away.
pub fn mark_closed() {
    note(Level::Info, Line::new("app", "close"));
    flush();
    if let Some(folder) = folder() {
        files::mark_closed(&folder);
    }
}

fn now(offset: Offset) -> Stamp {
    let since = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let seconds = i64::try_from(since.as_secs()).unwrap_or_default();
    Stamp::of(seconds, offset(seconds), since.subsec_millis())
}

fn write_from(mut book: Book, inbox: &Receiver<Message>) {
    loop {
        match inbox.recv_timeout(TICK) {
            Ok(Message::Line(line)) => {
                let (stamp, level, line) = *line;
                book.write(&stamp, level, &line, std::time::Instant::now());
            }
            Ok(Message::Flush(done)) => {
                book.close_repeats(None);
                done.send(()).ok();
            }
            Err(RecvTimeoutError::Timeout) => {
                book.close_repeats(Some(std::time::Instant::now()));
            }
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

//! The files of the record: one a day, another when one grows past two megabytes, two weeks and ten
//! megabytes in all, and the same line within a minute written once with how many times.

use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use super::line::{Level, Line};

/// What one file may weigh before the day goes on in another.
pub(super) const FILE_MOST: u64 = 2 * 1024 * 1024;
/// What all of them may weigh.
pub(super) const ALL_MOST: u64 = 10 * 1024 * 1024;
/// How many days are kept, today among them.
pub(super) const DAYS_KEPT: i64 = 14;
/// How long the same line is only counted.
pub(super) const REPEAT: Duration = Duration::from_secs(60);
/// The file that says the app is running.
const RUNNING: &str = "running";

/// A moment: its day, the whole of it as a line begins, and its day's number.
#[derive(Debug, Clone)]
pub(super) struct Stamp {
    pub(super) day: String,
    pub(super) text: String,
}

impl Stamp {
    pub(super) fn of(seconds: i64, offset: i32, millis: u32) -> Self {
        let instant = vivarium_core::instant_text(seconds, offset);
        let day = instant.get(..10).unwrap_or_default().to_owned();
        let time = instant.get(11..19).unwrap_or_default();
        let text = format!("{day} {time}.{millis:03}");
        Self { day, text }
    }
}

/// A line written less than a minute ago and said again since.
struct Repeated {
    since: Instant,
    times: u32,
    last: Stamp,
    level: Level,
    line: Line,
}

/// The files of one folder, written by one hand.
pub(super) struct Book {
    folder: PathBuf,
    open: Option<(File, String, u64)>,
    repeats: HashMap<String, Repeated>,
}

impl Book {
    pub(super) fn new(folder: PathBuf) -> Self {
        Self {
            folder,
            open: None,
            repeats: HashMap::new(),
        }
    }

    /// Writes a line, or only counts it when it was written less than a minute ago.
    pub(super) fn write(&mut self, stamp: &Stamp, level: Level, line: &Line, at: Instant) {
        self.close_repeats(Some(at));
        let said = format!("{} {}", level.word(), line.what_it_says());
        if let Some(seen) = self.repeats.get_mut(&said) {
            seen.times += 1;
            seen.last = stamp.clone();
            return;
        }
        let (since, times) = (at, 0);
        let repeated = Repeated {
            since,
            times,
            last: stamp.clone(),
            level,
            line: line.clone(),
        };
        self.repeats.insert(said, repeated);
        self.put(stamp, &line.text(&stamp.text, level, 1));
    }

    /// Writes how many times the lines whose minute is over were said again; all of them without a moment.
    pub(super) fn close_repeats(&mut self, at: Option<Instant>) {
        let over = |seen: &Repeated| {
            at.is_none_or(|at| at.saturating_duration_since(seen.since) >= REPEAT)
        };
        let done: Vec<String> = self
            .repeats
            .iter()
            .filter(|(_, seen)| over(seen))
            .map(|(said, _)| said.clone())
            .collect();
        for said in done {
            let Some(seen) = self.repeats.remove(&said) else {
                continue;
            };
            if seen.times > 0 {
                let text = seen.line.text(&seen.last.text, seen.level, seen.times + 1);
                self.put(&seen.last, &text);
            }
        }
    }

    /// Appends to the day's file. What the disk refuses is dropped.
    fn put(&mut self, stamp: &Stamp, text: &str) {
        let length = text.len() as u64 + 1;
        let fits = self
            .open
            .as_ref()
            .is_some_and(|(_, day, size)| *day == stamp.day && size + length <= FILE_MOST);
        if !fits {
            self.open = self.file_for(&stamp.day, length);
        }
        if let Some((file, _, size)) = &mut self.open
            && file.write_all(format!("{text}\n").as_bytes()).is_ok()
        {
            *size += length;
        }
    }

    /// The day's last file while it has room, or the next one, with the old ones pruned first.
    fn file_for(&self, day: &str, length: u64) -> Option<(File, String, u64)> {
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&self.folder)
            .ok()?;
        prune(&self.folder, day);
        let (mut part, _) = parts_of(&self.folder, day)
            .last()
            .cloned()
            .unwrap_or((1, 0));
        let size = fs::metadata(self.folder.join(name_of(day, part))).map_or(0, |file| file.len());
        if size + length > FILE_MOST {
            part += 1;
        }
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .mode(0o600)
            .open(self.folder.join(name_of(day, part)))
            .ok()?;
        let size = file.metadata().ok()?.len();
        Some((file, day.to_owned(), size))
    }
}

/// `vivarium-2026-12-28.log`, then `vivarium-2026-12-28.2.log`.
pub(super) fn name_of(day: &str, part: u32) -> String {
    if part <= 1 {
        format!("vivarium-{day}.log")
    } else {
        format!("vivarium-{day}.{part}.log")
    }
}

/// The day and the part a file of the record is named for; nothing for any other file.
fn named(name: &str) -> Option<(String, u32)> {
    let rest = name.strip_prefix("vivarium-")?.strip_suffix(".log")?;
    let (day, part) = match rest.split_once('.') {
        Some((day, part)) => (day, part.parse().ok()?),
        None => (rest, 1),
    };
    day_number(day)?;
    Some((day.to_owned(), part))
}

/// The files of the record, oldest first, with what each weighs.
fn kept(folder: &Path) -> Vec<(String, u32, u64)> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut kept: Vec<_> = entries
        .flatten()
        .filter_map(|entry| {
            let (day, part) = named(entry.file_name().to_str()?)?;
            Some((day, part, entry.metadata().ok()?.len()))
        })
        .collect();
    kept.sort();
    kept
}

fn parts_of(folder: &Path, day: &str) -> Vec<(u32, u64)> {
    kept(folder)
        .into_iter()
        .filter(|(of, _, _)| of == day)
        .map(|(_, part, size)| (part, size))
        .collect()
}

/// The last file of `day`, if it has one.
pub(super) fn latest_of(folder: &Path, day: &str) -> Option<PathBuf> {
    let (part, _) = *parts_of(folder, day).last()?;
    Some(folder.join(name_of(day, part)))
}

/// Takes away the files over two weeks old, then the oldest until there is room for one more.
pub(super) fn prune(folder: &Path, today: &str) {
    let Some(today) = day_number(today) else {
        return;
    };
    let files = kept(folder);
    let mut weight: u64 = files.iter().map(|(_, _, size)| size).sum();
    for (day, part, size) in files {
        let old = day_number(&day).is_some_and(|day| today - day >= DAYS_KEPT);
        if !old && weight <= ALL_MOST - FILE_MOST {
            continue;
        }
        if fs::remove_file(folder.join(name_of(&day, part))).is_ok() {
            weight -= size;
        }
    }
}

/// The number of a `YYYY-MM-DD` day, counting from 1970-01-01.
fn day_number(day: &str) -> Option<i64> {
    let mut pieces = day.splitn(3, '-').map(|piece| piece.parse::<i64>().ok());
    let (year, month, day) = (pieces.next()??, pieces.next()??, pieces.next()??);
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let of_era = year.rem_euclid(400);
    let of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    Some(era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719_468)
}

/// Every file kept, one after another.
pub(super) fn whole(folder: &Path) -> String {
    kept(folder)
        .into_iter()
        .filter_map(|(day, part, _)| fs::read_to_string(folder.join(name_of(&day, part))).ok())
        .collect()
}

/// Leaves the mark of a running app, and says whether one was there already.
pub(super) fn mark_running(folder: &Path) -> bool {
    let mark = folder.join(RUNNING);
    let there = mark.exists();
    let made = fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder)
        .and_then(|()| {
            OpenOptions::new()
                .create(true)
                .truncate(true)
                .write(true)
                .mode(0o600)
                .open(&mark)
        });
    // A folder that refuses the mark only means the next start cannot tell how this one ended.
    drop(made);
    there
}

pub(super) fn mark_closed(folder: &Path) {
    // One that stays says the next time that this run did not close, which the log then shows.
    drop(fs::remove_file(folder.join(RUNNING)));
}

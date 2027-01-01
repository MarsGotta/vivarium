//! Previous branch paths remain valid references inside Vivarium.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::io;
use std::path::Path;

use serde_json::Value;

use crate::base::trouble_log::Heeded;
use crate::store::layout::{self, LOCATIONS};
use crate::store::{Change, Directory};

/// What a set of written changes leaves in the file of the branch `id`, which they took from its place: a move says where it
/// went in the record of places, and a move taken back says it the other way round. None when its file is nowhere.
pub(crate) fn taken_to<'a>(changes: &'a [Change], id: &str) -> Option<&'a Change> {
    let record = changes
        .iter()
        .find(|change| change.path == Path::new(LOCATIONS))?;
    let places = |bytes: &Option<Vec<u8>>| -> BTreeMap<String, String> {
        let read = bytes.as_deref().map(serde_json::from_slice);
        read.and_then(Result::ok).unwrap_or_default()
    };
    let (before, after) = (places(&record.before), places(&record.after));
    let back = before.iter().filter(|(_, now)| *now == id);
    after
        .get(id)
        .into_iter()
        .chain(back.map(|(past, _)| past))
        .find_map(|place| {
            let there = |change: &&Change| change.path == Path::new(place);
            changes
                .iter()
                .find(there)
                .filter(|change| change.after.is_some())
        })
}

#[derive(Default)]
pub(crate) struct Locations {
    before: Option<Vec<u8>>,
    moved: BTreeMap<String, String>,
}

impl Locations {
    pub(crate) fn read(work: &Directory) -> io::Result<Self> {
        match work.read(Path::new(LOCATIONS)) {
            Ok(bytes) => {
                let moved: BTreeMap<String, String> = serde_json::from_slice(&bytes)?;
                if moved
                    .iter()
                    .any(|(from, to)| !layout::valid_id(from) || !layout::valid_id(to))
                {
                    return Err(io::Error::other("invalid branch location"));
                }
                Ok(Self {
                    before: Some(bytes),
                    moved,
                })
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error),
        }
    }

    pub(crate) fn current<'a>(&'a self, path: &'a str) -> &'a str {
        self.moved.get(path).map_or(path, String::as_str)
    }

    /// The places the branch now at `path` had before.
    pub(crate) fn past<'a>(&'a self, path: &'a str) -> impl Iterator<Item = &'a str> {
        self.moved
            .iter()
            .filter(move |(past, now)| *now == path && *past != path)
            .map(|(past, _)| past.as_str())
    }

    /// The line of the decision journal with its branch called by where it is now.
    fn followed<'a>(&self, line: &'a str) -> Cow<'a, str> {
        let Ok(mut entry) = serde_json::from_str::<Value>(line) else {
            return line.into();
        };
        let was = entry["branch"].as_str().unwrap_or_default();
        let now = self.current(was);
        if now == was {
            return line.into();
        }
        entry["branch"] = now.into();
        entry.to_string().into()
    }

    pub(super) fn available(&self, path: &str, source: Option<&str>) -> bool {
        self.moved
            .get(path)
            .is_none_or(|current| Some(current.as_str()) == source)
    }

    pub(super) fn moved_all(&mut self, moves: &[(String, String)]) -> io::Result<Change> {
        for (from, to) in moves {
            self.moved.retain(|past, _| past != to);
            for current in self.moved.values_mut().filter(|current| *current == from) {
                *current = to.to_owned();
            }
            self.moved.insert(from.to_owned(), to.to_owned());
        }
        let mut after = serde_json::to_vec(&self.moved)?;
        after.push(b'\n');
        Ok(Change {
            path: LOCATIONS.into(),
            before: self.before.clone(),
            after: Some(after),
            permissions: None,
        })
    }
}

/// The decision journal with each branch called by where it is now, empty when there is none. The journal is only ever added
/// to, so what was decided before a move says where the branch was.
pub(crate) fn decision_journal(work: &Directory) -> String {
    let read = work.read(Path::new(".vivarium/decisions.jsonl"));
    let log = read
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .unwrap_or_default();
    let locations = Locations::read(work).noted("work", "moves-unread");
    let locations = locations.unwrap_or_default();
    let lines: Vec<_> = log.lines().map(|line| locations.followed(line)).collect();
    lines.join("\n")
}

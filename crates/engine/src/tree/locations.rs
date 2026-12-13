//! Previous branch paths remain valid references inside Vivarium.

use std::{collections::BTreeMap, io, path::Path};

use crate::store::{Change, Directory};

pub(crate) const LOCATIONS: &str = ".vivarium/branch-locations.json";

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
                    .any(|(from, to)| !super::valid_id(from) || !super::valid_id(to))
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

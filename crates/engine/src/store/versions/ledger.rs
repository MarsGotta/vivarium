//! A note of what one side of a sync does to its files, written as it goes, so that a sync cut in the middle is known for what it
//! did. It names everything that is about to be done, then a line as each thing is done or let go. After a cut only the first
//! thing without a line can be half known, and its file tells: it holds what was going to be written, or it does not.

use std::fs::File;
use std::io::{self, Write as _};
use std::os::fd::AsFd;
use std::path::Path;

use rustix::fs::{Mode, OFlags, openat};
use serde::{Deserialize, Serialize};

use super::files::replace;
use crate::store::Directory;
use crate::store::places::Agreed;

/// What is about to be done at a path of this side: what it holds now and what it will.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Planned {
    pub(crate) at: String,
    pub(crate) before: Option<String>,
    pub(crate) after: Option<String>,
    /// What both sides hold once it is done.
    pub(crate) agreed: Vec<Agreed>,
}

#[derive(Serialize, Deserialize)]
enum Line {
    /// What the note is about, and in which author space it was done.
    Of {
        id: String,
        space: Option<String>,
    },
    Plan(Planned),
    /// The thing with this number, counting from 0, was done, or let go.
    Done(usize, bool),
    /// What was done until here is in the history.
    Recorded,
}

/// The note while it is being written.
pub(crate) struct Ledger {
    file: File,
    planned: usize,
}

fn line_of(line: &Line) -> io::Result<Vec<u8>> {
    let mut bytes = serde_json::to_vec(line).map_err(io::Error::other)?;
    bytes.push(b'\n');
    Ok(bytes)
}

fn appending(folder: &Directory, path: &str) -> io::Result<File> {
    let path = Path::new(path);
    let name = path
        .file_name()
        .ok_or_else(|| io::Error::other("no name"))?;
    let flags = OFlags::WRONLY | OFlags::APPEND | OFlags::NOFOLLOW | OFlags::CLOEXEC;
    let parent = folder.parent_of(path, false)?;
    Ok(openat(parent.as_fd(), Path::new(name), flags, Mode::empty()).map(File::from)?)
}

impl Ledger {
    /// Starts the note at `path`, in place of the last one, about `of` in the author space `space`.
    pub(crate) fn start(
        folder: &Directory,
        path: &str,
        of: &str,
        space: Option<String>,
    ) -> io::Result<Self> {
        let id = of.to_owned();
        replace(folder, path, &line_of(&Line::Of { id, space })?)?;
        Ok(Self {
            file: appending(folder, path)?,
            planned: 0,
        })
    }

    /// Goes on with the note at `path`, when it is about `of`.
    pub(crate) fn go_on(folder: &Directory, path: &str, of: &str) -> io::Result<Option<Self>> {
        let Some(past) = Past::read(folder, path).filter(|past| past.of == of) else {
            return Ok(None);
        };
        Ok(Some(Self {
            file: appending(folder, path)?,
            planned: past.plan.len(),
        }))
    }

    /// Names what is about to be done, before any of it is, and says the number of the first.
    pub(crate) fn plan<'a>(
        &mut self,
        planned: impl IntoIterator<Item = &'a Planned>,
    ) -> io::Result<usize> {
        let first = self.planned;
        let mut bytes = Vec::new();
        for one in planned {
            bytes.extend(line_of(&Line::Plan(one.clone()))?);
            self.planned += 1;
        }
        self.file.write_all(&bytes)?;
        self.file.sync_data()?;
        Ok(first)
    }

    /// Notes that the thing with this number was done, or let go.
    pub(crate) fn note(&mut self, number: usize, done: bool) -> io::Result<()> {
        self.file.write_all(&line_of(&Line::Done(number, done))?)
    }

    /// Notes that what was done until here is in the history.
    pub(crate) fn recorded(&mut self) -> io::Result<()> {
        self.file.write_all(&line_of(&Line::Recorded)?)
    }
}

/// A note as it was left.
pub(crate) struct Past {
    of: String,
    pub(crate) space: Option<String>,
    plan: Vec<(Planned, Option<bool>)>,
    pub(crate) recorded: bool,
}

impl Past {
    /// Reads the note at `path`. A line cut in the middle was not written.
    pub(crate) fn read(folder: &Directory, path: &str) -> Option<Self> {
        let bytes = folder.read(Path::new(path)).ok()?;
        let mut lines = bytes
            .split(|byte| *byte == b'\n')
            .map_while(|line| serde_json::from_slice::<Line>(line).ok());
        let Some(Line::Of { id: of, space }) = lines.next() else {
            return None;
        };
        let mut past = Self {
            of,
            space,
            plan: Vec::new(),
            recorded: false,
        };
        for line in lines {
            match line {
                Line::Of { .. } => return None,
                Line::Plan(planned) => past.plan.push((planned, None)),
                Line::Done(number, done) => past.plan.get_mut(number)?.1 = Some(done),
                Line::Recorded => past.recorded = true,
            }
        }
        Some(past)
    }

    pub(crate) fn is_of(&self, of: &str) -> bool {
        self.of == of
    }

    /// The paths this side was going to write.
    pub(crate) fn paths(&self) -> impl Iterator<Item = &str> {
        self.plan.iter().map(|(planned, _)| planned.at.as_str())
    }

    /// What both sides hold because of what was done. `landed` says whether a path holds what was going to be put there.
    pub(crate) fn agreed(self, landed: impl Fn(&Planned) -> bool) -> Vec<Agreed> {
        let half_known = self.plan.iter().position(|(_, done)| done.is_none());
        self.plan
            .into_iter()
            .enumerate()
            .filter(|(number, (planned, done))| {
                done.unwrap_or_else(|| Some(*number) == half_known && landed(planned))
            })
            .flat_map(|(_, (planned, _))| planned.agreed)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;

    const NOTE: &str = "sync/note.jsonl";

    fn planned(path: &str) -> Planned {
        Planned {
            at: path.to_owned(),
            before: Some("old".to_owned()),
            after: Some("new".to_owned()),
            agreed: vec![Agreed::Text {
                path: path.to_owned(),
                hash: Some("new".to_owned()),
            }],
        }
    }

    #[test]
    fn after_a_cut_the_file_tells_whether_the_last_thing_was_done() -> Result<(), Box<dyn Error>> {
        let folder = tempfile::tempdir()?;
        let folder = Directory::open(folder.path())?;
        let plan: Vec<Planned> = ["a", "b", "c", "d"].map(planned).to_vec();
        let mut ledger = Ledger::start(&folder, NOTE, "one", None)?;
        assert_eq!(ledger.plan(&plan)?, 0);
        ledger.note(0, true)?;
        ledger.note(1, false)?;
        let past = |now: &str| -> Vec<Agreed> {
            Past::read(&folder, NOTE).map_or_else(Vec::new, |past| {
                past.agreed(|planned| planned.after.as_deref() == Some(now))
            })
        };
        let agreed = |at: &[usize]| -> Vec<Agreed> {
            at.iter().flat_map(|at| plan[*at].agreed.clone()).collect()
        };
        assert_eq!(past("old"), agreed(&[0]));
        assert_eq!(past("new"), agreed(&[0, 2]), "never the ones after it");
        // A line cut in the middle was not written.
        appending(&folder, NOTE)?.write_all(b"{\"Done\":[2,tr")?;
        assert_eq!(past("old"), agreed(&[0]));
        Ok(())
    }

    #[test]
    fn a_note_goes_on_only_when_it_is_about_the_same() -> Result<(), Box<dyn Error>> {
        let folder = tempfile::tempdir()?;
        let folder = Directory::open(folder.path())?;
        let mut first = Ledger::start(&folder, NOTE, "one", None)?;
        assert_eq!(first.plan(&[planned("a")])?, 0);
        assert!(Ledger::go_on(&folder, NOTE, "two")?.is_none());
        let mut same = Ledger::go_on(&folder, NOTE, "one")?.ok_or("no note")?;
        assert_eq!(same.plan(&[planned("b")])?, 1);
        same.recorded()?;
        let past = Past::read(&folder, NOTE);
        let past = past.map(|past| (past.recorded, past.is_of("one")));
        assert_eq!(past, Some((true, true)));
        Ok(())
    }
}

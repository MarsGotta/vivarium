//! What this device's disk did not take: it is tried again each turn, and a file she changed meanwhile is joined with what
//! the version holds, or asked about.

use std::path::Path;

use crate::base::trouble_log::Heeded;
use crate::cloud::land::made_by;
use crate::cloud::{self, Disk, Side, Unwritten, Waiting};
use crate::engine::Engine;
use crate::store::{self, Directory};

/// Who wrote what the version holds, told before her own changes go on top of it.
pub(super) struct Theirs {
    who: (Option<String>, u32),
    mark: Option<String>,
}

impl Theirs {
    pub(super) fn of(root: &Path) -> Theirs {
        let git = store::cloud_git(root);
        Theirs {
            who: made_by(&git, "HEAD"),
            mark: cloud::mark_of(&git, "HEAD"),
        }
    }
}

/// Whether she changed it: there is something of hers to read, and it is neither what was there nor what the version says.
fn changed(git: &store::Git, waits: &Unwritten, now: &Disk) -> bool {
    waits.untouched(git, now) == Some(false) && waits.landed(git, now) == Some(false)
}

impl Engine {
    /// Writes what waits and can be written now, over files she has not touched.
    pub(super) fn write_what_waits(&self, root: &Path) {
        let (Ok(space), Ok(waiting)) = (Directory::open(root), cloud::unwritten(root)) else {
            return;
        };
        let git = store::cloud_git(root);
        let mut left = waiting.clone();
        for (path, waits) in &waiting {
            let now = Disk::of(&space, path);
            let landed = waits.landed(&git, &now) == Some(true)
                || waits.still(&git, &now) == Some(true)
                    && self.write_again(&space, (path, waits), &now, &waiting);
            if landed {
                left.remove(path);
            }
        }
        keep(root, &waiting, &left);
    }

    fn write_again(
        &self,
        space: &Directory,
        (path, waits): (&str, &Unwritten),
        now: &Disk,
        waiting: &Waiting,
    ) -> bool {
        let Some(version) = waits.version_bytes(&store::cloud_git(space.path())) else {
            return false;
        };
        let side = over(path, now, version);
        (self.write_side(space, &side, side.was.as_ref(), waiting)).is_ok()
    }

    /// Joins or asks about each file that waits and she changed, whose own text is in a version by now. Says whether anything
    /// was written.
    pub(super) fn ask_about_what_waits(&self, root: &Path, theirs: &Theirs) -> bool {
        let (Ok(space), Ok(waiting)) = (Directory::open(root), cloud::unwritten(root)) else {
            return false;
        };
        let git = store::cloud_git(root);
        let mut left = waiting.clone();
        for (path, waits) in &waiting {
            if changed(&git, waits, &Disk::of(&space, path))
                && self
                    .contest(&space, (path, waits), theirs, &waiting)
                    .is_some()
            {
                left.remove(path);
            }
        }
        keep(root, &waiting, &left);
        left.len() != waiting.len()
    }

    fn contest(
        &self,
        space: &Directory,
        (path, waits): (&str, &Unwritten),
        theirs: &Theirs,
        waiting: &Waiting,
    ) -> Option<()> {
        let root = space.path();
        let settings = self.connected(root)?;
        let asker = cloud::Asker {
            name: &settings.device_name,
            id: &settings.device_id,
        };
        let now = Disk::of(space, path);
        let git = store::cloud_git(root);
        let was = waits.was.read(&git);
        let version = waits.version_bytes(&git)?;
        let versions =
            [was.as_ref(), now.bytes(), version.as_ref()].map(|bytes| bytes.map(Vec::as_slice));
        let who = theirs.who.clone();
        let (written, question) = cloud::contest(&git, path, versions, who, asker)?;
        // The question first: a cut after it leaves her words and the question, never one of the two alone.
        if let Some(mut question) = question {
            question.device_id.clone_from(&theirs.mark);
            let told = serde_json::to_vec_pretty(&question).ok()?;
            let relative = Path::new(&question.file()).to_owned();
            space.parent_of(&relative, true).ok()?;
            store::create_in(space, &relative, &told).ok()?;
        }
        let side = over(path, &now, Some(written));
        self.write_side(space, &side, side.was.as_ref(), waiting)
            .ok()
    }
}

/// A write of `version` over what the disk holds.
fn over(path: &str, disk: &Disk, version: Option<Vec<u8>>) -> Side {
    Side {
        path: path.to_owned(),
        was: disk.bytes().cloned(),
        now: version,
        carried: false,
    }
}

fn keep(root: &Path, before: &Waiting, left: &Waiting) {
    if before != left {
        // A note that cannot be saved is read again as it was: what landed already says what it holds.
        cloud::save_unwritten(root, left).noted("cloud", "held-back-not-saved");
    }
}

//! Bringing a whole space from the copy into an empty folder. The list of files comes first, then their contents a few at a time,
//! then the older versions the same way, so that a cut goes on from where it was and each file that arrived stays.

use std::collections::BTreeSet;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::super::git::{Git, Writing};
use super::transport::{Copy, RemoteError};
use super::{BRANCH, TRACKED, commit_at, empty_phone, line, point};

/// The file that says a folder is being filled from the copy, and by whom: the copy's address, the user and the device's name.
const PENDING: &str = "vivarium-cloud-bringing";
const REMOTE: &str = "vivarium-cloud";
/// The file that says she pressed «Parar»: the download waits for her to ask for it again.
const STOPPED: &str = "vivarium-cloud-stopped";
/// Which files of its list the download has written so far.
const ARRIVED: &str = "vivarium-cloud-arrived";
/// How many files are asked for at once.
const AT_ONCE: usize = 8;

/// The download of a space into `root`.
pub(crate) struct Download {
    root: PathBuf,
    copy: Copy,
}

/// A download that has not ended, with what is needed to go on with it. The key is not in it.
#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Pending {
    pub(crate) address: String,
    pub(crate) user: Option<String>,
    /// Whether `user` is an account signed in at GitHub.
    #[serde(default)]
    pub(crate) github: bool,
    pub(crate) device: String,
}

/// What a folder was being filled with, when it was cut.
fn pending_download(root: &Path) -> Option<Pending> {
    let pending = std::fs::read(root.join(".git").join(PENDING)).ok()?;
    serde_json::from_slice(&pending).ok()
}

/// What a folder was being filled with, only when `ours` says this installation began it: the folder says it, and a folder can
/// come from anywhere.
pub(crate) fn pending_download_if(
    root: &Path,
    ours: impl FnOnce(&Pending) -> bool,
) -> Option<Pending> {
    pending_download(root).filter(ours)
}

/// Whether a folder is being filled by somebody's download. It says nothing of where from.
pub(crate) fn half_filled(root: &Path) -> bool {
    pending_download(root).is_some()
}

/// Whether she stopped the download into `root`.
pub(crate) fn is_stopped(root: &Path) -> bool {
    root.join(".git").join(STOPPED).exists()
}

/// Keeps a download that has not ended from going on by itself, or lets it again. A file of its own, beside the one that says
/// the folder is being filled, which is never rewritten under a reader.
pub(crate) fn set_stopped(root: &Path, stopped: bool) {
    let file = root.join(".git").join(STOPPED);
    // What cannot be noted stops this attempt all the same.
    let _ = if !stopped {
        std::fs::remove_file(file)
    } else if pending_download(root).is_some() {
        std::fs::write(file, b"")
    } else {
        return;
    };
}

/// How far a download that was cut got: how many of the files its list names are in the folder, and how many it names.
pub(crate) fn reach(root: &Path) -> (usize, usize) {
    let args = ["ls-tree", "-r", "-z", "--name-only", "--full-tree", "HEAD"];
    let listed = Git::new(root).read(&args, &[]).unwrap_or_default();
    let names: Vec<&str> = listed
        .split(|byte| *byte == 0)
        .filter_map(|name| std::str::from_utf8(name).ok())
        .filter(|name| !name.is_empty())
        .collect();
    let there = |name: &&&str| std::fs::symlink_metadata(root.join(name)).is_ok();
    (names.iter().filter(there).count(), names.len())
}

/// Starts, or takes up again, the download into `root`: an empty folder, one that does not exist, or one left half filled.
pub(crate) fn begin(root: &Path, copy: Copy, device: &str) -> io::Result<Download> {
    let pending = pending_download(root);
    if pending
        .as_ref()
        .is_some_and(|pending| pending.address != copy.address)
    {
        return Err(io::ErrorKind::DirectoryNotEmpty.into());
    }
    if pending.is_none() {
        take_the_folder(root)?;
        Git::new(root).init()?;
        let pending = Pending {
            address: copy.address.clone(),
            user: copy.user(),
            github: copy.github.is_some(),
            device: device.to_owned(),
        };
        std::fs::write(
            root.join(".git").join(PENDING),
            serde_json::to_vec(&pending)?,
        )?;
    }
    set_stopped(root, false);
    Ok(Download {
        root: root.to_path_buf(),
        copy,
    })
}

/// An empty folder, made when there is none, or a phone's space with nothing of hers.
fn take_the_folder(root: &Path) -> io::Result<()> {
    std::fs::create_dir_all(root)?;
    if std::fs::read_dir(root)?.next().is_none() {
        return Ok(());
    }
    if !empty_phone::is_one(root)? {
        return Err(io::ErrorKind::DirectoryNotEmpty.into());
    }
    empty_phone::set_aside(root)
}

impl Download {
    fn git(&self) -> Git {
        Git::new(&self.root)
    }

    fn fetch(&self, more: &[&str]) -> Result<(), RemoteError> {
        let wanted = format!("+{BRANCH}:{TRACKED}");
        let mut args = vec!["fetch", "--quiet", "--no-tags", "--filter=blob:none"];
        args.extend_from_slice(more);
        args.extend([REMOTE, wanted.as_str()]);
        self.git().talk(&self.copy, &args, None).map(drop)
    }

    fn start_at_the_tip(&self) -> Result<(), RemoteError> {
        let failed = || RemoteError::Failed;
        self.fetch(&["--depth=1"])?;
        let tip = commit_at(&self.git(), TRACKED).ok_or_else(failed)?;
        point(&self.git(), BRANCH, &tip).ok_or_else(failed)?;
        self.git()
            .write(&["read-tree", "HEAD"], &[], Writing::default())
            .ok_or_else(failed)?;
        Ok(())
    }

    /// Brings the list of the space's files, and has the history be at the copy's tip: what she writes from now on goes on it.
    pub(crate) fn list(&self) -> Result<Vec<(String, String)>, RemoteError> {
        let failed = || RemoteError::Failed;
        let git = self.git();
        let url = format!("remote.{REMOTE}.url");
        git.write(
            &["config", &url, &self.copy.address],
            &[],
            Writing::default(),
        )
        .ok_or_else(failed)?;
        if commit_at(&git, BRANCH).is_none() {
            self.start_at_the_tip()?;
        }
        let listed = self
            .git()
            .read(&["ls-tree", "-r", "-z", "--full-tree", "HEAD"], &[])
            .ok_or_else(failed)?;
        Ok(listed
            .split(|byte| *byte == 0)
            .filter_map(|entry| {
                let (meta, path) = std::str::from_utf8(entry).ok()?.split_once('\t')?;
                let (mode, id) = meta.split_once(" blob ")?;
                (mode != "120000").then(|| (path.to_owned(), id.to_owned()))
            })
            .collect())
    }

    /// Which of these files have not arrived.
    fn missing(&self, ids: &[String]) -> Result<Vec<String>, RemoteError> {
        let input = ids.join("\n") + "\n";
        let writing = Writing {
            input: Some(input.as_bytes()),
            ..Writing::default()
        };
        let told = self
            .git()
            .write(&["cat-file", "--batch-check"], &[], writing)
            .ok_or(RemoteError::Failed)?;
        Ok(String::from_utf8_lossy(&told)
            .lines()
            .filter_map(|entry| entry.strip_suffix(" missing").map(str::to_owned))
            .collect())
    }

    /// Brings these files' contents, saying after each few how many of them are here. It ends there when told not to go on.
    pub(crate) fn contents(
        &self,
        ids: &[String],
        arrived: &mut dyn FnMut(usize) -> bool,
    ) -> Result<(), RemoteError> {
        if ids.is_empty() {
            return Ok(());
        }
        let missing = self.missing(ids)?;
        let mut here = ids.len().saturating_sub(missing.len());
        let mut go_on = arrived(here);
        for few in missing.chunks(AT_ONCE) {
            if !go_on {
                return Err(RemoteError::Failed);
            }
            let input = few.join("\n") + "\n";
            let args = [
                "-c",
                "fetch.negotiationAlgorithm=noop",
                "fetch",
                "--quiet",
                "--no-tags",
                "--no-write-fetch-head",
                "--recurse-submodules=no",
                "--filter=blob:none",
                "--stdin",
                REMOTE,
            ];
            self.git().talk(&self.copy, &args, Some(input.as_bytes()))?;
            here = (here + few.len()).min(ids.len());
            go_on = arrived(here);
        }
        Ok(())
    }

    /// The content of a file that arrived.
    pub(crate) fn content(&self, id: &str) -> Option<Vec<u8>> {
        self.git()
            .blobs(vec![id.to_owned()])
            .pop()
            .map(|(_, bytes)| bytes)
    }

    /// The files an earlier attempt wrote: what one of them holds since is what she wrote over the copy's.
    pub(crate) fn arrived(&self) -> BTreeSet<String> {
        std::fs::read(self.root.join(".git").join(ARRIVED))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    pub(crate) fn note_arrived(&self, paths: &BTreeSet<String>) -> io::Result<()> {
        let bytes = serde_json::to_vec(paths)?;
        std::fs::write(self.root.join(".git").join(ARRIVED), bytes)
    }

    /// The history the files come from.
    pub(crate) fn tip(&self) -> Git {
        self.git()
    }

    /// Brings the older versions, and lets go of what was only there to download.
    pub(crate) fn history(&self, go_on: &dyn Fn() -> bool) -> Result<(), RemoteError> {
        let failed = || RemoteError::Failed;
        if !go_on() {
            return Err(failed());
        }
        let shallow = self.root.join(".git/shallow").exists();
        if shallow {
            self.fetch(&["--unshallow"])?;
        }
        let told = self
            .git()
            .read(&["rev-list", "--objects", "--missing=print", TRACKED], &[])
            .ok_or_else(failed)?;
        let missing: Vec<String> = line(told)
            .lines()
            .filter_map(|entry| entry.strip_prefix('?').map(str::to_owned))
            .collect();
        self.contents(&missing, &mut |_| go_on())
    }

    pub(crate) fn finish(&self) -> io::Result<()> {
        let section = format!("remote.{REMOTE}");
        self.git().write(
            &["config", "--remove-section", &section],
            &[],
            Writing::default(),
        );
        // What was never noted is not there.
        let _ = std::fs::remove_file(self.root.join(".git").join(ARRIVED));
        set_stopped(&self.root, false);
        std::fs::remove_file(self.root.join(".git").join(PENDING))
    }
}

//! Reading the space's git history: when a file last changed in a version, and the bytes that version
//! saved. Nothing here writes: git is only asked questions that leave the repository as it was.

use std::path::Path;
use std::process::{Command, Stdio};

/// The first words of the message of the version a finished cycle close makes.
const CLOSE_VERSION: &str = "Ciclo cerrado: ";

/// The last version of the space that changed a file, and the file as that version saved it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Saved {
    /// When the version was made (its committer date), in seconds since 1970.
    pub(crate) committed: u32,
    /// The first line of the version's message.
    pub(crate) subject: String,
    /// The file as the version saved it.
    pub(crate) bytes: Vec<u8>,
}

impl Saved {
    /// Whether the version is a finished cycle close.
    pub(crate) fn is_close(&self) -> bool {
        self.subject.starts_with(CLOSE_VERSION)
    }
}

/// The last version that changed `file`, a path inside the space, and what it saved there. None when
/// the space is no git repository, no version has changed the file, or the last one removed it.
pub(crate) fn last_saved(root: &Path, file: &Path) -> Option<Saved> {
    let listing = git(
        root,
        &[
            "log",
            "-1",
            "--no-show-signature",
            "--format=%H%x00%ct%x00%s",
            "--",
        ],
        Some(file),
    )?;
    let listing = String::from_utf8(listing).ok()?;
    let mut fields = listing.trim_end().splitn(3, '\0');
    let version = fields.next().filter(|version| !version.is_empty())?;
    let committed = fields.next()?.parse().ok()?;
    let subject = fields.next()?.to_owned();
    let bytes = git(
        root,
        &[
            "cat-file",
            "blob",
            &format!("{version}:./{}", file.display()),
        ],
        None,
    )?;
    Some(Saved {
        committed,
        subject,
        bytes,
    })
}

/// Runs git in the space and returns what it printed, or none when it failed. Git never asks
/// anything, never takes a lock the author's own git would wait for, and reads the repository of
/// the space and no other.
fn git(root: &Path, args: &[&str], path: Option<&Path>) -> Option<Vec<u8>> {
    let mut command = Command::new("git");
    command
        .arg("--literal-pathspecs")
        .arg("-C")
        .arg(root)
        .args(args)
        .args(path)
        .env("GIT_OPTIONAL_LOCKS", "0")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .stdin(Stdio::null())
        .stderr(Stdio::null());
    let output = command.output().ok()?;
    output.status.success().then_some(output.stdout)
}

//! Reading the space's git history: when a file last changed in a version, and the bytes that version
//! saved. Nothing here writes: git is only asked questions that leave the repository as it was.

use std::collections::HashMap;
use std::path::Path;

use super::git::Git;

/// The first words of the message of the version a finished cycle close makes.
const CLOSE_VERSION: &str = "Ciclo cerrado: ";
/// The last words of the message of the version a bring-in makes.
pub(crate) const BROUGHT_IN: &str = " traído a Vivarium";
/// The first words of the message of the version that keeps a folder as it was before a bring-in.
pub(crate) const BEFORE_BRING_IN: &str = "Antes de traer ";
/// The last words of the message of the version that goes back from a bring-in.
pub(crate) const GONE_BACK: &str = " vuelve a como estaba";

/// Whether a version message says Vivarium made the version itself, not the author's work.
fn made_by_vivarium(subject: &str) -> bool {
    subject.starts_with(CLOSE_VERSION)
        || subject.starts_with(BEFORE_BRING_IN)
        || subject.ends_with(BROUGHT_IN)
        || subject.ends_with(GONE_BACK)
}

/// What the versions of a folder say about who wrote its files.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct Authorship {
    /// When each file under the folder last changed in a version that is the author's work, not
    /// one a bring-in or a close made, as seconds since 1970 and by path from the space's root.
    pub(crate) authored: HashMap<String, u32>,
    /// When the folder's last bring-in was versioned: every file it wrote was written before then.
    pub(crate) brought_in: Option<u32>,
}

/// The authorship of the files under `folder`, read from the space's versions. None when the space
/// is no git repository.
pub(crate) fn authorship(root: &Path, folder: &str) -> Option<Authorship> {
    let listing = Git::new(root).read(
        &[
            "log",
            "--no-show-signature",
            "--name-only",
            "-z",
            "--format=%x01%ct%x00%s",
        ],
        &[folder],
    )?;
    let listing = String::from_utf8_lossy(&listing);
    let mut found = Authorship::default();
    for record in listing.split('\u{1}').skip(1) {
        let mut fields = record.splitn(3, '\0');
        let (Some(committed), Some(subject), Some(files)) =
            (fields.next(), fields.next(), fields.next())
        else {
            continue;
        };
        let Ok(committed) = committed.parse::<u32>() else {
            continue;
        };
        if subject.ends_with(BROUGHT_IN) {
            found.brought_in = found.brought_in.max(Some(committed));
        }
        if made_by_vivarium(subject) {
            continue;
        }
        for file in files
            .split('\0')
            .map(str::trim)
            .filter(|file| !file.is_empty())
        {
            found.authored.entry(file.to_owned()).or_insert(committed);
        }
    }
    Some(found)
}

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
    let git = Git::new(root);
    let relative = file.to_str()?;
    let listing = git.read(
        &[
            "log",
            "-1",
            "--no-show-signature",
            "--format=%H%x00%ct%x00%s",
        ],
        &[relative],
    )?;
    let listing = String::from_utf8(listing).ok()?;
    let mut fields = listing.trim_end().splitn(3, '\0');
    let version = fields.next().filter(|version| !version.is_empty())?;
    let committed = fields.next()?.parse().ok()?;
    let subject = fields.next()?.to_owned();
    let blob = format!("{version}:./{relative}");
    let bytes = git.read(&["cat-file", "blob", blob.as_str()], &[])?;
    Some(Saved {
        committed,
        subject,
        bytes,
    })
}

/// A file a version removed from the space, and the version that removed it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Removed {
    /// The file's path from the space's root.
    pub(crate) path: String,
    /// The version that removed it.
    pub(crate) version: String,
    /// When that version was made, in seconds since 1970.
    pub(crate) committed: u32,
}

/// The files under `folder` that a version removed and the newest version does not hold, newest
/// removal first and each path once. A move is not a removal, and a file that a later version brought
/// back is not listed. None when the space is no git repository or git refused.
pub(crate) fn removed_under(root: &Path, folder: &str) -> Option<Vec<Removed>> {
    let held = Git::new(root).read(&["ls-tree", "-r", "--name-only", "-z", "HEAD"], &[folder])?;
    let held = String::from_utf8_lossy(&held);
    let held: std::collections::HashSet<&str> = held.split('\0').collect();
    let listing = Git::new(root).read(
        &[
            "log",
            "--no-show-signature",
            "--diff-filter=D",
            // A part moved and rewritten a good deal in one version is still a move.
            "-M30%",
            "--name-only",
            "-z",
            "--format=%x01%H%x00%ct",
        ],
        &[folder],
    )?;
    let listing = String::from_utf8_lossy(&listing);
    let mut found: Vec<Removed> = Vec::new();
    for record in listing.split('\u{1}').skip(1) {
        let mut fields = record.splitn(3, '\0');
        let (Some(version), Some(committed), Some(files)) =
            (fields.next(), fields.next(), fields.next())
        else {
            continue;
        };
        let Ok(committed) = committed.parse::<u32>() else {
            continue;
        };
        for path in files
            .split('\0')
            .map(str::trim)
            .filter(|file| !file.is_empty())
        {
            if !held.contains(path) && found.iter().all(|seen| seen.path != path) {
                found.push(Removed {
                    path: path.to_owned(),
                    version: version.to_owned(),
                    committed,
                });
            }
        }
    }
    Some(found)
}

/// The file as the version before its removal saved it.
pub(crate) fn before_removal(root: &Path, removed: &Removed) -> Option<Vec<u8>> {
    let blob = format!("{}^:./{}", removed.version, removed.path);
    Git::new(root).read(&["cat-file", "blob", blob.as_str()], &[])
}

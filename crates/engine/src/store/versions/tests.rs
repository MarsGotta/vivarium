//! Versions in a real repository: the author's space each test works in, and what several subjects ask of it.

mod contents;
mod deferred;
mod identity;
mod index_lock;
mod reading;
mod repository;
mod restoring;
mod settings;
mod staging;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use tokio_util::sync::CancellationToken;

use super::listing::version_of;
use super::{
    AUTOMATIC, Entry, Git, IndexLock, Outcome, SavedFile, Version, bytes_of, index_entries, keeps,
    list, pause, prepare, record as record_snapshots, recover,
};
use crate::store::{self, Directory, Store};

/// A test that fails on an error instead of on an assertion.
type Tested = Result<(), Box<dyn std::error::Error>>;

/// What git prints in a folder.
fn ask_in(dir: &Path, args: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
    let out = Command::new("git").args(args).current_dir(dir).output()?;
    assert!(
        out.status.success(),
        "git {args:?} refused: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    Ok(String::from_utf8(out.stdout)?)
}

/// An author space in a temporary folder, removed when the test ends.
struct Space(PathBuf);

impl Space {
    fn new(name: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let root =
            std::env::temp_dir().join(format!("vivarium-versions-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root)?;
        Ok(Space(root))
    }

    /// What git prints in the space.
    fn ask(&self, args: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
        ask_in(&self.0, args)
    }

    fn run(&self, args: &[&str]) -> Tested {
        self.ask(args).map(|_: String| ())
    }

    /// Makes the space a repository whose every file is in a first version.
    fn with_repository(self) -> Result<Self, Box<dyn std::error::Error>> {
        self.write("vivarium.yml", "vivarium: 1\n")?;
        self.run(&["init", "-q"])?;
        self.run(&["add", "-A"])?;
        self.run(&[
            "-c",
            "user.name=Author",
            "-c",
            "user.email=author@example.invalid",
            "commit",
            "-q",
            "-m",
            "First",
        ])?;
        Ok(self)
    }

    fn write(&self, rel: &str, text: &str) -> Tested {
        let file = self.0.join(rel);
        if let Some(dir) = file.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::write(file, text)?;
        Ok(())
    }

    fn file(&self, rel: &str) -> PathBuf {
        self.0.join(rel)
    }

    /// The names of the versions that changed `rel`, oldest first.
    fn history(&self, rel: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        let listing = self.ask(&["log", "--reverse", "--format=%s", "--", rel])?;
        Ok(listing.lines().map(str::to_owned).collect())
    }

    /// The name of the branch the space is on.
    fn branch(&self) -> Result<String, Box<dyn std::error::Error>> {
        Ok(self
            .ask(&["symbolic-ref", "--quiet", "--short", "HEAD"])?
            .trim()
            .to_owned())
    }
}

impl Drop for Space {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn record(root: &Path, paths: &[PathBuf]) -> Outcome {
    let saved: Result<Vec<_>, _> = paths
        .iter()
        .map(|path| fs::read(path).map(|bytes| SavedFile::new(path, bytes)))
        .collect();
    saved.map_or(Outcome::Failed, |files| {
        record_snapshots(root, &files, false)
    })
}

/// The identifier of the version `outcome` recorded; fails the test when none was.
fn recorded(outcome: Outcome) -> Result<String, Box<dyn std::error::Error>> {
    match outcome {
        Outcome::Recorded(id) => Ok(id),
        Outcome::Nothing => Err("nothing was recorded".into()),
        Outcome::Failed => Err("git refused the version".into()),
    }
}

/// The newest version that changed `rel`, when there is one.
fn newest(space: &Space, rel: &str) -> Option<Version> {
    list(&space.0, &space.file(rel))
        .unwrap_or_default()
        .into_iter()
        .next()
}

/// A space with a work holding `work/part.md` in a first version, and the close journal of that part.
fn space_with_a_close(name: &str) -> Result<Space, Box<dyn std::error::Error>> {
    let space = Space::new(name)?;
    space.write("work/part.md", "Old.\n")?;
    space.write(
        "work/.vivarium/close/part.md.json",
        r#"{"id":"close-1","proposals":[]}"#,
    )?;
    space.with_repository()
}

/// The author's commit of everything she changed, under a name of hers.
fn commit_all(space: &Space, subject: &str) -> Tested {
    space.run(&[
        "-c",
        "user.name=A",
        "-c",
        "user.email=a@example.invalid",
        "commit",
        "-q",
        "-a",
        "-m",
        subject,
    ])
}

fn assert_git(space: &Space, args: &[&str], expected: &str) {
    let actual = space.ask(args);
    assert_eq!(actual.as_deref().ok(), Some(expected), "git {args:?}");
}

fn prepare_draft(space: &Space, git: &Git) -> Result<super::Prepared, Box<dyn std::error::Error>> {
    let file = space.file("part.md");
    space.write("part.md", "Saved bytes.")?;
    let saved = SavedFile::new(&file, fs::read(&file)?);
    prepare(git, &[("part.md".to_owned(), &saved)], None)
        .flatten()
        .ok_or_else(|| "no version was prepared".into())
}

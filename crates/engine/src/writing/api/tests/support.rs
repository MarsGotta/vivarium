//! What the tests of the calls of several domains stand on: a small work whose part a save that was cut has left aside, and an
//! open space with one work and two parts, with versions or without them. The small work can be open with a comment on its part.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use crate::base::error::EngineError;
use crate::engine::{Engine, EngineEvent};
use crate::store::git::stall::Stall;
use crate::store::{self, Store};
use crate::team::api::tests::tool_server::WORK;
use crate::text::payload::{Block, BlockEdit, Run};
use crate::writing::comments;
use crate::writing::payload::BranchView;

/// The text of the part an interrupted save left aside in [`space_with_a_part_moved_aside`].
pub(crate) const ORIGINAL: &str =
    "---\ntype: Branch\nx-vivarium-level: part\nx-vivarium-order: 2\n---\n\nLa marea subía.";

pub(crate) const BRANCH: &str = "branches/part-2.md";

/// An author space with the work "tidewater", whose branches folder holds a part that an
/// interrupted save moved aside: the space, the branches folder and the name it was moved to.
pub(crate) fn space_with_a_part_moved_aside()
-> Result<(tempfile::TempDir, PathBuf, PathBuf), Box<dyn std::error::Error>> {
    let space = tempfile::tempdir()?;
    let work = space.path().join("tidewater");
    let branches = work.join("branches");
    fs::create_dir_all(&branches)?;
    fs::write(space.path().join("vivarium.yml"), "")?;
    fs::write(work.join("index.md"), "---\nokf_version: \"0.3\"\n---\n")?;
    let backup = branches.join(".part-2.md.vivarium-old-123-0");
    fs::write(&backup, ORIGINAL)?;
    Ok((space, branches, backup))
}

/// The one branch of the test work, as the engine names it.
pub(crate) const PART: &str = "branches/part-1.md";

pub(crate) const FRONT: &str =
    "---\ntype: Branch\nx-vivarium-level: part\ntitle: Parte (I)\n---\n\n";

pub(crate) const FIRST_PROSE: &str = "La primera versión.\n";

/// Runs `what` in another thread and gives its answer, or gives up when it does not answer.
pub(crate) fn answered<T: Send + 'static>(
    what: impl FnOnce() -> T + Send + 'static,
) -> Result<T, Box<dyn std::error::Error>> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let _ = sender.send(what());
    });
    receiver
        .recv_timeout(Duration::from_secs(5))
        .map_err(|_| "the engine did not answer: it waits for git or for a version".into())
}

/// Runs `slow` while git does not answer `git <verb>` in the space at `root`, and `meanwhile` once `slow` waits for it: that
/// one has to answer all the same. Both answers, once git is let go.
pub(crate) fn while_git_waits<S: Send + 'static, M: Send + 'static>(
    (root, verb): (&Path, &'static str),
    slow: impl FnOnce() -> S + Send + 'static,
    meanwhile: impl FnOnce() -> M + Send + 'static,
) -> Result<(S, M), Box<dyn std::error::Error>> {
    let stall = Stall::of(root, verb);
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let _ = sender.send(slow());
    });
    if !stall.reached() {
        return Err("git was not asked".into());
    }
    let meanwhile = answered(meanwhile)?;
    drop(stall);
    Ok((receiver.recv_timeout(Duration::from_secs(20))?, meanwhile))
}

/// Makes a pipe at `pipe` and runs `slow`, which waits once it reads it, and `meanwhile` while it waits: that one has to answer
/// all the same. Both answers, once the pipe is let go. What reads it finds it empty.
pub(crate) fn while_a_pipe_waits<S: Send + 'static, M: Send + 'static>(
    pipe: &Path,
    slow: impl FnOnce() -> S + Send + 'static,
    meanwhile: impl FnOnce() -> M + Send + 'static,
) -> Result<(S, M), Box<dyn std::error::Error>> {
    if !Command::new("mkfifo").arg(pipe).status()?.success() {
        return Err("no pipe was made".into());
    }
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let _ = sender.send(slow());
    });
    // Opens once `slow` reads it.
    let writer = fs::OpenOptions::new().write(true).open(pipe)?;
    let meanwhile = answered(meanwhile)?;
    drop(writer);
    Ok((receiver.recv_timeout(Duration::from_secs(20))?, meanwhile))
}

/// What git prints in a folder; fails the test when git refused.
pub(crate) fn ask_in(dir: &Path, args: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
    let out = Command::new("git").args(args).current_dir(dir).output()?;
    assert!(
        out.status.success(),
        "git {args:?} refused: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    Ok(String::from_utf8(out.stdout)?)
}

/// An author space open in an engine, in a temporary folder that goes away with it.
pub(crate) struct Space {
    pub(crate) engine: Engine,
    pub(crate) root: PathBuf,
    /// What the part's bytes were when it was opened.
    pub(crate) revision: String,
    pub(crate) events: mpsc::Receiver<EngineEvent>,
}

/// Writes a space with one work and two parts into `folder`.
pub(crate) fn write_space(folder: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let part = format!("{FRONT}{FIRST_PROSE}");
    let files = [
        ("vivarium.yml", "vivarium: 1\nkind: author-space\n"),
        (
            "work/index.md",
            "---\nokf_version: \"0.3\"\ntitle: Tidewater\n---\n",
        ),
        (
            "work/branches/other.md",
            "---\ntype: Branch\nx-vivarium-level: part\n---\n\nOtra.\n",
        ),
        ("work/branches/part-1.md", part.as_str()),
    ];
    for (rel, text) in files {
        let file = folder.join(rel);
        fs::create_dir_all(file.parent().ok_or("the file has no folder")?)?;
        fs::write(file, text)?;
    }
    Ok(())
}

/// Makes the folder a repository whose every file is in a first version.
pub(crate) fn first_version(folder: &Path) -> Result<(), Box<dyn std::error::Error>> {
    ask_in(folder, &["init", "-q", "-b", "main"])?;
    ask_in(folder, &["add", "-A"])?;
    let author = [
        "-c",
        "user.name=Author",
        "-c",
        "user.email=author@example.invalid",
    ];
    let commit = [&author[..], &["commit", "-q", "-m", "First"][..]].concat();
    ask_in(folder, &commit).map(|_: String| ())
}

impl Space {
    /// Opens a space with one work and one part. With `repository` it keeps versions, and its
    /// files are in a first version.
    pub(crate) fn open(name: &str, repository: bool) -> Result<Self, Box<dyn std::error::Error>> {
        let root =
            std::env::temp_dir().join(format!("vivarium-engine-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        write_space(&root)?;
        if repository {
            first_version(&root)?;
        }
        Self::started(root, repository)
    }

    /// Starts an engine on the space at `root` and opens its part.
    pub(crate) fn started(root: PathBuf, keeps: bool) -> Result<Self, Box<dyn std::error::Error>> {
        let (sender, events) = mpsc::channel();
        let engine = Engine::start(sender, || "2026-12-09T12:00:00Z".to_owned())?;
        engine.open_space(&root);
        assert_eq!(engine.open_work("work")?.keeps_versions, keeps);
        let revision = engine.open_branch("work", PART)?.revision;
        Ok(Space {
            engine,
            root,
            revision,
            events,
        })
    }

    pub(crate) fn part(&self) -> PathBuf {
        self.root.join("work").join(PART)
    }

    pub(crate) fn git(&self, args: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
        ask_in(&self.root, args)
    }

    pub(crate) fn read(&self) -> Result<String, Box<dyn std::error::Error>> {
        Ok(fs::read_to_string(self.part())?)
    }

    /// The short name of the branch the space has checked out.
    pub(crate) fn checked_out(&self) -> Result<String, Box<dyn std::error::Error>> {
        Ok(self
            .git(&["symbolic-ref", "--short", "HEAD"])?
            .trim()
            .to_owned())
    }

    /// The names of the versions that changed the part, oldest first.
    pub(crate) fn history(&self) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        let path = format!("work/{PART}");
        let listing = self.git(&["log", "--reverse", "--format=%s", "--", &path])?;
        Ok(listing.lines().map(str::to_owned).collect())
    }

    /// The identifiers of the versions that changed the part, newest first.
    pub(crate) fn versions(&self) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        Ok(self
            .engine
            .branch_versions("work", PART)?
            .versions
            .into_iter()
            .map(|version| version.id)
            .collect())
    }

    /// Types `text` in the part's first paragraph, as the editor saves it.
    pub(crate) fn type_in(&self, text: &str) -> Result<(), EngineError> {
        type_in(&self.engine, text)
    }

    /// The prose of a version, paragraph by paragraph.
    pub(crate) fn prose_of(
        &self,
        version: &str,
    ) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        let text = self.engine.version_text("work", PART, version)?;
        Ok(text
            .blocks
            .into_iter()
            .map(|block| match block {
                Block::Paragraph { runs, .. } => runs.into_iter().map(|run| run.text).collect(),
                Block::Rich { .. } | Block::Media { .. } | Block::Fixed { .. } => String::new(),
            })
            .collect())
    }
}

/// Types `text` in the part's first paragraph of the open branch, as the editor saves it: over
/// the bytes the part holds.
pub(crate) fn type_in(engine: &Engine, text: &str) -> Result<(), EngineError> {
    let base = engine.peek_branch("work", PART)?.revision;
    engine.save_branch("work", PART, vec![paragraph_edit(text)], &base, false, None)?;
    Ok(())
}

pub(crate) fn paragraph_edit(text: &str) -> BlockEdit {
    BlockEdit::Paragraph {
        id: Some("b0".to_owned()),
        runs: vec![Run {
            text: text.to_owned(),
            bold: false,
            italic: false,
            ..Default::default()
        }],
    }
}

impl Drop for Space {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

pub(crate) const COMMENT_ID: &str = "735bf8e1-f71f-4f20-917a-abac5059a4e7";

pub(crate) fn branch_with_comment(
    source: &str,
    suffix: &str,
) -> Result<(tempfile::TempDir, Engine, PathBuf, BranchView), Box<dyn std::error::Error>> {
    let (space, branches, backup) = space_with_a_part_moved_aside()?;
    let path = branches.join("part-2.md");
    fs::rename(backup, &path)?;
    fs::write(&path, source)?;
    let work = space.path().join(WORK);
    store::review::leaves(&store::Directory::open(&work)?, &path)?.save(&mut Store::default(), &serde_json::json!({
        "version": 1,
        "comments": [{
            "id": COMMENT_ID, "author": "ai", "label": "voz",
            "quote": "marea", "prefix": "La ", "suffix": suffix,
            "rationale": "Elige la palabra precisa.", "proposal": "niebla",
            "status": "open", "reason": null, "createdAt": "2026-12-09T12:00:00Z", "thread": []
        }]
    })).map_err(EngineError::from)?;
    let (events, _receiver) = std::sync::mpsc::channel();
    let engine = Engine::start(events, || "2026-12-09T12:00:00Z".to_owned())?;
    engine.open_space(space.path());
    let shown = engine.open_branch(WORK, BRANCH)?;
    Ok((space, engine, path, shown))
}

pub(crate) fn offered_ranges(shown: &BranchView) -> Vec<comments::CommentRange> {
    shown
        .comments
        .as_deref()
        .and_then(|cards| cards.first())
        .map_or_else(Vec::new, |card| card.ranges.clone())
}

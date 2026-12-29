//! Saved text is recorded on the branch that was checked out when it was saved, in a real repository,
//! without ever moving the author's checked-out branch or touching her index or work tree.

use super::{CheckedOut, Outcome, SavedFile, record_batch};
use crate::store::Store;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

type Tested = Result<(), Box<dyn std::error::Error>>;

const AUTHOR: [&str; 4] = [
    "-c",
    "user.name=Author",
    "-c",
    "user.email=author@example.invalid",
];

#[derive(Debug, PartialEq, Eq)]
struct Seen {
    head: String,
    status: String,
    staged: String,
    text: Vec<u8>,
}

struct Space(PathBuf);

impl Space {
    fn new(name: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let root = std::env::temp_dir().join(format!(
            "vivarium-branch-versions-{}-{name}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root)?;
        let space = Space(root);
        space.git(&["init", "-q", "--initial-branch=main"])?;
        fs::write(space.0.join("a.md"), "First\n")?;
        fs::write(space.0.join("b.md"), "Other\n")?;
        space.git(&["add", "-A"])?;
        space.commit("First")?;
        Ok(space)
    }

    fn git(&self, args: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
        let out = Command::new("git")
            .args(AUTHOR)
            .args(args)
            .current_dir(&self.0)
            .output()?;
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        Ok(String::from_utf8(out.stdout)?.trim_end().to_owned())
    }

    /// Like `git`, for a program that may find the repository busy.
    fn try_git(&self, args: &[&str]) -> bool {
        Command::new("git")
            .args(AUTHOR)
            .args(args)
            .current_dir(&self.0)
            .output()
            .is_ok_and(|out| out.status.success())
    }

    fn commit(&self, subject: &str) -> Tested {
        self.git(&["commit", "-q", "--allow-empty", "-m", subject])
            .map(|_| ())
    }

    fn file(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    /// What the author sees: HEAD, her index, her work tree.
    fn state(&self) -> Result<Seen, Box<dyn std::error::Error>> {
        Ok(Seen {
            head: self
                .git(&["symbolic-ref", "-q", "HEAD"])
                .unwrap_or_default(),
            status: self.git(&["status", "--porcelain"])?,
            staged: self.git(&["diff", "--cached"])?,
            text: fs::read(self.file("a.md"))?,
        })
    }

    fn on(&self, branch: &str, name: &str) -> Result<String, Box<dyn std::error::Error>> {
        self.git(&["show", &format!("{branch}:{name}")])
    }

    fn save(&self, name: &str, text: &str) -> Result<SavedFile, Box<dyn std::error::Error>> {
        let path = self.file(name);
        fs::write(&path, text)?;
        Ok(SavedFile::new(&path, text.as_bytes().to_vec()).saved_on(CheckedOut::of(&path)))
    }
}

impl Drop for Space {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn the_branch_of_a_save_is_read_from_head() -> Tested {
    let space = Space::new("read-head")?;
    assert_eq!(
        CheckedOut::of(&space.file("a.md")),
        CheckedOut::Branch("refs/heads/main".to_owned())
    );
    let tip = space.git(&["rev-parse", "HEAD"])?;
    space.git(&["checkout", "-q", "--detach", &tip])?;
    assert_eq!(CheckedOut::of(&space.file("a.md")), CheckedOut::Detached);
    assert_eq!(
        CheckedOut::of(Path::new("/nonexistent-vivarium-space/a.md")),
        CheckedOut::Unknown
    );
    Ok(())
}

#[test]
fn a_branch_switch_before_the_pause_records_on_the_branch_of_the_save() -> Tested {
    let space = Space::new("switch")?;
    let saved = space.save("a.md", "Saved on main\n")?;
    space.git(&["switch", "-q", "-c", "other"])?;
    let other_tip = space.git(&["rev-parse", "other"])?;
    let before = space.state()?;

    let (outcome, left_out) = record_batch(&space.0, &[saved], false);

    assert!(outcome.is_recorded(), "{outcome:?}");
    assert!(!left_out);
    assert_eq!(space.on("main", "a.md")?, "Saved on main");
    assert_eq!(
        space.git(&["log", "-1", "--format=%s", "main"])?,
        "Automática"
    );
    assert_eq!(
        space.git(&["rev-parse", "other"])?,
        other_tip,
        "the checked-out branch did not move"
    );
    assert_eq!(
        space.state()?,
        before,
        "head, index and work tree are as she left them"
    );
    Ok(())
}

#[test]
fn both_texts_of_a_file_saved_on_two_branches_are_kept_on_their_own() -> Tested {
    let space = Space::new("two-branches")?;
    let mut store = Store::default();
    let path = space.file("a.md");
    store
        .write(&path, b"On main\n", &crate::store::hash(b"First\n"))
        .map_err(|_| "the write was refused")?;
    space.git(&["switch", "-q", "-c", "other"])?;
    store
        .write(&path, b"On other\n", &crate::store::hash(b"On main\n"))
        .map_err(|_| "the write was refused")?;

    let (files, expected) = store
        .take(crate::store::Moment::Now)
        .ok_or("nothing waited")?;
    assert_eq!(files.len(), 2);
    let (outcome, left_out) = record_batch(&space.0, &files, expected);

    assert!(outcome.is_recorded(), "{outcome:?}");
    assert!(!left_out);
    assert_eq!(space.on("main", "a.md")?, "On main");
    assert_eq!(space.on("other", "a.md")?, "On other");
    assert_eq!(
        space.git(&["symbolic-ref", "-q", "HEAD"])?,
        "refs/heads/other"
    );
    Ok(())
}

#[test]
fn a_branch_that_is_gone_takes_nothing_and_is_noted() -> Tested {
    let space = Space::new("gone")?;
    let saved = space.save("a.md", "Saved on soon-gone\n")?;
    // The saved branch is "main"; the author moves to another and deletes it.
    space.git(&["switch", "-q", "-c", "keep"])?;
    space.git(&["branch", "-q", "-D", "main"])?;
    let before = space.state()?;
    let refs = space.git(&["for-each-ref"])?;

    let (outcome, left_out) = record_batch(&space.0, &[saved], false);

    assert_eq!(outcome, Outcome::Nothing);
    assert!(left_out, "the author is told in Versiones");
    assert_eq!(
        space.git(&["for-each-ref"])?,
        refs,
        "no branch came back and none moved"
    );
    assert_eq!(space.state()?, before);
    Ok(())
}

#[test]
fn a_branch_another_work_tree_has_checked_out_takes_nothing() -> Tested {
    let space = Space::new("linked")?;
    let saved = space.save("a.md", "Saved on main\n")?;
    space.git(&["switch", "-q", "-c", "other"])?;
    let linked = space.0.with_extension("linked");
    space.git(&[
        "worktree",
        "add",
        "-q",
        linked.to_str().ok_or("path")?,
        "main",
    ])?;
    let main_tip = space.git(&["rev-parse", "main"])?;

    let (outcome, left_out) = record_batch(&space.0, &[saved], false);
    let _ = fs::remove_dir_all(&linked);

    assert_eq!(outcome, Outcome::Nothing);
    assert!(left_out);
    assert_eq!(space.git(&["rev-parse", "main"])?, main_tip);
    Ok(())
}

#[test]
fn text_saved_on_a_detached_head_is_not_put_on_the_branch_checked_out_later() -> Tested {
    let space = Space::new("detached")?;
    let tip = space.git(&["rev-parse", "HEAD"])?;
    space.git(&["checkout", "-q", "--detach", &tip])?;
    let saved = space.save("a.md", "Saved detached\n")?;
    space.git(&["checkout", "-q", "main"])?;
    let main_tip = space.git(&["rev-parse", "main"])?;

    let (outcome, left_out) = record_batch(&space.0, &[saved], false);

    assert_eq!(outcome, Outcome::Nothing);
    assert!(left_out);
    assert_eq!(space.git(&["rev-parse", "main"])?, main_tip);
    Ok(())
}

#[test]
fn text_saved_on_the_branch_checked_out_still_records_as_before() -> Tested {
    let space = Space::new("here")?;
    let saved = space.save("a.md", "Here\n")?;

    let (outcome, left_out) = record_batch(&space.0, &[saved], false);

    assert!(outcome.is_recorded());
    assert!(!left_out);
    assert_eq!(space.on("main", "a.md")?, "Here");
    assert_eq!(space.git(&["status", "--porcelain"])?, "");
    Ok(())
}

/// How many commits the outside tool makes while versions are recorded.
const OUTSIDE_COMMITS: usize = 25;

/// A program of the author's commits to the same branch while versions are recorded: nothing it
/// committed is lost, and the saved text ends up in a version all the same.
fn with_outside_tool(
    space: &Space,
    branch: &str,
    saved: &SavedFile,
    outside: fn(&Space, usize) -> Tested,
) -> Tested {
    let done = AtomicBool::new(false);
    thread::scope(|scope| -> Tested {
        let tool = scope.spawn(|| -> Result<(), String> {
            for count in 0..OUTSIDE_COMMITS {
                outside(space, count).map_err(|error| error.to_string())?;
            }
            done.store(true, Ordering::SeqCst);
            Ok(())
        });
        let mut tries = 0;
        while tries < 400 && !done.load(Ordering::SeqCst) {
            tries += 1;
            record_batch(&space.0, std::slice::from_ref(saved), true);
            thread::yield_now();
        }
        Ok(tool.join().map_err(|_| "the outside tool panicked")??)
    })?;
    // The tool is done: what is still waiting is recorded now, then every commit of the tool is in history.
    assert!(
        !record_batch(&space.0, std::slice::from_ref(saved), true)
            .0
            .eq(&Outcome::Failed)
    );
    let subjects = space.git(&["log", "--format=%s", branch])?;
    let found = subjects
        .lines()
        .filter(|line| line.starts_with("outside "))
        .count();
    assert_eq!(
        found, OUTSIDE_COMMITS,
        "no commit of the outside tool is lost: {subjects}"
    );
    Ok(())
}

/// A push or a script: writes a commit straight to main's ref, moving it only from where it was.
fn commit_to_main_ref(space: &Space, count: usize) -> Tested {
    loop {
        let tree = space.git(&["rev-parse", "main^{tree}"])?;
        let parent = space.git(&["rev-parse", "main"])?;
        let subject = format!("outside {count}");
        let id = space.git(&["commit-tree", &tree, "-p", &parent, "-m", &subject])?;
        if space.try_git(&["update-ref", "refs/heads/main", &id, &parent]) {
            return Ok(());
        }
        thread::yield_now();
    }
}

/// An editor plugin or a script: an ordinary commit of an empty change on the checked-out branch.
fn commit_on_the_branch(space: &Space, count: usize) -> Tested {
    let subject = format!("outside {count}");
    // By time and not by tries: a loaded computer can lose many turns in a row, and none is a lost commit.
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while std::time::Instant::now() < until {
        if space.try_git(&["commit", "-q", "--allow-empty", "-m", &subject]) {
            return Ok(());
        }
        thread::yield_now();
    }
    Err("the outside commit never went through".into())
}

#[test]
fn an_outside_tool_committing_to_the_saved_branch_loses_nothing() -> Tested {
    let space = Space::new("race-away")?;
    let saved = space.save("a.md", "Saved on main\n")?;
    space.git(&["switch", "-q", "-c", "other"])?;
    with_outside_tool(&space, "main", &saved, commit_to_main_ref)?;
    assert_eq!(space.on("main", "a.md")?, "Saved on main");
    assert_eq!(
        space.git(&["symbolic-ref", "-q", "HEAD"])?,
        "refs/heads/other"
    );
    Ok(())
}

#[test]
fn an_outside_tool_committing_to_the_checked_out_branch_loses_nothing() -> Tested {
    let space = Space::new("race-here")?;
    let saved = space.save("a.md", "Saved here\n")?;
    with_outside_tool(&space, "main", &saved, commit_on_the_branch)?;
    assert_eq!(space.on("main", "a.md")?, "Saved here");
    Ok(())
}

#[test]
fn still_typing_moves_the_pause_and_is_nothing_when_nothing_waits() -> Tested {
    let space = Space::new("typing")?;
    let mut store = Store::default();
    store.typing();
    assert!(store.take(crate::store::Moment::AfterPause).is_none());
    let path = space.file("a.md");
    store
        .write(&path, b"Saved\n", &crate::store::hash(b"First\n"))
        .map_err(|_| "the write was refused")?;
    store.finish_pause();
    // The author has been silent for the whole pause: it is due.
    assert!(store.take(crate::store::Moment::AfterPause).is_some());
    store
        .write(&path, b"Saved again\n", &crate::store::hash(b"Saved\n"))
        .map_err(|_| "the write was refused")?;
    store.finish_pause();
    // She types again before the pause is over: the pause starts again from that keystroke.
    store.typing();
    assert!(store.take(crate::store::Moment::AfterPause).is_none());
    assert!(
        store.take(crate::store::Moment::Now).is_some(),
        "closing still records at once"
    );
    Ok(())
}

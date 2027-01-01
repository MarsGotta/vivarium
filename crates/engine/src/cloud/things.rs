//! What goes with a thing of hers: a part with its comments and records, a branch with the texts below it, a tree with
//! everything in it. The join moves them together, and asks about the thing when one side deleted what the other wrote in.

use std::collections::BTreeSet;

use super::history::tree_files;
use super::join::{Joining, Trees, Unread};
use super::questions::QuestionKind;
use crate::store::git::Git;

/// The file whose folder is a tree, and the one whose folder is a branch.
const TREE: &str = "index.md";
const BRANCH: &str = "branch.md";

/// A path of a work: the work, the folder of its records when it is one, and what it is about inside the work.
struct Placed<'a> {
    work: &'a str,
    records: Option<&'a str>,
    about: &'a str,
}

fn placed(path: &str) -> Option<Placed<'_>> {
    let (work, inside) = path.split_once('/')?;
    let record = inside
        .strip_prefix(".vivarium/")
        .and_then(|rest| rest.split_once('/'))
        .and_then(|(folder, about)| Some((folder, about.strip_suffix(".json")?)));
    let (records, about) = match record {
        Some((folder, about)) => (Some(folder), about),
        None => (None, inside),
    };
    Some(Placed {
        work,
        records,
        about,
    })
}

/// Whether `path` is a thing that has others hanging from it: a tree, or a text of a tree's branches.
fn is_thing(path: &str) -> bool {
    path.split_once('/').is_some_and(|(_, inside)| {
        inside == TREE || (inside.starts_with("branches/") && inside.ends_with(".md"))
    })
}

/// The folder of a branch's text, with its slash.
fn folder_of(about: &str) -> Option<&str> {
    about
        .strip_suffix(BRANCH)
        .filter(|folder| folder.ends_with('/'))
}

/// Whether `file` is `thing` or goes with it.
pub(crate) fn hangs(file: &str, thing: &str) -> bool {
    let (Some(file_at), Some((work, about))) = (placed(file), thing.split_once('/')) else {
        return false;
    };
    if file_at.work != work {
        return false;
    }
    if file == thing || about == TREE {
        return true;
    }
    match folder_of(about) {
        Some(folder) => file_at.about.starts_with(folder),
        None => {
            let kept = about.strip_suffix(".md").unwrap_or(about);
            file_at.about == about
                || file_at
                    .about
                    .strip_prefix(kept)
                    .is_some_and(|rest| rest.starts_with(".assets/"))
        }
    }
}

/// Whether what `file` says is hers, and not only what the app notes about a tree.
fn hers(file: &str) -> bool {
    let Some(at) = placed(file) else {
        return false;
    };
    match at.records {
        Some(folder) => matches!(folder, "leaves" | "comment-decisions" | "drafts"),
        None => {
            !at.about.starts_with(".vivarium/")
                || at.about.starts_with(".vivarium/conversations/")
                || at.about.ends_with(".md")
        }
    }
}

/// What `at` is about once `from` is `to`, both inside their works.
fn about_after(at: &Placed<'_>, from: &str, to: &str) -> Option<String> {
    if from == TREE {
        return (to == TREE).then(|| at.about.to_owned());
    }
    match folder_of(from) {
        Some(folder) => {
            let inside = at.about.strip_prefix(folder)?;
            Some(format!("{}{inside}", folder_of(to)?))
        }
        // A text of its own takes only its records with it: its pictures stay where its links point.
        None => (at.records.is_some() && at.about == from).then(|| to.to_owned()),
    }
}

/// Where `file`, which hangs from `from`, goes when `from` goes to `to`.
fn rebased(file: &str, from: &str, to: &str) -> Option<String> {
    let at = placed(file)?;
    let ((_, from), (work, to)) = (from.split_once('/')?, to.split_once('/')?);
    // A tree's folder under another name takes everything in it, each thing where it was inside.
    let about = about_after(&at, from, to)?;
    Some(match at.records {
        Some(records) => format!("{work}/.vivarium/{records}/{about}.json"),
        None => format!("{work}/{about}"),
    })
}

/// The files that go when she removes a thing besides its own, each with what the last version says it holds. A tree goes
/// whole. A branch goes with what is below it, and leaves its records and pictures, as a deletion in the app does.
pub(crate) fn taken_with(git: &Git, thing: &str) -> Vec<(String, Vec<u8>)> {
    let tree = thing.ends_with("/index.md");
    if !is_thing(thing) || !(tree || thing.ends_with("/branch.md")) {
        return Vec::new();
    }
    let Some((work, _)) = thing.split_once('/') else {
        return Vec::new();
    };
    let stays = |path: &str| !tree && (path.contains("/.vivarium/") || path.contains(".assets/"));
    tree_files(git, "HEAD", work)
        .into_iter()
        .filter(|(path, _)| path != thing && hangs(path, thing) && !stays(path))
        .collect()
}

/// The folders of trees that took another name, told by what went with them: a tree's own file may say something so new that
/// git takes it for another.
fn trees_renamed(
    moved: &[(String, String)],
    base: &super::join::Tree,
    side: &super::join::Tree,
) -> BTreeSet<(String, String)> {
    let mark = |work: &str| format!("{work}/{TREE}");
    moved
        .iter()
        .filter_map(|(from, to)| {
            let ((was, inside), (now, same)) = (from.split_once('/')?, to.split_once('/')?);
            let (old, new) = (mark(was), mark(now));
            let renamed = inside == same
                && base.contains_key(&old)
                && !side.contains_key(&old)
                && side.contains_key(&new)
                && !base.contains_key(&new);
            renamed.then_some((old, new))
        })
        .collect()
}

/// Whether `file` is `path` or goes with it: a file that is no thing goes alone.
pub(super) fn goes_with(file: &str, path: &str) -> bool {
    if is_thing(path) {
        hangs(file, path)
    } else {
        file == path
    }
}

/// The renames of one side, with those of everything that goes with what it moved.
pub(super) fn with_what_hangs(
    mut moved: Vec<(String, String)>,
    (base, side): (&super::join::Tree, &super::join::Tree),
    paths: &BTreeSet<String>,
) -> Vec<(String, String)> {
    for tree in trees_renamed(&moved, base, side) {
        if !moved.iter().any(|(from, _)| *from == tree.0) {
            moved.push(tree);
        }
    }
    let mut all = moved.clone();
    for (from, to) in moved.iter().filter(|(from, _)| is_thing(from)) {
        let others = paths
            .iter()
            .filter(|path| *path != from && hangs(path, from));
        all.extend(others.filter_map(|path| Some((path.clone(), rebased(path, from, to)?))));
    }
    all
}

/// Which side of the join deleted a thing the other one has written in since: the other, when there is one.
fn contested<'a>(trees: &'a Trees, thing: &str) -> Option<&'a super::join::Tree> {
    [(&trees.ours, &trees.theirs), (&trees.theirs, &trees.ours)]
        .into_iter()
        .find(|(gone, other)| {
            !gone.contains_key(thing)
                && other.contains_key(thing)
                && other.iter().any(|(path, id)| {
                    trees.base.get(path) != Some(id) && hers(path) && hangs(path, thing)
                })
        })
        .map(|(_, other)| other)
}

/// Keeps whole, on both sides, a thing one side deleted while the other wrote in it, and asks about it once.
pub(super) fn keep_whole(joining: &mut Joining<'_>, trees: &Trees) -> Result<(), Unread> {
    let mut things: Vec<&String> = trees.base.keys().filter(|path| is_thing(path)).collect();
    // A tree before its branches, and a branch before what is below it.
    things.sort_by_key(|path| (!path.ends_with("/index.md"), path.matches('/').count()));
    let mut kept: Vec<&str> = Vec::new();
    for thing in things {
        if kept.iter().any(|outer| hangs(thing, outer)) {
            continue;
        }
        let Some(other) = contested(trees, thing) else {
            continue;
        };
        for (path, id) in other.iter().filter(|(path, _)| hangs(path, thing)) {
            joining.keep(trees, path, id)?;
        }
        let ids = [&trees.base, &trees.ours, &trees.theirs].map(|tree| tree.get(thing));
        joining.ask_about_whole(thing, ids);
        kept.push(thing);
    }
    Ok(())
}

impl Joining<'_> {
    /// Has a file of a thing that is kept stay, where one side had taken it out with the thing.
    pub(super) fn keep(&mut self, trees: &Trees, path: &str, id: &String) -> Result<(), Unread> {
        if trees.ours.contains_key(path) && trees.theirs.contains_key(path) {
            return Ok(());
        }
        let Some(bytes) = self.read(Some(id))? else {
            return Ok(());
        };
        if self.may_make(trees, path) {
            self.set_file(trees, path.to_owned(), Some(bytes))
        } else {
            self.set_beside(trees, path, &bytes)
        }
    }

    /// One question about the thing, instead of one for each of its files.
    pub(super) fn ask_about_whole(&mut self, thing: &str, ids: [Option<&String>; 3]) {
        self.join.questions.retain(|question| {
            question.kind != QuestionKind::Deleted || !hangs(&question.path, thing)
        });
        self.ask(thing, QuestionKind::Deleted, ids);
    }
}

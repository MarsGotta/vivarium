//! Trees, blobs and commits: `ls-tree`, `cat-file`, `hash-object`, `mktree` and `commit-tree`.

use std::io::Write as _;
use std::path::Path;

use git2::{ObjectType, Oid, Repository, Tree, TreeWalkMode, TreeWalkResult};

use super::{Asked, line, open, signature};

/// Every file of a tree as `(mode, id, path)`, in git's order. What is no file (a nested repository) is passed over.
pub(super) fn files(tree: &Tree<'_>) -> Option<Vec<(i32, Oid, Vec<u8>)>> {
    let mut found = Vec::new();
    tree.walk(TreeWalkMode::PreOrder, |folder, entry| {
        if entry.kind() == Some(ObjectType::Blob) {
            let mut path = folder.as_bytes().to_vec();
            path.extend_from_slice(entry.name_bytes());
            found.push((entry.filemode(), entry.id(), path));
        }
        TreeWalkResult::Ok
    })
    .ok()?;
    Some(found)
}

/// Whether `path` is one of the named ones or inside a named folder; everything, when none is named.
pub(super) fn named(path: &[u8], names: &[&str]) -> bool {
    names.is_empty()
        || names.iter().any(|name| {
            let name = name.trim_end_matches('/').as_bytes();
            path.strip_prefix(name)
                .is_some_and(|rest| rest.is_empty() || rest.first() == Some(&b'/'))
        })
}

fn tree_at<'repo>(repo: &'repo Repository, rev: &str) -> Option<Tree<'repo>> {
    repo.revparse_single(rev).ok()?.peel_to_tree().ok()
}

/// What comes before the name in a listing of a tree.
fn head_of(told: &mut Vec<u8>, asked: &Asked<'_>, mode: i32, id: Oid) -> Option<()> {
    write!(told, "{mode:06o} blob {id}").ok()?;
    if asked.has("-l") {
        let size = asked.repo.find_blob(id).ok()?.size();
        write!(told, " {size:>7}").ok()?;
    }
    told.push(b'\t');
    Some(())
}

pub(super) fn answer(command: &str, asked: &Asked<'_>) -> Option<Vec<u8>> {
    match command {
        "ls-tree" => ls_tree(asked),
        "cat-file" => cat_file(asked),
        "hash-object" => hash_object(asked),
        "mktree" => mktree(asked),
        _ => commit_tree(asked),
    }
}

fn ls_tree(asked: &Asked<'_>) -> Option<Vec<u8>> {
    let rev = *asked.words().last()?;
    let tree = tree_at(&asked.repo, rev)?;
    let mut told = Vec::new();
    for (mode, id, path) in files(&tree)? {
        if !named(&path, asked.paths) {
            continue;
        }
        if !asked.has("--name-only") {
            head_of(&mut told, asked, mode, id)?;
        }
        told.extend(path);
        told.push(0);
    }
    Some(told)
}

/// The object a spec names: an id, a revision, or `revision:./path`.
fn object_at(repo: &Repository, spec: &str) -> Option<Oid> {
    let Some((rev, path)) = spec.split_once(':') else {
        return repo.revparse_single(spec).ok().map(|object| object.id());
    };
    let path = path.strip_prefix("./").unwrap_or(path);
    let entry = tree_at(repo, rev)?.get_path(Path::new(path)).ok()?;
    Some(entry.id())
}

fn cat_file(asked: &Asked<'_>) -> Option<Vec<u8>> {
    if asked.has("--batch-check") {
        return batch_check(asked);
    }
    let spec = *asked.words().last()?;
    let id = object_at(&asked.repo, spec)?;
    if asked.has("-e") {
        return asked.repo.odb().ok()?.exists(id).then(Vec::new);
    }
    Some(asked.repo.find_blob(id).ok()?.content().to_vec())
}

fn batch_check(asked: &Asked<'_>) -> Option<Vec<u8>> {
    let odb = asked.repo.odb().ok()?;
    let mut told = Vec::new();
    for name in std::str::from_utf8(asked.input()).ok()?.lines() {
        match Oid::from_str(name)
            .ok()
            .and_then(|id| odb.read_header(id).ok())
        {
            Some((size, kind)) => writeln!(told, "{name} {} {size}", kind.str()).ok()?,
            None => writeln!(told, "{name} missing").ok()?,
        }
    }
    Some(told)
}

/// What the blobs with these ids say. One the repository does not hold is left out.
pub(in crate::store) fn blobs(root: &Path, ids: Vec<String>) -> Vec<(String, Vec<u8>)> {
    let Some(repo) = open(root) else {
        return Vec::new();
    };
    ids.into_iter()
        .filter_map(|name| {
            let blob = repo.find_blob(Oid::from_str(&name).ok()?).ok()?;
            let says = blob.content().to_vec();
            Some((name, says))
        })
        .collect()
}

fn hash_object(asked: &Asked<'_>) -> Option<Vec<u8>> {
    if asked.has("--stdin") {
        return Some(line(asked.repo.blob(asked.input()).ok()?));
    }
    let mut told = Vec::new();
    for name in std::str::from_utf8(asked.input()).ok()?.lines() {
        let bytes = std::fs::read(asked.root.join(name)).ok()?;
        let id = Oid::hash_object(ObjectType::Blob, &bytes).ok()?;
        told.extend(line(id));
    }
    Some(told)
}

/// Only the empty tree is asked for.
fn mktree(asked: &Asked<'_>) -> Option<Vec<u8>> {
    if !asked.input().is_empty() {
        return None;
    }
    let id = asked.repo.treebuilder(None).ok()?.write().ok()?;
    Some(line(id))
}

/// The message `commit-tree` makes: each `-m` a paragraph, or the input as it is.
fn message(asked: &Asked<'_>) -> Option<(Vec<Oid>, String)> {
    let mut parents = Vec::new();
    let mut paragraphs = Vec::new();
    let mut args = asked.args.iter().skip(1);
    while let Some(flag) = args.next() {
        match *flag {
            "-p" => parents.push(asked.commit_of(args.next()?)?),
            "-m" => paragraphs.push(format!("{}\n", args.next()?.trim_end_matches('\n'))),
            "-F" => {
                args.next()?;
                paragraphs.push(String::from_utf8(asked.input().to_vec()).ok()?);
            }
            _ => return None,
        }
    }
    Some((parents, paragraphs.join("\n")))
}

fn commit_tree(asked: &Asked<'_>) -> Option<Vec<u8>> {
    let tree = asked
        .repo
        .find_tree(Oid::from_str(asked.args.first()?).ok()?)
        .ok()?;
    let (parents, message) = message(asked)?;
    let parents: Vec<_> = parents
        .into_iter()
        .map(|id| asked.repo.find_commit(id))
        .collect::<Result<_, _>>()
        .ok()?;
    let parents: Vec<_> = parents.iter().collect();
    let who = signature(&asked.writing, ("Vivarium", "vivarium@localhost"))?;
    let id = asked
        .repo
        .commit(None, &who, &who, &message, &tree, &parents)
        .ok()?;
    Some(line(id))
}

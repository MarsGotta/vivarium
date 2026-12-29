//! What of the history is sent. The copy takes the versions as they are, unless one of them holds what stays on the device (a folder
//! Vivarium does not use, a file that is too big): then a second line of the same versions without it is what is sent, made the same
//! way every time. The author's own history is never rewritten.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::super::git::{Git, Identity, Writing};
use super::{MAX_UPLOAD, TRACKED, commit_at, line, uploads};

const MAP: &str = "vivarium-cloud-images.json";

/// The contents over the size limit that the copy already holds. Sending them again costs nothing, and a version made without
/// them would delete them from the copy and from every other device.
fn held_already(git: &Git) -> Option<BTreeSet<String>> {
    if commit_at(git, TRACKED).is_none() {
        return Some(BTreeSet::new());
    }
    let told = git.read(&["ls-tree", "-r", "-z", "-l", "--full-tree", TRACKED], &[])?;
    let big = told.split(|byte| *byte == 0).filter_map(|entry| {
        let meta = std::str::from_utf8(entry).ok()?.split('\t').next()?;
        let mut words = meta.split_whitespace().skip(2);
        let (id, size) = (words.next()?, words.next()?.parse::<u64>().ok()?);
        (size > MAX_UPLOAD).then(|| id.to_owned())
    });
    Some(big.collect())
}

/// The files of the versions the copy does not have that must not go: looked at each time, on nobody's word. Paths are read as
/// they are, ended by a NUL: git quotes the ones with a quote or a backslash otherwise, and a quoted path would not be known.
fn stays_out(git: &Git, head: &str) -> Option<bool> {
    let mut args = vec![
        "log",
        "-m",
        "--full-history",
        "--raw",
        "-z",
        "--no-abbrev",
        "--no-renames",
        "--no-show-signature",
        "--format=",
        head,
    ];
    // What the copy has in its history is there already.
    let sent = commit_at(git, TRACKED).map(|commit| format!("^{commit}"));
    args.extend(sent.as_deref());
    let told = git.read(&args, &[])?;
    let Some(blobs) = written_blobs(&told) else {
        return Some(true);
    };
    let held = held_already(git)?;
    Some(too_big(git, &blobs)?.iter().any(|id| !held.contains(id)))
}

/// The contents the raw entries wrote; none when one of them stays out or cannot be read.
fn written_blobs(told: &[u8]) -> Option<Vec<String>> {
    let mut blobs = Vec::new();
    let mut fields = told.split(|byte| *byte == 0);
    while let Some(field) = fields.next() {
        let meta = std::str::from_utf8(field).ok()?.trim_start_matches('\n');
        if meta.is_empty() {
            continue;
        }
        let id = meta.strip_prefix(':')?.split_whitespace().nth(3)?;
        let path = fields.next()?;
        if id.bytes().all(|byte| byte == b'0') {
            continue;
        }
        if !std::str::from_utf8(path).is_ok_and(uploads) {
            return None;
        }
        blobs.push(id.to_owned());
    }
    Some(blobs)
}

/// Which of these blobs are too big for the copy.
fn too_big(git: &Git, ids: &[String]) -> Option<Vec<String>> {
    if ids.is_empty() {
        return Some(Vec::new());
    }
    let input = ids.join("\n") + "\n";
    let writing = Writing {
        input: Some(input.as_bytes()),
        ..Writing::default()
    };
    let told = git.write(&["cat-file", "--batch-check"], &[], writing)?;
    Some(
        String::from_utf8_lossy(&told)
            .lines()
            .filter_map(|entry| {
                let mut words = entry.split(' ');
                let (id, _, size) = (words.next()?, words.next()?, words.next()?);
                (size.parse::<u64>().ok()? > MAX_UPLOAD).then(|| id.to_owned())
            })
            .collect(),
    )
}

/// Which of `asked` the raw entries wrote at a path that goes to the copy.
fn written_among(told: &[u8], asked: &BTreeSet<String>) -> Option<BTreeSet<String>> {
    let mut fields = told.split(|byte| *byte == 0);
    let mut found = BTreeSet::new();
    while let Some(field) = fields.next() {
        let meta = std::str::from_utf8(field).ok()?.trim_start_matches('\n');
        if meta.is_empty() {
            continue;
        }
        let id = meta.strip_prefix(':')?.split_whitespace().nth(3)?;
        let path = fields.next()?;
        if asked.contains(id) && std::str::from_utf8(path).is_ok_and(uploads) {
            found.insert(id.to_owned());
        }
    }
    Some(found)
}

/// Which of these contents the copy holds or will be sent: written, in its history or in this device's, at a path that goes there,
/// and no bigger than it takes. What only this device's git has, such as a file that stays on it, is none of them.
pub(crate) fn published(
    git: &Git,
    asked: &BTreeSet<String>,
    tip: Option<&str>,
) -> Option<BTreeSet<String>> {
    let mut args = vec![
        "log",
        "-m",
        "--full-history",
        "--raw",
        "-z",
        "--no-abbrev",
        "--no-renames",
        "--no-show-signature",
        "--format=",
        "HEAD",
    ];
    if commit_at(git, TRACKED).is_some() {
        args.push(TRACKED);
    }
    args.extend(tip);
    let told = git.read(&args, &[])?;
    let mut found = written_among(&told, asked)?;
    let big = too_big(git, &found.iter().cloned().collect::<Vec<_>>())?;
    found.retain(|id| !big.contains(id));
    Some(found)
}

/// The paths of a version that must not go, as git holds them. One that cannot be read stays out.
fn left_out_of(git: &Git, commit: &str, held: &BTreeSet<String>) -> Option<Vec<Vec<u8>>> {
    let told = git.read(&["ls-tree", "-r", "-z", "-l", "--full-tree", commit], &[])?;
    let entries = told
        .split(|byte| *byte == 0)
        .filter(|entry| !entry.is_empty());
    let out = entries.filter_map(|entry| left_out(entry, held));
    out.map(Some).collect()
}

/// The path of an entry of a tree, when it stays out.
fn left_out(entry: &[u8], held: &BTreeSet<String>) -> Option<Vec<u8>> {
    let tab = entry.iter().position(|byte| *byte == b'\t')?;
    let (meta, path) = (&entry[..tab], &entry[tab + 1..]);
    let mut words = std::str::from_utf8(meta).ok()?.split_whitespace().skip(2);
    let (id, size) = (words.next(), words.next());
    let size = size.map(|size| size.parse::<u64>().unwrap_or(0));
    let fits =
        size.is_some_and(|size| size <= MAX_UPLOAD) || id.is_some_and(|id| held.contains(id));
    let goes = std::str::from_utf8(path).is_ok_and(uploads) && fits;
    (!goes).then(|| path.to_vec())
}

/// The entry each of these paths has in the first of `parents` that holds it: what the copy keeps of a file that stays out now.
fn as_before(git: &Git, parents: &[String], paths: &[Vec<u8>]) -> Option<Vec<(Vec<u8>, Vec<u8>)>> {
    let asked: Vec<&str> = paths
        .iter()
        .filter_map(|path| std::str::from_utf8(path).ok())
        .filter(|path| uploads(path))
        .collect();
    let mut found: Vec<(Vec<u8>, Vec<u8>)> = Vec::new();
    // Without a path git would list them all.
    for parent in parents.iter().filter(|_| !asked.is_empty()) {
        let mut args = vec!["ls-tree", "-z", "--full-tree", parent, "--"];
        args.extend(&asked);
        let told = git.read(&args, &[])?;
        for entry in told.split(|byte| *byte == 0) {
            let Some(tab) = entry.iter().position(|byte| *byte == b'\t') else {
                continue;
            };
            let path = &entry[tab + 1..];
            if found.iter().all(|(known, _)| known != path) {
                found.push((path.to_vec(), entry.to_vec()));
            }
        }
    }
    Some(found)
}

/// The tree of a version without what stays out, built in an index of its own. What the copy had at one of those paths stays as
/// it was: a file that stops fitting is not deleted anywhere.
fn tree_without(
    git: &Git,
    root: &Path,
    (commit, parents): (&str, &[String]),
    paths: &[Vec<u8>],
) -> Option<String> {
    let folder = tempfile::tempdir_in(root.join(".git")).ok()?;
    let index = folder.path().join("index");
    let on = |input| Writing {
        input,
        index: Some(&index),
        ..Writing::default()
    };
    git.write(&["read-tree", commit], &[], on(None))?;
    let none = "0".repeat(commit.len());
    let entry = format!("0 {none}\t");
    let before = as_before(git, parents, paths)?;
    let lines: Vec<u8> = paths
        .iter()
        .flat_map(|path| {
            let kept = before.iter().find(|(known, _)| known == path);
            match kept {
                Some((_, held)) => [held.as_slice(), b"\0"].concat(),
                None => [entry.as_bytes(), path, b"\0"].concat(),
            }
        })
        .collect();
    git.write(
        &["update-index", "-z", "--index-info"],
        &[],
        on(Some(&lines)),
    )?;
    git.write(&["write-tree"], &[], on(None)).map(line)
}

/// A version made again over `parents` with `tree`: the same names, dates and message.
fn again(git: &Git, commit: &str, tree: &str, parents: &[String]) -> Option<String> {
    let format = "--format=%an%x00%ae%x00%ad%x00%B";
    let args = [
        "log",
        "-1",
        "--no-show-signature",
        "--date=raw",
        format,
        commit,
    ];
    let told = String::from_utf8(git.read(&args, &[])?).ok()?;
    let mut fields = told.splitn(4, '\0');
    let who = Identity {
        name: fields.next()?.to_owned(),
        email: fields.next()?.to_owned(),
    };
    let (date, message) = (fields.next()?, fields.next()?);
    let mut args = vec!["commit-tree", tree];
    for parent in parents {
        args.extend(["-p", parent]);
    }
    args.extend(["-F", "-"]);
    let writing = Writing {
        input: Some(message.as_bytes()),
        identity: Some(&who),
        date: Some(date),
        ..Writing::default()
    };
    git.write(&args, &[], writing).map(line)
}

/// The image of one version, given the images of the ones before it.
fn image_of(
    git: &Git,
    root: &Path,
    (commit, tree, parents): (&str, &str, &[&str]),
    (made, held): (&BTreeMap<String, String>, &BTreeSet<String>),
) -> Option<String> {
    let imaged: Vec<String> = parents
        .iter()
        .map(|parent| made.get(*parent).map_or(*parent, String::as_str).to_owned())
        .collect();
    let out = left_out_of(git, commit, held)?;
    let same = out.is_empty() && imaged.iter().zip(parents).all(|(a, b)| a == b);
    if same {
        return Some(commit.to_owned());
    }
    let tree = if out.is_empty() {
        tree.to_owned()
    } else {
        tree_without(git, root, (commit, &imaged), &out)?
    };
    again(git, commit, &tree, &imaged)
}

/// Whether this is the whole id of an object, and nothing git would read otherwise.
fn is_id(text: &str) -> bool {
    (40..=64).contains(&text.len()) && text.chars().all(|c| c.is_ascii_hexdigit())
}

/// The images made the last times, by the version each is of. It is a file in the folder: only whole ids are taken from it.
fn made_before(file: &Path) -> BTreeMap<String, String> {
    let kept = std::fs::read(file).ok();
    let mut made: BTreeMap<String, String> = kept
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default();
    made.retain(|version, image| is_id(version) && is_id(image));
    made
}

/// Whether an image is there and holds nothing that stays out: asked of git, not of the file that names it.
fn goes(git: &Git, image: &str) -> bool {
    commit_at(git, image).is_some() && stays_out(git, image) == Some(false)
}

/// Makes the image of the version an entry of the log names, unless it was made before.
fn add_image(
    git: &Git,
    root: &Path,
    entry: &str,
    made: &mut BTreeMap<String, String>,
    held: &BTreeSet<String>,
) -> Option<()> {
    let mut words = entry.split(' ').filter(|word| !word.is_empty());
    let (commit, tree) = (words.next()?, words.next()?);
    if made.contains_key(commit) {
        return Some(());
    }
    let parents: Vec<&str> = words.collect();
    let image = image_of(git, root, (commit, tree, &parents), (made, held))?;
    made.insert(commit.to_owned(), image);
    Some(())
}

fn rewritten(git: &Git, root: &Path, head: &str) -> Option<String> {
    let file = root.join(".git").join(MAP);
    let kept = made_before(&file);
    let image = images(git, root, head, kept).filter(|image| goes(git, image));
    image.or_else(|| {
        // What the file said does not hold: they are made again from nothing, and come out the same.
        let _ = std::fs::remove_file(&file);
        images(git, root, head, BTreeMap::new()).filter(|image| goes(git, image))
    })
}

/// The image of `head`, with those of the versions before it that the copy does not hold.
fn images(
    git: &Git,
    root: &Path,
    head: &str,
    mut made: BTreeMap<String, String>,
) -> Option<String> {
    // A version the copy holds is its own image.
    let sent = commit_at(git, TRACKED).map(|commit| format!("^{commit}"));
    let mut args = vec![
        "log",
        "--reverse",
        "--topo-order",
        "--format=%H %T %P",
        head,
    ];
    args.extend(sent.as_deref());
    let held = held_already(git)?;
    let told = String::from_utf8(git.read(&args, &[])?).ok()?;
    for entry in told.lines() {
        add_image(git, root, entry, &mut made, &held)?;
    }
    std::fs::write(root.join(".git").join(MAP), serde_json::to_vec(&made).ok()?).ok()?;
    Some(made.get(head).map_or(head, String::as_str).to_owned())
}

/// The commit to send for `head`: itself, when nothing in its history stays out.
pub(crate) fn image(root: &Path, head: &str) -> Option<String> {
    let git = Git::new(root);
    let rewriting = root.join(".git").join(MAP).exists();
    if !rewriting && !stays_out(&git, head)? {
        return Some(head.to_owned());
    }
    rewritten(&git, root, head)
}

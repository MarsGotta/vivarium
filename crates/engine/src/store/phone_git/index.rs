//! The index: `read-tree`, `update-index`, `write-tree`, `ls-files` and `check-ignore`.

use std::io::Write as _;
use std::path::Path;

use git2::{Index, IndexEntry, IndexTime, Oid};

use super::objects::named;
use super::{Asked, line};

/// The index the command works on: the one it names, or the repository's own.
fn index(asked: &Asked<'_>) -> Option<Index> {
    match asked.writing.index {
        Some(path) => Index::open(path).ok(),
        None => asked.repo.index().ok(),
    }
}

pub(super) fn answer(command: &str, asked: &Asked<'_>) -> Option<Vec<u8>> {
    match command {
        "read-tree" => read_tree(asked),
        "update-index" => update_index(asked),
        "write-tree" => write_tree(asked),
        "ls-files" => ls_files(asked),
        _ => check_ignore(asked),
    }
}

fn read_tree(asked: &Asked<'_>) -> Option<Vec<u8>> {
    let mut index = index(asked)?;
    let from = *asked.words().last()?;
    if from == "--empty" {
        index.clear().ok()?;
    } else {
        let tree = asked.repo.revparse_single(from).ok()?.peel_to_tree().ok()?;
        index.read_tree(&tree).ok()?;
    }
    index.write().ok()?;
    Some(Vec::new())
}

fn entry(path: &[u8], id: Oid, mode: u32) -> IndexEntry {
    let never = IndexTime::new(0, 0);
    IndexEntry {
        ctime: never,
        mtime: never,
        dev: 0,
        ino: 0,
        mode,
        uid: 0,
        gid: 0,
        file_size: 0,
        id,
        flags: 0,
        flags_extended: 0,
        path: path.to_vec(),
    }
}

/// One line of `--index-info`: `mode id<tab>path`, a mode of 0 removing.
fn put(index: &mut Index, line: &[u8]) -> Option<()> {
    let tab = line.iter().position(|byte| *byte == b'\t')?;
    let (head, path) = (std::str::from_utf8(&line[..tab]).ok()?, &line[tab + 1..]);
    let (mode, id) = head.split_once(' ')?;
    let mode = u32::from_str_radix(mode, 8).ok()?;
    if mode == 0 {
        let path = Path::new(std::str::from_utf8(path).ok()?);
        return index.remove_path(path).ok();
    }
    index.add(&entry(path, Oid::from_str(id).ok()?, mode)).ok()
}

fn update_index(asked: &Asked<'_>) -> Option<Vec<u8>> {
    let mut index = index(asked)?;
    for line in asked.input().split(|byte| *byte == 0) {
        if !line.is_empty() {
            put(&mut index, line)?;
        }
    }
    index.write().ok()?;
    Some(Vec::new())
}

fn write_tree(asked: &Asked<'_>) -> Option<Vec<u8>> {
    Some(line(index(asked)?.write_tree_to(&asked.repo).ok()?))
}

/// What git's debug listing says of an entry besides its name: only the flags are read.
fn flags(entry: &IndexEntry) -> u16 {
    const ASSUMED: u16 = 0x8000;
    const STAGE: u16 = 0x3000;
    (entry.flags & (ASSUMED | STAGE)) | entry.flags_extended
}

fn staged(asked: &Asked<'_>) -> Option<Vec<u8>> {
    let mut told = Vec::new();
    let mut entries: Vec<_> = index(asked)?.iter().collect();
    // Git's order is by the bytes of the name, whatever the file system says of capitals.
    entries.sort_by(|a, b| a.path.cmp(&b.path));
    for entry in entries {
        if !named(&entry.path, asked.paths) {
            continue;
        }
        let stage = (entry.flags >> 12) & 3;
        write!(told, "{:06o} {} {stage}\t", entry.mode, entry.id).ok()?;
        told.extend(&entry.path);
        told.push(0);
        if asked.has("--debug") {
            let flags = flags(&entry);
            write!(
                told,
                "  ctime: 0:0\n  mtime: 0:0\n  dev: 0\tino: 0\n  uid: 0\tgid: 0\n  size: 0\tflags: {flags:x}\n"
            )
            .ok()?;
        }
    }
    Some(told)
}

/// Whether git would not look at what is at `path`.
fn ignored(asked: &Asked<'_>, path: &Path) -> Option<bool> {
    let own = path.file_name().is_some_and(|name| name == ".git");
    Some(own || asked.repo.is_path_ignored(path).ok()?)
}

/// The files under `folder` that git would track: the tracked ones and the ones no rule ignores.
fn others(asked: &Asked<'_>, folder: &Path, found: &mut Vec<String>) -> Option<()> {
    for entry in std::fs::read_dir(asked.root.join(folder)).ok()? {
        let entry = entry.ok()?;
        let path = folder.join(entry.file_name());
        if ignored(asked, &path)? {
            continue;
        }
        if entry.file_type().ok()?.is_dir() {
            others(asked, &path, found)?;
        } else {
            found.push(path.to_str()?.to_owned());
        }
    }
    Some(())
}

fn ls_files(asked: &Asked<'_>) -> Option<Vec<u8>> {
    if asked.has("--stage") {
        return staged(asked);
    }
    let mut found = Vec::new();
    others(asked, Path::new(""), &mut found)?;
    let tracked = index(asked)?;
    found.extend(
        tracked
            .iter()
            .filter_map(|entry| String::from_utf8(entry.path).ok()),
    );
    found.retain(|path| named(path.as_bytes(), asked.paths));
    found.sort();
    found.dedup();
    let mut told = found.join("\0");
    if !told.is_empty() {
        told.push('\0');
    }
    Some(told.into_bytes())
}

/// The paths among the input that a rule ignores and the index does not hold; refused when there is none, as git does.
fn check_ignore(asked: &Asked<'_>) -> Option<Vec<u8>> {
    let tracked = index(asked)?;
    let mut told = Vec::new();
    for path in asked.input().split(|byte| *byte == 0) {
        let Ok(name) = std::str::from_utf8(path) else {
            continue;
        };
        if name.is_empty() || tracked.get_path(Path::new(name), 0).is_some() {
            continue;
        }
        if asked.repo.is_path_ignored(name).ok()? {
            told.extend(path);
            told.push(0);
        }
    }
    (!told.is_empty()).then_some(told)
}

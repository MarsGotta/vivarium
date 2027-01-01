//! The links of the files a conversion writes. A relative link of an original points at where its target
//! was; once the conversion has moved everything, it points where that target is now: at the file the
//! conversion made of it, when there is one, or else at the archive, where the original is kept as it was.
//! A link to anything else (a web address, a file nobody moved, a file that is not there) stays as written.
//! A file of hers that stays where it is and points at something that moves gets a unit of its own.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use vivarium_core::{relative, slug};

use super::units::{Make, RootBody, Unit, Write, destination, hash_of};
use crate::base::names::nfc;

/// Where the text being rewritten came from and where it goes.
pub(super) struct Ctx<'a> {
    /// The space, to see which files are there.
    pub(super) space: &'a std::path::Path,
    /// The original the text is taken from, relative to the space.
    pub(super) source: &'a str,
    /// The folder the new file is in: relative to the work's folder when it is inside it, else to the space.
    pub(super) to_dir: &'a str,
    /// Whether the new file is inside the work's folder.
    pub(super) within: bool,
    /// The work's folder, relative to the space.
    pub(super) folder: &'a str,
    /// Everything the conversion moves and makes.
    pub(super) moved: &'a [Unit],
}

impl Ctx<'_> {
    /// The folder the new file is in, relative to the space.
    fn space_dir(&self) -> String {
        if self.within {
            format!("{}/{}", self.folder, self.to_dir)
                .trim_end_matches('/')
                .to_owned()
        } else {
            self.to_dir.to_owned()
        }
    }
}

/// The text with each relative link that points at an original the conversion moved pointing at its new place.
pub(super) fn rewrite(text: &str, ctx: &Ctx<'_>) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find("](") {
        let (before, after) = rest.split_at(at + 2);
        out.push_str(before);
        let end = after.find([')', ' ', '\n']).unwrap_or(after.len());
        let (target, tail) = after.split_at(end);
        out.push_str(&follow(target, ctx));
        rest = tail;
    }
    out.push_str(rest);
    out
}

/// What one link becomes.
fn follow(target: &str, ctx: &Ctx<'_>) -> String {
    let (path, fragment) = target
        .find(['#', '?'])
        .map_or((target, ""), |at| target.split_at(at));
    let Some(original) = original_of_link(path, ctx) else {
        return unmoved(target, path, fragment, ctx);
    };
    let (made, fragment) = match made_of(&original, fragment, ctx) {
        Some((made, keeps)) => (made, if keeps { fragment } else { "" }),
        None => (destination(ctx.moved, ctx.folder, &original), fragment),
    };
    let link = relative(&ctx.space_dir(), &made);
    format!("{}{fragment}", link.replace(' ', "%20"))
}

/// A link to something the conversion does not move: it is the same file, and the new file is somewhere else,
/// so the link says the way from there. A link to a file that is not there is left as it was written.
fn unmoved(target: &str, path: &str, fragment: &str, ctx: &Ctx<'_>) -> String {
    if path.is_empty() || path.contains(':') || path.starts_with('/') || path.contains("//") {
        return target.to_owned();
    }
    let from = ctx.source.rsplit_once('/').map_or("", |(dir, _)| dir);
    // A file that stays where it is has nothing to say again.
    if !ctx.within && ctx.to_dir == from {
        return target.to_owned();
    }
    let Some(there) = joined(path, from) else {
        return target.to_owned();
    };
    if !ctx.space.join(&there).exists() {
        return target.to_owned();
    }
    let link = relative(&ctx.space_dir(), &there);
    format!("{}{fragment}", link.replace(' ', "%20"))
}

/// The original a link points at, when the conversion moved it.
fn original_of_link(path: &str, ctx: &Ctx<'_>) -> Option<String> {
    if path.is_empty() || path.contains(':') || path.starts_with('/') || path.contains("//") {
        return None;
    }
    let from = ctx.source.rsplit_once('/').map_or("", |(dir, _)| dir);
    let original = nfc(&joined(path, from)?);
    ctx.moved
        .iter()
        .any(|unit| unit.moves.iter().any(|moved| nfc(moved) == original))
        .then_some(original.clone())
        .or_else(|| folder_moved(&original, ctx).then_some(original))
}

/// Whether a folder is moved: something in it is, and nothing else is left in it.
fn folder_moved(original: &str, ctx: &Ctx<'_>) -> bool {
    let inside = format!("{original}/");
    let moved: Vec<String> = ctx
        .moved
        .iter()
        .flat_map(|unit| unit.moves.iter().map(|rel| nfc(rel)))
        .collect();
    moved.iter().any(|rel| rel.starts_with(&inside))
        && files_in(&ctx.space.join(original), original)
            .iter()
            .all(|rel| moved.contains(&nfc(rel)))
}

/// The files under a folder of the space, as paths relative to the space; none when it is not there.
fn files_in(dir: &std::path::Path, rel: &str) -> Vec<String> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = format!("{rel}/{name}");
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            out.extend(files_in(&entry.path(), &path));
        } else {
            out.push(path);
        }
    }
    out
}

/// The path a relative link names, from the folder `from` of the file that holds it.
fn joined(path: &str, from: &str) -> Option<String> {
    let decoded = percent_encoding::percent_decode_str(path)
        .decode_utf8()
        .ok()?;
    let mut parts: Vec<&str> = from.split('/').filter(|part| !part.is_empty()).collect();
    for part in decoded.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            name => parts.push(name),
        }
    }
    Some(parts.join("/"))
}

/// The files the conversion makes of an original: its roots, its documents, its branches.
pub(super) fn writes_of<'a>(original: &str, moved: &'a [Unit]) -> Vec<&'a Write> {
    moved
        .iter()
        .flat_map(|unit| &unit.writes)
        .filter(|write| {
            sources_of(&write.make)
                .iter()
                .any(|source| nfc(source) == original)
        })
        .collect()
}

/// The originals a file is made of.
fn sources_of(make: &Make) -> Vec<&str> {
    match make {
        Make::Root { source, more, .. } => std::iter::once(source.as_str())
            .chain(more.iter().map(|part| part.source.as_str()))
            .collect(),
        Make::Compose { source, .. } | Make::Document { source, .. } => vec![source.as_str()],
        Make::Moved {
            source,
            whole,
            claims,
            ..
        } if *whole || !claims.is_empty() => {
            vec![source.as_str()]
        }
        _ => Vec::new(),
    }
}

/// The file the conversion made of the original a link points at, when one of them is what the link means:
/// the one named by its fragment, or the only one there is; and whether the fragment still names a place in
/// it. An original that became many branches, such as an episode, is its episode.
fn made_of(original: &str, fragment: &str, ctx: &Ctx<'_>) -> Option<(String, bool)> {
    let made = writes_of(original, ctx.moved);
    let wanted = slug(
        &percent_encoding::percent_decode_str(fragment.trim_start_matches('#')).decode_utf8_lossy(),
    );
    if wanted.is_empty() {
        return whole_target(&made);
    }
    if let Some(write) = made.iter().find(|write| {
        titled(&write.make).is_some_and(|title| slug(title) == wanted)
            || claims(&write.make, &wanted)
    }) {
        return Some((write.target.clone(), false));
    }
    // A whole file that was copied keeps its headings, so the fragment still finds its place.
    let wholes: Vec<&&Write> = made
        .iter()
        .filter(|write| whole_file(&write.make))
        .collect();
    match wholes.as_slice() {
        [one] if made.len() == 1 || matches!(one.make, Make::Moved { .. }) => {
            Some((one.target.clone(), true))
        }
        _ => None,
    }
}

/// The file a link with no place in it means: the only one, the only whole one, or the episode.
fn whole_target(made: &[&Write]) -> Option<(String, bool)> {
    let wholes: Vec<&&Write> = made
        .iter()
        .filter(|write| whole_file(&write.make))
        .collect();
    match (made, wholes.as_slice()) {
        ([one], _) => Some((one.target.clone(), false)),
        ([], _) => None,
        (_, [one]) => Some((one.target.clone(), false)),
        _ => made
            .iter()
            .filter(|write| {
                matches!(write.make, Make::Compose { .. }) && write.target.ends_with("/branch.md")
            })
            .min_by_key(|write| write.target.matches('/').count())
            .map(|write| (write.target.clone(), false)),
    }
}

/// Whether a file holds the section of its source that a heading names.
fn claims(make: &Make, wanted: &str) -> bool {
    matches!(make, Make::Moved { claims, .. } if claims.iter().any(|claim| claim == wanted))
}

/// Whether a file is a whole original, with its headings.
fn whole_file(make: &Make) -> bool {
    matches!(
        make,
        Make::Document { .. }
            | Make::Moved { whole: true, .. }
            | Make::Root {
                body: RootBody::AfterHeading | RootBody::Described { .. },
                ..
            }
    )
}

/// The name a made file answers a link's fragment with.
fn titled(make: &Make) -> Option<&str> {
    match make {
        Make::Root { title, .. } => Some(title),
        _ => None,
    }
}

/// A unit for each of these files of hers that has a link to something the units move, with the links as they
/// will be. A file that is itself moved is left to the unit that moves it.
pub(crate) fn relinks(space: &Path, folder: &str, files: &[String], units: &[Unit]) -> Vec<Unit> {
    let moved: BTreeSet<String> = units
        .iter()
        .flat_map(|unit| unit.moves.iter().map(|rel| nfc(rel)))
        .collect();
    let mut made = Vec::new();
    for rel in files {
        if moved.contains(&nfc(rel)) {
            continue;
        }
        let Ok(text) = fs::read_to_string(space.join(rel)) else {
            continue;
        };
        let ctx = Ctx {
            space,
            source: rel,
            to_dir: rel.rsplit_once('/').map_or("", |(dir, _)| dir),
            within: false,
            folder,
            moved: units,
        };
        let linked = rewrite(&text, &ctx);
        if linked != text {
            made.push(Unit {
                to: Vec::new(),
                label: format!("Enlaces · {rel}"),
                moves: Vec::new(),
                writes: vec![Write {
                    target: rel.clone(),
                    make: Make::Rewrite {
                        base: hash_of(&text),
                        text: linked,
                    },
                }],
            });
        }
    }
    made
}

/// The Markdown files of the space outside the work's folder, its archive and what is hidden.
pub(crate) fn collect_markdown(space: &Path, rel: &str, folder: &str, out: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(space.join(rel)) else {
        return;
    };
    let mut names: Vec<(String, bool)> = entries
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            let kind = entry.file_type().ok()?;
            (!kind.is_symlink()).then_some((name, kind.is_dir()))
        })
        .collect();
    names.sort();
    for (name, is_dir) in names {
        let path = if rel.is_empty() {
            name.clone()
        } else {
            format!("{rel}/{name}")
        };
        if skipped_for_links(&name, &path, folder, rel.is_empty()) {
            continue;
        }
        if is_dir {
            collect_markdown(space, &path, folder, out);
        } else if name.ends_with(".md") {
            out.push(path);
        }
    }
}

/// Whether a name is left out of the files whose links follow what moved: what is hidden, the work's own
/// folder, archives, and what the conversion never touches.
fn skipped_for_links(name: &str, path: &str, folder: &str, at_top: bool) -> bool {
    name.starts_with('.')
        || path == folder
        || matches!(name, "node_modules" | "archive")
        || super::scan::untouched(name, at_top)
}

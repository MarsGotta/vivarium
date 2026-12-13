//! The links of the files a conversion writes. A relative link of an original points at where its target
//! was; once the conversion has moved everything, it points where that target is now: at the file the
//! conversion made of it, when there is one, or else at the archive, where the original is kept as it was.
//! A link to anything else (a web address, a file nobody moved, a file that is not there) stays as written.

use vivarium_core::{relative, slug};

use super::scan::nfc;
use super::units::{Make, RootBody, Unit, Write, destination};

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
    // A folder is moved when what was in it is.
    let inside = format!("{original}/");
    ctx.moved
        .iter()
        .any(|unit| {
            unit.moves
                .iter()
                .any(|moved| nfc(moved) == original || nfc(moved).starts_with(&inside))
        })
        .then_some(original)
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
fn writes_of<'a>(original: &str, moved: &'a [Unit]) -> Vec<&'a Write> {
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
            whole: true,
            ..
        } => vec![source.as_str()],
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
        return match made.as_slice() {
            [one] => Some((one.target.clone(), false)),
            [] => None,
            many => many
                .iter()
                .filter(|write| {
                    matches!(write.make, Make::Compose { .. })
                        && write.target.ends_with("/branch.md")
                })
                .min_by_key(|write| write.target.matches('/').count())
                .map(|write| (write.target.clone(), false)),
        };
    }
    if let Some(write) = made
        .iter()
        .find(|write| titled(&write.make).is_some_and(|title| slug(title) == wanted))
    {
        return Some((write.target.clone(), false));
    }
    // A whole file that was copied keeps its headings, so the fragment still finds its place.
    match made.as_slice() {
        [one] if whole_file(&one.make) => Some((one.target.clone(), true)),
        _ => None,
    }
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

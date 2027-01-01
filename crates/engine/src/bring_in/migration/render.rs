//! What a unit writes: the bytes of each file the conversion makes, from its sources as they are now,
//! where they were or in the archive.

use std::fs;
use std::io;
use std::path::Path;

use vivarium_core::{
    BranchSpec, RootSpec, after_heading, branch_file, document_file, quote, read_part, relative,
    root_file,
};

use super::links;
use super::sheet::sheet_front;
use super::units::{Make, Piece, RootBody, RootMore, Unit, destination, hash_of};

fn read_source(space: &Path, folder: &str, moved: &[Unit], source: &str) -> io::Result<Vec<u8>> {
    match fs::read(space.join(source)) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            fs::read(space.join(destination(moved, folder, source)))
        }
        other => other,
    }
}

fn read_text(space: &Path, folder: &str, moved: &[Unit], source: &str) -> io::Result<String> {
    String::from_utf8(read_source(space, folder, moved, source)?).map_err(io::Error::other)
}

/// The bytes of one range of a source, once the source is known to be the one the range was taken from.
fn source_bytes(
    space: &Path,
    folder: &str,
    moved: &[Unit],
    source: &str,
    hash: &str,
) -> io::Result<String> {
    let text = read_text(space, folder, moved, source)?;
    if hash_of(&text) != hash {
        return Err(io::Error::other("the source changed since it was read"));
    }
    Ok(text)
}

fn aliases_line(aliases: &[String]) -> Option<String> {
    (!aliases.is_empty()).then(|| {
        let items: Vec<String> = aliases
            .iter()
            .map(|alias| format!("  - {}", quote(alias)))
            .collect();
        format!("x-vivarium-alias:\n{}", items.join("\n"))
    })
}

/// A root made of a file of the bible, of a section of one or of a note of a graph, with what the other
/// sources of the same thing say after it: each one after a rule and the name of its file.
fn render_root(
    space: &Path,
    folder: &str,
    moved: &[Unit],
    root: &RootMake<'_>,
) -> io::Result<Vec<u8>> {
    let dir = format!("roots/{}", root.folder);
    let (sources, prose) = root_prose(space, folder, moved, root, &dir)?;
    let (sheet, prose) = sheet_front(root.kit, root.kind, root.lines, &prose);
    let mut lines = root.lines.to_vec();
    lines.extend(sheet);
    lines.extend(aliases_line(root.aliases));
    Ok(root_file(&RootSpec {
        kind: root.kind,
        title: root.title,
        draft: false,
        lines,
        sources,
        body: &prose,
    })
    .into_bytes())
}

/// The text of a root, with what each other source says of it after a rule, and the files it is made of.
fn root_prose(
    space: &Path,
    folder: &str,
    moved: &[Unit],
    root: &RootMake<'_>,
    dir: &str,
) -> io::Result<(Vec<String>, String)> {
    let mut sources = Vec::new();
    let mut prose = String::new();
    let parts = std::iter::once((root.source, root.body, "")).chain(
        root.more
            .iter()
            .map(|part| (part.source.as_str(), &part.body, part.label.as_str())),
    );
    for (source, body, label) in parts {
        let archived = destination(moved, folder, source);
        let archived = archived
            .strip_prefix(&format!("{folder}/"))
            .unwrap_or(source);
        let said = relative(dir, archived);
        if !sources.contains(&said) {
            sources.push(said);
        }
        let said = body_of_root(space, folder, moved, source, body)?;
        let ctx = links::Ctx {
            space,
            source,
            to_dir: dir,
            within: true,
            folder,
            moved,
        };
        if !label.is_empty() {
            prose.push_str(&format!("\n\n---\n\n**{label}**\n\n"));
        }
        prose.push_str(&links::rewrite(&said, &ctx));
    }
    Ok((sources, prose))
}

/// What one source says, as the root takes it.
fn body_of_root(
    space: &Path,
    folder: &str,
    moved: &[Unit],
    source: &str,
    body: &RootBody,
) -> io::Result<String> {
    Ok(match body {
        RootBody::AfterHeading => {
            after_heading(&read_text(space, folder, moved, source)?).to_owned()
        }
        RootBody::Described { description } => format!(
            "{description}\n\n{}",
            after_heading(&read_text(space, folder, moved, source)?).trim_start()
        ),
        RootBody::Span { start, end, hash } => {
            source_bytes(space, folder, moved, source, hash)?[*start..*end].to_owned()
        }
        RootBody::Text { text } => text.clone(),
    })
}

/// What a root is made of, as `render_root` reads it.
struct RootMake<'a> {
    kind: &'a str,
    folder: &'a str,
    title: &'a str,
    source: &'a str,
    aliases: &'a [String],
    lines: &'a [String],
    body: &'a RootBody,
    more: &'a [RootMore],
    kit: &'a str,
}

/// The folder a file of the work is in, relative to the work's own folder.
fn dir_in_work<'a>(folder: &str, target: &'a str) -> &'a str {
    let inside = target.strip_prefix(&format!("{folder}/")).unwrap_or(target);
    inside.rsplit_once('/').map_or("", |(dir, _)| dir)
}

/// A file made of ranges of one file and text written when the conversion was planned.
fn render_compose(
    space: &Path,
    folder: &str,
    moved: &[Unit],
    source: &str,
    hash: &str,
    pieces: &[Piece],
) -> io::Result<String> {
    let text = source_bytes(space, folder, moved, source, hash)?;
    let made: String = pieces
        .iter()
        .map(|piece| match piece {
            Piece::Text { text } => text.clone(),
            Piece::Source { start, end } => text[*start..*end].to_owned(),
            Piece::Plain { start, end } => plain_comment(&text[*start..*end]),
        })
        .collect();
    Ok(made)
}

/// What a comment says, as a paragraph of its own: `<!-- nota: Publicada el 1 de diciembre. -->` is
/// «Publicada el 1 de diciembre.».
fn plain_comment(comment: &str) -> String {
    let inner = comment
        .trim()
        .strip_prefix("<!--")
        .and_then(|rest| rest.trim_end().strip_suffix("-->"))
        .unwrap_or(comment)
        .trim();
    let said = inner
        .get(..5)
        .filter(|head| head.eq_ignore_ascii_case("nota:"))
        .map_or(inner, |_| inner[5..].trim());
    format!("{said}\n\n")
}

/// The file of a part kept as the author kept it, with the front matter of the work.
fn part_file(text: &str, make: &Make) -> Vec<u8> {
    let Make::Part {
        title,
        order,
        published,
        label,
        level,
        named,
        approved,
        planned,
        ..
    } = make
    else {
        return Vec::new();
    };
    branch_file(&BranchSpec {
        due: None,
        level,
        title,
        order: *order,
        published: published.as_deref(),
        approved: *approved,
        planned: planned.as_deref(),
        label: label.as_deref(),
        named: *named,
        number: None,
        body: &vivarium_core::mark_breaks(read_part(text).body, title),
    })
    .into_bytes()
}

/// The file of a root, from what the conversion planned of it.
fn render_made_root(
    space: &Path,
    folder: &str,
    moved: &[Unit],
    make: &Make,
) -> io::Result<Vec<u8>> {
    let Make::Root {
        kind,
        folder: root_folder,
        title,
        source,
        aliases,
        lines,
        body,
        more,
        kit,
        ..
    } = make
    else {
        return Ok(Vec::new());
    };
    render_root(
        space,
        folder,
        moved,
        &RootMake {
            kind,
            folder: root_folder,
            title,
            source,
            aliases,
            lines,
            body,
            more,
            kit,
        },
    )
}

/// A file made of ranges of one file: with its links where they are now when it is a plan or a note, and with
/// its scene markers when it is the prose of a part with scenes, where a row of dashes changes scene.
fn render_composed(at: &Landing<'_>, make: &Make) -> io::Result<Vec<u8>> {
    let Make::Compose {
        source,
        hash,
        pieces,
        links: follow,
    } = make
    else {
        return Ok(Vec::new());
    };
    let text = render_compose(at.space, at.folder, at.moved, source, hash, pieces)?;
    let made = if *follow {
        at.follow(&text, source)
    } else {
        // The whole file, so that a body that opens with a row is not read as front matter.
        vivarium_core::mark_breaks(&text, at.target)
    };
    Ok(made.into_bytes())
}

/// Where a file goes, and what it may look at to say where its links go.
struct Landing<'a> {
    space: &'a Path,
    folder: &'a str,
    moved: &'a [Unit],
    target: &'a str,
}

impl Landing<'_> {
    /// The text of a file made of `source`, with its links where they are now.
    fn follow(&self, text: &str, source: &str) -> String {
        let ctx = links::Ctx {
            space: self.space,
            source,
            to_dir: dir_in_work(self.folder, self.target),
            within: self.target.starts_with(&format!("{}/", self.folder)),
            folder: self.folder,
            moved: self.moved,
        };
        links::rewrite(text, &ctx)
    }
}

pub(super) fn render(
    space: &Path,
    folder: &str,
    moved: &[Unit],
    target: &str,
    make: &Make,
) -> io::Result<Vec<u8>> {
    let at = Landing {
        space,
        folder,
        moved,
        target,
    };
    match make {
        Make::Existing => Ok(Vec::new()),
        Make::Rewrite { text, .. } | Make::Text { text } => Ok(text.clone().into_bytes()),
        Make::Moved { text, source, .. } => Ok(at.follow(text, source).into_bytes()),
        Make::Raw { source } => read_source(space, folder, moved, source),
        Make::Root { .. } => render_made_root(space, folder, moved, make),
        Make::Compose { .. } => render_composed(&at, make),
        Make::Part { source, .. } => {
            let text = read_text(space, folder, moved, source)?;
            Ok(part_file(&text, make))
        }
        Make::Document { kind, source } => {
            let text = read_text(space, folder, moved, source)?;
            Ok(document_file(kind, &at.follow(&text, source)).into_bytes())
        }
    }
}

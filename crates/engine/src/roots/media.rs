//! The picture, the cover and the gallery of a root: what the page shows, and the checked change the
//! author makes to them. They live in the root's header (`x-vivarium-picture`, `x-vivarium-cover`,
//! `x-vivarium-media`) and their files in the folder beside it with the same stem.

use std::path::{Component, Path};

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::{MediaKind, RootHeader, assets_folder, media_kind, split};

use crate::error::EngineError;
use crate::store::Directory;

/// What a file of a root's gallery is, which decides how the page shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum RootMediaKind {
    /// A picture.
    Image,
    /// A sound.
    Audio,
    /// A film.
    Video,
}

/// One file of a root's gallery.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RootMediaItem {
    /// The file, relative to the root file, as the header writes it.
    pub file: String,
    /// The words the author gave it, empty when none.
    pub caption: String,
    /// What it is.
    pub kind: RootMediaKind,
}

/// What a root carries besides its words: the picture's own words, an optional cover and the gallery.
/// The picture itself is in the root's summary, which the lists and the map share.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RootMedia {
    /// What the picture shows, when the author said.
    pub picture_alt: Option<String>,
    /// The cover's file, relative to the root file.
    pub cover: Option<String>,
    /// The gallery, in the author's order.
    pub items: Vec<RootMediaItem>,
}

impl RootMedia {
    /// What a header says of the root's media.
    pub(crate) fn of(header: &RootHeader<'_>) -> Self {
        Self {
            picture_alt: header.picture_alt().map(str::to_owned),
            cover: header.cover().map(str::to_owned),
            items: header
                .media()
                .into_iter()
                .filter_map(|entry| {
                    let kind = match media_kind(&entry.file)? {
                        MediaKind::Image => RootMediaKind::Image,
                        MediaKind::Audio => RootMediaKind::Audio,
                        MediaKind::Video => RootMediaKind::Video,
                    };
                    Some(RootMediaItem {
                        file: entry.file,
                        caption: entry.caption,
                        kind,
                    })
                })
                .collect(),
        }
    }
}

/// A change the author makes to a root's media. The files are already copied in beside the root.
#[derive(Debug, Clone, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum RootMediaEdit {
    /// Takes a picture as the root's.
    SetPicture {
        /// The file, as the copy returned it.
        file: String,
    },
    /// Takes the picture away; the file stays in the folder.
    ClearPicture,
    /// Says what the picture shows.
    SetPictureAlt {
        /// The words.
        alt: String,
    },
    /// Takes a picture as the cover.
    SetCover {
        /// The file, as the copy returned it.
        file: String,
    },
    /// Takes the cover away; the file stays in the folder.
    ClearCover,
    /// Adds a file to the end of the gallery.
    AddMedia {
        /// The file, as the copy returned it.
        file: String,
        /// Its words, empty for none.
        caption: String,
    },
    /// Takes a file out of the gallery; it stays in the folder.
    RemoveMedia {
        /// Its place in the gallery.
        row: u32,
    },
    /// Changes the words of a file of the gallery.
    CaptionMedia {
        /// Its place in the gallery.
        row: u32,
        /// The words.
        caption: String,
    },
    /// Moves a file of the gallery to another place.
    MoveMedia {
        /// Where it is.
        from: u32,
        /// Where it goes.
        to: u32,
    },
}

fn invalid(why: &str) -> EngineError {
    EngineError::Invalid(why.to_owned())
}

/// Whether `file` is a file the root keeps in its own media folder: `<stem>.assets/<name>`, which
/// exists and is of a kind the page shows. Anything else (a path out, a hidden name, another root's
/// folder) is refused, so that a change to the header can never point the page at another file.
fn check_file(
    work: &Directory,
    owner: &str,
    file: &str,
    images_only: bool,
) -> Result<(), EngineError> {
    let folder = assets_folder(owner).ok_or_else(|| invalid("not a root file"))?;
    let name = folder.rsplit('/').next().unwrap_or_default();
    let inside = file
        .strip_prefix(name)
        .and_then(|rest| rest.strip_prefix('/'))
        .filter(|rest| {
            !rest.is_empty() && !rest.contains(['/', '\\', '\0']) && !rest.starts_with('.')
        });
    let kind = media_kind(file);
    if inside.is_none() || kind.is_none() || (images_only && kind != Some(MediaKind::Image)) {
        return Err(invalid("not a file of this root's media"));
    }
    let path = Path::new(owner)
        .parent()
        .unwrap_or(Path::new(""))
        .join(file);
    work.open_regular(&path)
        .map_err(|_| EngineError::NotFound(file.to_owned()))?;
    Ok(())
}

/// The header after one change, or why it cannot be made.
///
/// # Errors
/// When a file is not one the root keeps in its media folder, a place is not in the gallery, or the
/// header cannot take the change without touching anything else.
pub(crate) fn apply(
    work: &Directory,
    owner: &str,
    front: &str,
    edit: &RootMediaEdit,
) -> Result<String, EngineError> {
    let header =
        RootHeader::read(front).ok_or_else(|| invalid("the root has unreadable front matter"))?;
    let changed = match edit {
        RootMediaEdit::SetPicture { file } => {
            check_file(work, owner, file, true)?;
            header.with_picture(Some(file))
        }
        RootMediaEdit::SetCover { file } => {
            check_file(work, owner, file, true)?;
            header.with_cover(Some(file))
        }
        RootMediaEdit::AddMedia { file, caption } => {
            check_file(work, owner, file, false)?;
            header.with_media_added(file, caption)
        }
        other => unchecked(&header, other),
    };
    changed.ok_or_else(|| invalid("the media of the root cannot be changed independently"))
}

/// The changes that name no file.
fn unchecked(header: &RootHeader<'_>, edit: &RootMediaEdit) -> Option<String> {
    match edit {
        RootMediaEdit::ClearPicture => header.with_picture(None),
        RootMediaEdit::SetPictureAlt { alt } => header.picture().and(header.with_picture_alt(alt)),
        RootMediaEdit::ClearCover => header.with_cover(None),
        other => in_gallery(header, other),
    }
}

/// The changes to the places of the gallery.
fn in_gallery(header: &RootHeader<'_>, edit: &RootMediaEdit) -> Option<String> {
    let place = |row: &u32| usize::try_from(*row).ok();
    match edit {
        RootMediaEdit::RemoveMedia { row } => header.without_media(place(row)?),
        RootMediaEdit::CaptionMedia { row, caption } => {
            header.with_media_caption(place(row)?, caption)
        }
        RootMediaEdit::MoveMedia { from, to } => header.with_media_moved(place(from)?, place(to)?),
        _ => None,
    }
}

/// How a root reads to a model: its file, with its pictures said in words where its text begins. A
/// model never gets the bytes of a picture, a sound or a film, nor a path to one.
pub(crate) fn for_the_model(source: &str) -> String {
    let parts = split(source);
    let Some(header) = RootHeader::read(parts.front) else {
        return source.to_owned();
    };
    let media = RootMedia::of(&header);
    let mut notes = Vec::new();
    if let Some(alt) = header.picture().map(|_| header.picture_alt().unwrap_or("")) {
        notes.push(format!("[imagen: {alt}]"));
    }
    for item in &media.items {
        let word = match item.kind {
            RootMediaKind::Image => "imagen",
            RootMediaKind::Audio => "audio",
            RootMediaKind::Video => "vídeo",
        };
        notes.push(format!("[{word}: {}]", item.caption));
    }
    if notes.is_empty() {
        return source.to_owned();
    }
    let front = header
        .without_media_fields()
        .unwrap_or_else(|| parts.front.to_owned());
    format!(
        "{}{front}\n\n{}\n{}",
        parts.bom,
        notes.join("\n"),
        parts.body
    )
}

/// The folder names of a path, with `..` and `.` taken out; none when the path climbs out of its start.
fn clean(path: &Path) -> Option<Vec<String>> {
    let mut parts: Vec<String> = Vec::new();
    for part in path.components() {
        match part {
            Component::Normal(name) => parts.push(name.to_str()?.to_owned()),
            Component::ParentDir => {
                parts.pop()?;
            }
            Component::CurDir => {}
            _ => return None,
        }
    }
    Some(parts)
}

/// The paths of the media of a root that moves to another folder, so that they still lead to the same
/// files: the files stay where they are, and each path says how to get there from the new place.
pub(crate) fn follow_move(front: &str, from: &str, to: &str) -> Option<String> {
    let header = RootHeader::read(front)?;
    let (from_dir, to_dir) = (Path::new(from).parent()?, Path::new(to).parent()?);
    if from_dir == to_dir {
        return Some(front.to_owned());
    }
    let there = clean(to_dir)?;
    header.rewrite_media_paths(|path| {
        if path.starts_with('/') || path.contains([':', '\\']) {
            return None;
        }
        let target = clean(&from_dir.join(path))?;
        let common = target
            .iter()
            .zip(&there)
            .take_while(|(a, b)| a == b)
            .count();
        let mut parts = vec![".."; there.len() - common];
        parts.extend(target[common..].iter().map(String::as_str));
        Some(parts.join("/"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    type Test = Result<(), &'static str>;

    fn picture_of(front: &str) -> Option<String> {
        RootHeader::read(front)?.picture().map(str::to_owned)
    }

    #[test]
    fn a_moved_root_still_reaches_its_files() -> Test {
        let front = "---\ntype: Character\nx-vivarium-picture: nora.assets/p.png\nx-vivarium-media:\n  - file: nora.assets/a.m4a\n---\n";
        let moved = follow_move(
            front,
            "roots/characters/nora.md",
            "roots/characters/crew/nora.md",
        )
        .ok_or("moved")?;
        assert_eq!(picture_of(&moved).as_deref(), Some("../nora.assets/p.png"));
        let files = RootHeader::read(&moved).map(|h| h.media()).ok_or("reads")?;
        assert_eq!(files[0].file, "../nora.assets/a.m4a");
        let same = follow_move(
            front,
            "roots/characters/nora.md",
            "roots/characters/nora-2.md",
        );
        assert_eq!(same.as_deref(), Some(front));
        let back = follow_move(
            &moved,
            "roots/characters/crew/nora.md",
            "roots/characters/nora.md",
        )
        .ok_or("back")?;
        assert_eq!(picture_of(&back).as_deref(), Some("nora.assets/p.png"));
        Ok(())
    }

    #[test]
    fn a_model_reads_pictures_as_words() {
        let source = "---\ntype: Character\nx-vivarium-picture: n.assets/p.png\nx-vivarium-picture-alt: Nora en la ventana\nx-vivarium-media:\n  - file: n.assets/v.m4a\n    caption: Cómo suena cuando miente\n---\n\nNora.\n";
        let read = for_the_model(source);
        assert!(
            read.contains("\n[imagen: Nora en la ventana]\n[audio: Cómo suena cuando miente]\n")
        );
        assert!(read.ends_with("\nNora.\n"));
        assert!(
            !read.contains("n.assets"),
            "no path to a file goes to a model"
        );
        assert!(read.starts_with("---\ntype: Character\n---\n"));
        let plain = "---\ntype: Character\n---\n\nNora.\n";
        assert_eq!(for_the_model(plain), plain);
    }
}

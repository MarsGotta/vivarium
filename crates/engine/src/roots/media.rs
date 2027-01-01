//! The picture, the cover and the gallery of a root: what the page shows, and the checked change the
//! author makes to them. They live in the root's header (`x-vivarium-picture`, `x-vivarium-cover`,
//! `x-vivarium-media`) and their files in the folder beside it with the same stem.

use std::path::{Component, Path};

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::{MediaKind, RootHeader, assets_folder, media_kind, split};

use crate::base::error::EngineError;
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
    // The page lists only the files it shows; the rows it sends are among those, and the header's own list has the others too.
    let shown: Vec<usize> = header
        .media()
        .iter()
        .enumerate()
        .filter(|(_, entry)| media_kind(&entry.file).is_some())
        .map(|(at, _)| at)
        .collect();
    let place = |row: &u32| shown.get(usize::try_from(*row).ok()?).copied();
    match edit {
        RootMediaEdit::RemoveMedia { row } => header.without_media(place(row)?),
        RootMediaEdit::CaptionMedia { row, caption } => {
            header.with_media_caption(place(row)?, caption)
        }
        RootMediaEdit::MoveMedia { from, to } => header.with_media_moved(place(from)?, place(to)?),
        _ => None,
    }
}

/// The words said in place of a root's picture and gallery.
fn notes_of(header: &RootHeader<'_>) -> Vec<String> {
    let media = RootMedia::of(header);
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
    notes
}

/// How a root reads to a model: its file, with its pictures said in words where its text begins. A
/// model never gets the bytes of a picture, a sound or a film, nor a path to one.
pub(crate) fn for_the_model(source: &str) -> String {
    let parts = split(source);
    if parts.front.is_empty() {
        return source.to_owned();
    }
    let Some(header) = RootHeader::read(parts.front) else {
        // A header that cannot be read cannot be told apart from its media: one that names a file does not go at all.
        return if parts.front.lines().any(vivarium_core::names_a_media_file) {
            format!("{}{}", parts.bom, parts.body)
        } else {
            source.to_owned()
        };
    };
    let notes = notes_of(&header);
    // Closed, never open: when the media fields cannot be taken out, the header does not go.
    let front = header.without_media_fields().unwrap_or_default();
    let front = front
        .split_inclusive('\n')
        .filter(|line| !vivarium_core::names_a_media_file(line))
        .collect::<String>();
    if notes.is_empty() && front == parts.front {
        return source.to_owned();
    }
    if notes.is_empty() {
        return format!("{}{front}{}", parts.bom, parts.body);
    }
    format!(
        "{}{front}\n\n{}\n{}",
        parts.bom,
        notes.join("\n"),
        parts.body
    )
}

/// The one rule for text of her files that goes to a model: a root's pictures, sounds and films are
/// said in words where its text begins and its header loses their paths, and every media line of the
/// body stands in as a word between brackets. A model never gets a path to a media file nor its bytes.
/// Text with no header and no media is returned as it is.
pub(crate) fn words_for_a_model(text: &str) -> String {
    vivarium_core::with_media_stand_ins(&for_the_model(text))
}

/// The same rule over the text a tool answers with: JSON is read as JSON, so that a file's text inside
/// one of its strings (the review graph, a context pack, search results) is given the same words, and
/// anything else is text. What has nothing to say is returned untouched, byte for byte.
pub(crate) fn words_in_an_answer(answer: &str) -> String {
    let Ok(mut value) = serde_json::from_str::<serde_json::Value>(answer) else {
        return words_for_a_model(answer);
    };
    if !matches!(
        value,
        serde_json::Value::Object(_) | serde_json::Value::Array(_)
    ) {
        return words_for_a_model(answer);
    }
    if words_in_value(&mut value) {
        value.to_string()
    } else {
        answer.to_owned()
    }
}

/// Gives every string of a JSON value the rule; whether any changed.
fn words_in_value(value: &mut serde_json::Value) -> bool {
    match value {
        serde_json::Value::String(text) => {
            let said = words_for_a_model(text);
            let changed = said != *text;
            if changed {
                *text = said;
            }
            changed
        }
        serde_json::Value::Array(items) => items
            .iter_mut()
            .fold(false, |changed, item| words_in_value(item) | changed),
        serde_json::Value::Object(fields) => fields
            .values_mut()
            .fold(false, |changed, item| words_in_value(item) | changed),
        _ => false,
    }
}

/// The paths of the media of a root whose folder moves with it, from the folder's name before and after: only that name changes.
pub(crate) fn carry_paths(source: &str, (old, new): (&str, &str)) -> Option<String> {
    let renamed = |path: &str| {
        let rest = path.strip_prefix(&format!("{old}/"))?;
        (old != new).then(|| format!("{new}/{rest}"))
    };
    rewritten(source, &renamed)
}

/// A root's text with the media paths of its header and the media lines of its body rewritten, every other byte kept.
fn rewritten(source: &str, rebase: &dyn Fn(&str) -> Option<String>) -> Option<String> {
    let parts = split(source);
    let front = RootHeader::read(parts.front)?.rewrite_media_paths(rebase)?;
    let body = vivarium_core::with_media_paths_rewritten(parts.body, rebase);
    Some(format!("{}{front}{body}", parts.bom))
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
pub(crate) fn follow_move(source: &str, from: &str, to: &str) -> Option<String> {
    RootHeader::read(split(source).front)?;
    if Path::new(from).parent()? == Path::new(to).parent()? {
        return Some(source.to_owned());
    }
    rewritten(source, &|path| leading(path, from, to))
}

/// The path that leads from the folder of the file `to` to what `path` named from the folder of the file `from`.
fn leading(path: &str, from: &str, to: &str) -> Option<String> {
    if path.starts_with('/') || path.contains([':', '\\']) {
        return None;
    }
    let there = clean(Path::new(to).parent()?)?;
    let target = clean(&Path::new(from).parent()?.join(path))?;
    let common = target
        .iter()
        .zip(&there)
        .take_while(|(a, b)| a == b)
        .count();
    let mut parts = vec![".."; there.len() - common];
    parts.extend(target[common..].iter().map(String::as_str));
    Some(parts.join("/"))
}

/// A block's text as it is written in the file `to`, when it comes from the file `from`: the pictures, sounds and films it shows stay
/// where they are, and it still leads to them.
pub(crate) fn text_carried(text: &str, from: &str, to: &str) -> String {
    vivarium_core::with_media_paths_rewritten(text, |path| leading(path, from, to))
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
    fn no_path_to_a_file_reaches_a_model_in_any_shape() {
        let cover_only = "---\ntype: Character\ntitle: Nora\nx-vivarium-cover: nora.assets/banner.jpg\n---\n\nNora.\n";
        let read = words_in_an_answer(cover_only);
        assert!(!read.contains("nora.assets"), "leaked: {read}");
        assert!(read.contains("title: Nora") && read.ends_with("Nora.\n"));
        let unreadable =
            "---\ntype: Character\nx-vivarium-picture: nora.assets/p.png\n  bad: [\n---\n\nNora.\n";
        assert!(!words_in_an_answer(unreadable).contains("nora.assets"));
        let other_field = "---\ntype: Character\nx-other: nora.assets/p.png\n---\n\nNora.\n";
        assert!(!words_in_an_answer(other_field).contains("nora.assets"));
        let inline = "---\ntype: Character\n---\n\n- ![a](n.assets/p.png)\n> ![b](n.assets/q.png)\nMira ![c](n.assets/r.png) aquí.\n";
        let read = words_in_an_answer(inline);
        assert!(!read.contains(".assets"), "leaked: {read}");
        assert!(read.contains("- [imagen: a]") && read.contains("Mira [imagen: c] aquí."));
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

#[cfg(test)]
mod gallery_rows {
    use super::*;

    const HEADER: &str = "---\ntype: Character\nx-vivarium-media:\n  - file: n.assets/foto.heic\n    caption: Del móvil\n  - file: n.assets/p.png\n    caption: Retrato\n  - file: n.assets/q.png\n    caption: Otro\n---\n";

    fn apply_to(edit: &RootMediaEdit) -> Option<RootHeader<'static>> {
        let header = RootHeader::read(HEADER)?;
        let changed = unchecked(&header, edit)?;
        RootHeader::read(Box::leak(changed.into_boxed_str()))
    }

    fn files(header: &RootHeader<'_>) -> Vec<String> {
        header.media().into_iter().map(|entry| entry.file).collect()
    }

    /// engine bug review 1: the row the page sends is among the files it shows, not in the header's whole list.
    #[test]
    fn a_row_of_the_page_changes_the_entry_the_page_showed() {
        let removed = apply_to(&RootMediaEdit::RemoveMedia { row: 0 }).map(|h| files(&h));
        assert_eq!(
            removed,
            Some(vec![
                "n.assets/foto.heic".to_owned(),
                "n.assets/q.png".to_owned()
            ])
        );
        let captioned = apply_to(&RootMediaEdit::CaptionMedia {
            row: 0,
            caption: "Nuevo".into(),
        })
        .map(|h| h.media());
        let heic = captioned
            .as_ref()
            .and_then(|m| m.first())
            .map(|e| e.caption.clone());
        assert_eq!(
            heic.as_deref(),
            Some("Del móvil"),
            "the hidden entry keeps its words"
        );
        assert_eq!(
            captioned
                .and_then(|m| m.get(1).map(|e| e.caption.clone()))
                .as_deref(),
            Some("Nuevo")
        );
        let moved = apply_to(&RootMediaEdit::MoveMedia { from: 0, to: 1 }).map(|h| files(&h));
        assert_eq!(
            moved.as_ref().and_then(|f| f.first()).map(String::as_str),
            Some("n.assets/foto.heic")
        );
        assert_eq!(
            moved.as_ref().map(|f| f[1..].to_vec()),
            Some(vec![
                "n.assets/q.png".to_owned(),
                "n.assets/p.png".to_owned()
            ])
        );
    }
}

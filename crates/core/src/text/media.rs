//! The pictures, sounds and films a document or a root carries: which files count as media, what a
//! file may be called when it is copied in, and where a file's media live.
//!
//! A file's media live in a folder beside it with the same stem (`nora-vance.md` has
//! `nora-vance.assets/`). Everything here is a rule over names and sizes; nothing reads a file.

use crate::base::letters::bare_letters;

/// The most a media file may weigh: bigger files make the versions of the author's folder heavy.
pub const MAX_MEDIA_BYTES: usize = 50 * 1024 * 1024;

/// The suffix of a file's media folder: `<stem>.assets`.
const ASSETS_SUFFIX: &str = ".assets";

const IMAGES: [&str; 7] = ["png", "jpg", "jpeg", "gif", "webp", "avif", "svg"];
/// The formats a header image may be added in. HEIC is kept as it is: the system shows it.
const HEADER_IMAGES: [&str; 7] = ["png", "jpg", "jpeg", "gif", "webp", "heic", "heif"];
const AUDIO: [&str; 5] = ["m4a", "mp3", "wav", "aac", "ogg"];
const VIDEO: [&str; 4] = ["mp4", "m4v", "mov", "webm"];

/// What a media file is, which decides how it is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaKind {
    /// Shown as a picture.
    Image,
    /// Shown with an audio player.
    Audio,
    /// Shown with a video player.
    Video,
}

/// Why a file may not be copied in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// A HEIC picture: the author can export it as JPEG.
    Heic,
    /// A format Vivarium does not show, or a file with nothing in it.
    Unsupported,
    /// Over the size cap.
    TooBig,
    /// A name that names no file.
    Nameless,
}

/// The extension of a path in lowercase, when it has one.
fn extension(path: &str) -> Option<String> {
    let name = path.rsplit(['/', '\\']).next()?;
    let (stem, extension) = name.rsplit_once('.')?;
    (!stem.is_empty() && !extension.is_empty()).then(|| extension.to_ascii_lowercase())
}

/// What a path's extension says it is, or none when it is not a media file Vivarium shows.
#[must_use]
pub fn media_kind(path: &str) -> Option<MediaKind> {
    let extension = extension(path)?;
    let extension = extension.as_str();
    if IMAGES.contains(&extension) {
        Some(MediaKind::Image)
    } else if AUDIO.contains(&extension) {
        Some(MediaKind::Audio)
    } else if VIDEO.contains(&extension) {
        Some(MediaKind::Video)
    } else {
        None
    }
}

/// The type a browser needs to play a media file: what each extension is.
const MIME_TYPES: [(&str, &str); 18] = [
    ("heic", "image/heic"),
    ("heif", "image/heif"),
    ("png", "image/png"),
    ("jpg", "image/jpeg"),
    ("jpeg", "image/jpeg"),
    ("gif", "image/gif"),
    ("webp", "image/webp"),
    ("avif", "image/avif"),
    ("svg", "image/svg+xml"),
    ("m4a", "audio/mp4"),
    ("mp3", "audio/mpeg"),
    ("wav", "audio/wav"),
    ("aac", "audio/aac"),
    ("ogg", "audio/ogg"),
    ("mp4", "video/mp4"),
    ("m4v", "video/mp4"),
    ("mov", "video/quicktime"),
    ("webm", "video/webm"),
];

/// The type a browser needs to play a media file, from its extension.
#[must_use]
pub fn mime_type(path: &str) -> &'static str {
    extension(path)
        .and_then(|extension| {
            MIME_TYPES
                .iter()
                .find_map(|(known, mime)| (*known == extension).then_some(*mime))
        })
        .unwrap_or("application/octet-stream")
}

/// Whether a file of this name and size may be copied in, and what it is.
///
/// # Errors
/// The reason, when the format is not shown, the file is empty or over the cap, or the name is empty.
pub fn check_import(file_name: &str, length: usize) -> Result<MediaKind, Refusal> {
    let Some(extension) = extension(file_name) else {
        return Err(Refusal::Nameless);
    };
    if matches!(extension.as_str(), "heic" | "heif") {
        return Err(Refusal::Heic);
    }
    let kind = media_kind(file_name).ok_or(Refusal::Unsupported)?;
    if length == 0 {
        return Err(Refusal::Unsupported);
    }
    if length > MAX_MEDIA_BYTES {
        return Err(Refusal::TooBig);
    }
    Ok(kind)
}

/// Whether a path names a picture in one of the formats a header image is added in.
#[must_use]
pub(crate) fn is_header_image(path: &str) -> bool {
    extension(path).is_some_and(|extension| HEADER_IMAGES.contains(&extension.as_str()))
}

/// Whether a path may stand as a header image: a format it is added in, or any picture a part was given before (SVG, AVIF).
#[must_use]
pub fn shows_as_header(path: &str) -> bool {
    is_header_image(path) || media_kind(path) == Some(MediaKind::Image)
}

/// Whether a picture of this name and size may be added as a header image.
///
/// # Errors
/// The reason, when it is not one of the formats, is empty, over the cap or has no name.
pub fn check_header_image(file_name: &str, length: usize) -> Result<(), Refusal> {
    if extension(file_name).is_none() {
        return Err(Refusal::Nameless);
    }
    if !is_header_image(file_name) || length == 0 {
        return Err(Refusal::Unsupported);
    }
    if length > MAX_MEDIA_BYTES {
        return Err(Refusal::TooBig);
    }
    Ok(())
}

/// Whether a file of any format may be attached to a document. It is only kept beside it, never opened,
/// played or shown. A Markdown file is refused: inside the author's folder it would read as a document of theirs.
///
/// # Errors
/// The reason, when the file is Markdown, empty or over the cap, or its name has no extension to keep.
pub fn check_attachment(file_name: &str, length: usize) -> Result<(), Refusal> {
    // The extension it will be stored with, not the one it arrives with: `notas.m-d` is written `notas.md`.
    let Some((_, extension)) = safe_name(file_name) else {
        return Err(Refusal::Nameless);
    };
    if matches!(extension.as_str(), "md" | "markdown") || length == 0 {
        return Err(Refusal::Unsupported);
    }
    if length > MAX_MEDIA_BYTES {
        return Err(Refusal::TooBig);
    }
    Ok(())
}

/// The stem and the extension a copied file is stored under: the original name made of lowercase
/// ASCII letters, digits and hyphens, with the original extension. Never built from a title.
#[must_use]
pub fn safe_name(file_name: &str) -> Option<(String, String)> {
    let extension = extension(file_name)?;
    let name = file_name.rsplit(['/', '\\']).next()?;
    let stem = name.get(..name.len() - extension.len() - 1)?;
    let mut out = String::new();
    for c in stem.chars().flat_map(bare_letters) {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    let stem = out.trim_end_matches('-');
    let stem = if stem.is_empty() { "media" } else { stem };
    let extension: String = extension
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .collect();
    (!extension.is_empty()).then(|| (stem.to_owned(), extension))
}

/// The name of the `attempt`-th try for a stem: the first is `stem.ext`, then `stem-2.ext`, `stem-3.ext`.
#[must_use]
pub fn numbered_name(stem: &str, extension: &str, attempt: u32) -> String {
    if attempt <= 1 {
        format!("{stem}.{extension}")
    } else {
        format!("{stem}-{attempt}.{extension}")
    }
}

/// The media folder of a Markdown file, as a path relative to the same root as the file:
/// `roots/characters/nora-vance.md` has `roots/characters/nora-vance.assets`. None when the path
/// is not a Markdown file.
#[must_use]
pub fn assets_folder(owner: &str) -> Option<String> {
    let stem = owner.strip_suffix(".md")?;
    let name = stem.rsplit('/').next()?;
    (!name.is_empty()).then(|| format!("{stem}{ASSETS_SUFFIX}"))
}

/// Whether a path (relative to a space) may be shown to the interface: no absolute path, no
/// `..` and no hidden folder such as `.vivarium` or `.git`, and a media file.
#[must_use]
pub fn is_showable(path: &str) -> bool {
    !path.is_empty()
        && !path.starts_with('/')
        && !path.contains('\\')
        && !path.contains('\0')
        && path
            .split('/')
            .all(|part| !part.is_empty() && !part.starts_with('.'))
        && (media_kind(path).is_some() || is_header_image(path))
}

/// A line of a document that is a picture, a sound or a film: a standalone image
/// `![alt text](folder.assets/file.jpg)` or a standalone link `[caption](folder.assets/voice.m4a)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MediaLine {
    /// What the file is, from its extension.
    pub kind: MediaKind,
    /// The alt text of a picture or the caption of a sound or film.
    pub text: String,
    /// The path as the line writes it, relative to the document.
    pub path: String,
}

/// Reads a block's source as a media line, when that is all it is: one line, no title, a relative path
/// with a media extension. Anything else stays the prose it was.
#[must_use]
pub(crate) fn parse_media_line(source: &str) -> Option<MediaLine> {
    let line = source.trim();
    if line.is_empty() || line.contains(['\n', '\r']) {
        return None;
    }
    let (image, rest) = line
        .strip_prefix('!')
        .map_or((false, line), |rest| (true, rest));
    let (text, target) = link_parts(rest)?;
    let path = link_path(target)?;
    let kind = media_kind(path)?;
    // A link to a picture is a link; only an audio or a video is a media block in link form.
    if !image && kind == MediaKind::Image {
        return None;
    }
    Some(MediaLine {
        kind,
        text: unescape(text),
        path: path.to_owned(),
    })
}

/// Reads a block's source as a gallery: two pictures or more, each on its line with no blank line between.
#[must_use]
pub(crate) fn parse_gallery(source: &str) -> Option<Vec<MediaLine>> {
    let pictures: Vec<MediaLine> = source
        .lines()
        .map(|line| parse_media_line(line).filter(|media| media.kind == MediaKind::Image))
        .collect::<Option<_>>()?;
    (pictures.len() > 1).then_some(pictures)
}

/// The text and the target of `[text](target)` standing alone.
fn link_parts(rest: &str) -> Option<(&str, &str)> {
    let rest = rest.strip_prefix('[')?;
    let close = closing_bracket(rest)?;
    let target = rest[close + 1..].strip_prefix('(')?.strip_suffix(')')?;
    Some((&rest[..close], target))
}

/// The path of a link's target when it is a relative file of the document, which never leaves the computer.
fn link_path(target: &str) -> Option<&str> {
    let bracketed = target
        .strip_prefix('<')
        .and_then(|inner| inner.strip_suffix('>'));
    let path = bracketed.unwrap_or(target);
    let read = !path.contains(['<', '>']) && (bracketed.is_some() || stands_bare(path));
    (!path.is_empty() && read && !is_outside_path(path)).then_some(path)
}

/// Whether a link may name the path with no angle brackets around it.
fn stands_bare(path: &str) -> bool {
    !path.contains([' ', ')', '"', '\''])
}

/// A path as the target of a link, between angle brackets when it needs them.
fn target_of(path: &str) -> String {
    if stands_bare(path) {
        path.to_owned()
    } else {
        format!("<{path}>")
    }
}

/// The index of the `]` that closes the text, skipping escaped ones; none when a bracket opens inside.
fn closing_bracket(rest: &str) -> Option<usize> {
    let mut escaped = false;
    for (at, c) in rest.char_indices() {
        match c {
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            '[' => return None,
            ']' => return Some(at),
            _ => {}
        }
    }
    None
}

fn unescape(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => out.extend(chars.next()),
            _ => out.push(c),
        }
    }
    out
}

/// Whether a path leaves the document's own files: absolute, or with a scheme.
fn is_outside_path(path: &str) -> bool {
    path.starts_with('/')
        || path.starts_with("//")
        || path.split_once(':').is_some_and(|(scheme, _)| {
            !scheme.is_empty()
                && scheme
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c))
        })
}

/// The line a media block is written as: an image for a picture, a link for a sound or a film.
#[must_use]
pub fn media_line(kind: MediaKind, text: &str, path: &str) -> String {
    let text: String = text
        .chars()
        .filter(|c| !matches!(c, '\n' | '\r'))
        .flat_map(|c| {
            if matches!(c, '[' | ']' | '\\') {
                vec!['\\', c]
            } else {
                vec![c]
            }
        })
        .collect();
    let bang = if kind == MediaKind::Image { "!" } else { "" };
    format!("{bang}[{text}]({})", target_of(path))
}

/// What an AI tool reads in place of a media line: the picture's alt text or the caption, in brackets.
#[must_use]
pub(crate) fn media_stand_in(line: &MediaLine) -> String {
    let word = match line.kind {
        MediaKind::Image => "imagen",
        MediaKind::Audio => "audio",
        MediaKind::Video => "vídeo",
    };
    if line.text.is_empty() {
        format!("[{word}]")
    } else {
        format!("[{word}: {}]", line.text)
    }
}

/// A document's text with each media line standing in as a word between brackets («[imagen: Nora en
/// la ventana]»), for what reads the prose and has no use for a file name.
#[must_use]
pub fn with_media_stand_ins(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for row in text.split_inclusive('\n') {
        let body = row.trim_end_matches(['\r', '\n']);
        match parse_media_line(body) {
            Some(line) => {
                out.push_str(&media_stand_in(&line));
                out.push_str(&row[body.len()..]);
            }
            None => out.push_str(&inline_stand_ins(row)),
        }
    }
    out
}

/// A document's text with the path of each media line rewritten by `rebase` (which answers the new path, or none to leave the line), every
/// other byte of it kept: the lines of a file that moves keep leading to the files they showed.
#[must_use]
pub fn with_media_paths_rewritten(text: &str, rebase: impl Fn(&str) -> Option<String>) -> String {
    let mut out = String::with_capacity(text.len());
    for row in text.split_inclusive('\n') {
        let body = row.trim_end_matches(['\r', '\n']);
        let changed = parse_media_line(body)
            .and_then(|line| Some((body.rfind(&line.path)?, rebase(&line.path)?, line.path)));
        match changed {
            Some((at, new, old)) => {
                let bracketed = body[..at].ends_with('<');
                out.push_str(&body[..at]);
                out.push_str(&if bracketed { new } else { target_of(&new) });
                out.push_str(&row[at + old.len()..]);
            }
            None => out.push_str(row),
        }
    }
    out
}

/// A text whose links to the files of the folder `old` lead to the folder `new`, every other byte kept: what a part's prose needs when
/// its folder of files takes another name.
#[must_use]
pub fn with_folder_renamed(text: &str, old: &str, new: &str) -> String {
    ["](", "](<"].iter().fold(text.to_owned(), |text, open| {
        text.replace(&format!("{open}{old}/"), &format!("{open}{new}/"))
    })
}

/// A line with each link to a picture, sound or film inside it (in a list item, a quote, a sentence) standing in as a word between
/// brackets: a path to a media file never goes where only the words are wanted.
fn inline_stand_ins(row: &str) -> String {
    if !row.contains("](") {
        return row.to_owned();
    }
    let mut out = String::with_capacity(row.len());
    let mut at = 0;
    while at < row.len() {
        let rest = &row[at..];
        let Some(open) = rest.find('[') else {
            break;
        };
        let start = at + open;
        let bang = start > at && row.as_bytes()[start - 1] == b'!';
        match link_at(&row[start..]) {
            Some((line, length)) => {
                out.push_str(&row[at..if bang { start - 1 } else { start }]);
                out.push_str(&media_stand_in(&line));
                at = start + length;
            }
            None => {
                out.push_str(&row[at..=start]);
                at = start + 1;
            }
        }
    }
    out.push_str(&row[at..]);
    out
}

/// The media link that begins `rest` (at its `[`), and how many bytes it takes.
fn link_at(rest: &str) -> Option<(MediaLine, usize)> {
    let inner = rest.strip_prefix('[')?;
    let close = closing_bracket(inner)?;
    let after = &inner[close + 1..];
    let target_text = after.strip_prefix('(')?;
    let end = if let Some(angled) = target_text.strip_prefix('<') {
        angled.find(">)")? + 3
    } else {
        target_text.find(')')? + 1
    };
    let target = &target_text[..end - 1];
    let path = link_path(target)?;
    let kind = media_kind(path)?;
    let length = 1 + close + 1 + 1 + end;
    Some((
        MediaLine {
            kind,
            text: unescape(&inner[..close]),
            path: path.to_owned(),
        },
        length,
    ))
}

/// A line of a header that names a media file as its value, whatever the field: its path must not reach a model.
#[must_use]
pub fn names_a_media_file(line: &str) -> bool {
    let value = line
        .trim()
        .trim_start_matches("- ")
        .rsplit_once(':')
        .map_or(line.trim().trim_start_matches("- "), |(_, value)| value)
        .trim()
        .trim_matches(['"', '\'']);
    link_path(value).is_some_and(|path| media_kind(path).is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn any_file_but_markdown_may_be_attached_within_the_same_limits() {
        assert_eq!(check_attachment("plano.PDF", 10), Ok(()));
        assert_eq!(check_attachment("cuentas.numbers", MAX_MEDIA_BYTES), Ok(()));
        assert_eq!(check_attachment("notas.md", 10), Err(Refusal::Unsupported));
        assert_eq!(check_attachment("vacio.pdf", 0), Err(Refusal::Unsupported));
        assert_eq!(
            check_attachment("grande.zip", MAX_MEDIA_BYTES + 1),
            Err(Refusal::TooBig)
        );
        assert_eq!(
            check_attachment("sin-extension", 10),
            Err(Refusal::Nameless)
        );
        for disguised in [
            "notas.md ",
            "notas.m-d",
            "notas.md\u{200b}",
            "notas.Mark-Down",
        ] {
            assert_eq!(
                check_attachment(disguised, 10),
                Err(Refusal::Unsupported),
                "{disguised:?}"
            );
        }
        assert_eq!(
            check_attachment("notas.\u{200b}", 10),
            Err(Refusal::Nameless)
        );
    }

    #[test]
    fn media_lines_follow_their_folder_and_nothing_else_changes() {
        let text = "Texto con a.assets/x.png\r\n![Un retrato](a.assets/x.png)\r\n[Voz](a.assets/v.m4a)\nUna [línea](a.assets/x.png) con más\n";
        let moved =
            with_media_paths_rewritten(text, |path| Some(path.replace("a.assets", "b.assets")));
        assert_eq!(
            moved,
            "Texto con a.assets/x.png\r\n![Un retrato](b.assets/x.png)\r\n[Voz](b.assets/v.m4a)\nUna [línea](a.assets/x.png) con más\n"
        );
        let farther = with_media_paths_rewritten(
            "![Iris](<a b.assets/x.png>)\n![](a.assets/x.png)\n",
            |path| Some(format!("../El faro (borrador)/{path}")),
        );
        assert_eq!(
            farther,
            "![Iris](<../El faro (borrador)/a b.assets/x.png>)\n![](<../El faro (borrador)/a.assets/x.png>)\n"
        );
    }

    #[test]
    fn the_links_to_a_folder_follow_its_new_name() {
        let text = "![A](part-2.assets/a.png)\n![B](<part-2.assets/b c.png>)\n\nMira [el plano](part-2.assets/p.pdf), no part-2.assets/x.\n";
        assert_eq!(
            with_folder_renamed(text, "part-2.assets", "part-3.assets"),
            "![A](part-3.assets/a.png)\n![B](<part-3.assets/b c.png>)\n\nMira [el plano](part-3.assets/p.pdf), no part-2.assets/x.\n"
        );
    }

    #[test]
    fn a_link_to_a_file_inside_a_line_stands_in_as_a_word() {
        let text = "- ![Faro](e.assets/f.jpg)\n> mira ![](e.assets/g.png) y [pista](a b.m4a) o [sitio](https://x.es/a.png) y [nota](n.md)\n";
        assert_eq!(
            with_media_stand_ins(text),
            "- [imagen: Faro]\n> mira [imagen] y [pista](a b.m4a) o [sitio](https://x.es/a.png) y [nota](n.md)\n"
        );
        assert_eq!(
            with_media_stand_ins("oye [la pista](e.assets/p.m4a), vale\n"),
            "oye [audio: la pista], vale\n"
        );
        assert!(names_a_media_file("x-other: pics/a.png"));
        assert!(names_a_media_file("  - \"nora.assets/p.JPG\""));
        assert!(!names_a_media_file("title: Nora"));
        assert!(!names_a_media_file("x-site: https://a.es/p.png"));
    }

    #[test]
    fn kinds_follow_the_extension_in_any_case() {
        assert_eq!(media_kind("a.assets/Portrait.JPG"), Some(MediaKind::Image));
        assert_eq!(media_kind("voice.m4a"), Some(MediaKind::Audio));
        assert_eq!(media_kind("walk.mov"), Some(MediaKind::Video));
        assert_eq!(media_kind("notes.md"), None);
        assert_eq!(media_kind("photo.heic"), None);
        assert_eq!(media_kind(".png"), None);
        assert_eq!(media_kind("noextension"), None);
    }

    #[test]
    fn imports_are_checked_for_format_and_size() {
        assert_eq!(check_import("a.png", 10), Ok(MediaKind::Image));
        assert_eq!(check_import("a.heic", 10), Err(Refusal::Heic));
        assert_eq!(check_import("a.HEIF", 10), Err(Refusal::Heic));
        assert_eq!(check_import("a.pdf", 10), Err(Refusal::Unsupported));
        assert_eq!(
            check_import("a.png", MAX_MEDIA_BYTES + 1),
            Err(Refusal::TooBig)
        );
        assert_eq!(check_import("a.png", MAX_MEDIA_BYTES), Ok(MediaKind::Image));
        assert_eq!(check_import("a.png", 0), Err(Refusal::Unsupported));
        assert_eq!(check_import("noextension", 10), Err(Refusal::Nameless));
    }

    #[test]
    fn names_are_made_safe_and_keep_their_extension() {
        let safe = |name| safe_name(name);
        assert_eq!(
            safe("Retrato de Nora (1).JPG"),
            Some(("retrato-de-nora-1".into(), "jpg".into()))
        );
        assert_eq!(
            safe("Canción ñandú.mp3"),
            Some(("cancion-nandu".into(), "mp3".into()))
        );
        assert_eq!(
            safe("../../etc/passwd.png"),
            Some(("passwd".into(), "png".into()))
        );
        assert_eq!(
            safe("C:\\fotos\\a b.png"),
            Some(("a-b".into(), "png".into()))
        );
        assert_eq!(safe("日本.png"), Some(("media".into(), "png".into())));
        assert_eq!(safe("noextension"), None);
    }

    #[test]
    fn collisions_count_up_from_two() {
        assert_eq!(numbered_name("a", "png", 1), "a.png");
        assert_eq!(numbered_name("a", "png", 2), "a-2.png");
        assert_eq!(numbered_name("a", "png", 3), "a-3.png");
    }

    #[test]
    fn a_file_keeps_its_media_in_a_sibling_folder() {
        assert_eq!(
            assets_folder("nora-vance.md").as_deref(),
            Some("nora-vance.assets")
        );
        assert_eq!(
            assets_folder("roots/characters/nora-vance.md").as_deref(),
            Some("roots/characters/nora-vance.assets")
        );
        assert_eq!(assets_folder("a.txt"), None);
        assert_eq!(assets_folder("roots/.md"), None);
    }

    #[test]
    fn only_media_inside_visible_folders_may_be_shown() {
        assert!(is_showable("roots/characters/nora.assets/a.png"));
        assert!(!is_showable("/etc/a.png"));
        assert!(!is_showable("a/../b.png"));
        assert!(!is_showable(".vivarium/cache/a.png"));
        assert!(!is_showable("work/.git/a.png"));
        assert!(!is_showable("a//b.png"));
        assert!(!is_showable("notes.md"));
        assert!(!is_showable(""));
    }

    #[test]
    fn a_standalone_image_or_media_link_is_a_media_line() {
        let image = parse_media_line("![Nora en la ventana](nora-vance.assets/portrait.jpg)");
        assert_eq!(
            image,
            Some(MediaLine {
                kind: MediaKind::Image,
                text: "Nora en la ventana".into(),
                path: "nora-vance.assets/portrait.jpg".into()
            })
        );
        let sound = parse_media_line("[Su voz](a.assets/voz.m4a)\n");
        assert_eq!(sound.map(|line| line.kind), Some(MediaKind::Audio));
        assert_eq!(
            parse_media_line("![](a.assets/v.mp4)").map(|line| line.kind),
            Some(MediaKind::Video)
        );
    }

    #[test]
    fn what_is_not_only_a_media_line_stays_prose() {
        for source in [
            "Texto ![a](a.png) más",
            "[enlace](a.png)",
            "![a](https://x.org/a.png)",
            "![a](/etc/a.png)",
            "![a](a.png \"title\")",
            "![a](a.pdf)",
            "![a](a b.png)",
            "![a](a.png)\n![b](b.png)",
            "[a [b]](v.mp4)",
            "",
        ] {
            assert_eq!(parse_media_line(source), None, "{source:?}");
        }
    }

    #[test]
    fn a_media_line_is_written_so_that_it_reads_back() {
        for (kind, text, path) in [
            (
                MediaKind::Image,
                "Nora [de espaldas]",
                "a.assets/my pic.png",
            ),
            (
                MediaKind::Audio,
                "Cómo suena cuando miente",
                "a.assets/v.m4a",
            ),
            (MediaKind::Image, "", "a.assets/x.webp"),
            (
                MediaKind::Image,
                "Iris",
                "El faro (borrador).assets/iris.png",
            ),
            (MediaKind::Image, "", "borrador(2).assets/iris.png"),
            (MediaKind::Audio, "", "l'estate.assets/v.m4a"),
        ] {
            let written = media_line(kind, text, path);
            let read = parse_media_line(&written);
            assert_eq!(
                read,
                Some(MediaLine {
                    kind,
                    text: text.into(),
                    path: path.into()
                }),
                "{written}"
            );
        }
    }

    #[test]
    fn media_lines_stand_in_for_themselves_in_text() {
        let text = "Antes.\n\n![Nora en la ventana](a.assets/p.jpg)\n\n[Su voz](a.assets/v.m4a)\n\n[Rodaje](a.assets/r.mov)\n![](a.assets/q.png)\n";
        assert_eq!(
            with_media_stand_ins(text),
            "Antes.\n\n[imagen: Nora en la ventana]\n\n[audio: Su voz]\n\n[vídeo: Rodaje]\n[imagen]\n"
        );
    }

    /// E107, E108: a header image takes five formats, HEIC among them, which a document's own pictures still refuse.
    #[test]
    fn a_header_image_takes_its_own_formats() {
        for name in [
            "a.JPG", "a.jpeg", "a.png", "a.gif", "a.webp", "a.heic", "a.HEIF",
        ] {
            assert_eq!(check_header_image(name, 10), Ok(()), "{name}");
            assert!(is_showable(&format!("part.assets/{name}")), "{name}");
        }
        for name in ["a.svg", "a.avif", "a.mp3", "a.pdf", "a.txt"] {
            assert_eq!(
                check_header_image(name, 10),
                Err(Refusal::Unsupported),
                "{name}"
            );
        }
        assert!(shows_as_header("a.svg") && shows_as_header("a.avif"));
        assert_eq!(check_header_image("a.png", 0), Err(Refusal::Unsupported));
        assert_eq!(
            check_header_image("a.png", MAX_MEDIA_BYTES + 1),
            Err(Refusal::TooBig)
        );
        assert_eq!(media_kind("a.heic"), None);
        assert_eq!(mime_type("a.heic"), "image/heic");
    }
}

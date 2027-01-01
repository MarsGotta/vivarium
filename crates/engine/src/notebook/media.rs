//! The pictures, sounds and films of an entry's body, kept apart from its prose and put back where they stood.

use super::EntryMedia;
use crate::text::payload::MediaBlockKind;

/// An entry's body taken apart: the blocks of its text, and the media lines with the number of blocks before each and their own bytes.
pub(super) struct Body {
    pub(super) prose: Vec<String>,
    media: Vec<(usize, vivarium_core::MediaLine, String)>,
    /// Every block of the body in its order (a prose block or a media line, as its bytes), with the bytes between it and the next.
    blocks: Vec<(String, String)>,
}

pub(super) fn take_apart(body: &str) -> Body {
    let document = vivarium_core::Document::parse(body.to_owned());
    let mut taken = Body {
        prose: Vec::new(),
        media: Vec::new(),
        blocks: Vec::new(),
    };
    let source = document.source();
    let mut gaps = document
        .blocks()
        .iter()
        .map(|block| document.start_of(block))
        .skip(1)
        .collect::<Vec<_>>();
    gaps.push(source.len());
    for (block, next) in document.blocks().iter().zip(gaps) {
        let text = document.text_of(block).to_owned();
        let end = document.start_of(block) + text.len();
        taken.blocks.push((
            text.clone(),
            source.get(end..next).unwrap_or("\n\n").to_owned(),
        ));
        match document.media_of(block) {
            Some(line) => taken.media.push((taken.prose.len(), line, text)),
            None => taken.prose.push(text),
        }
    }
    taken
}

fn kind_of(kind: vivarium_core::MediaKind) -> MediaBlockKind {
    match kind {
        vivarium_core::MediaKind::Image => MediaBlockKind::Image,
        vivarium_core::MediaKind::Audio => MediaBlockKind::Audio,
        vivarium_core::MediaKind::Video => MediaBlockKind::Video,
    }
}

fn core_kind(kind: MediaBlockKind) -> vivarium_core::MediaKind {
    match kind {
        MediaBlockKind::Image => vivarium_core::MediaKind::Image,
        MediaBlockKind::Audio => vivarium_core::MediaKind::Audio,
        MediaBlockKind::Video => vivarium_core::MediaKind::Video,
    }
}

/// The media of an entry's body, as the interface lists them.
pub(super) fn media_in(body: &str) -> Vec<EntryMedia> {
    take_apart(body)
        .media
        .into_iter()
        .map(|(after, line, _)| EntryMedia {
            file_kind: kind_of(line.kind),
            text: line.text,
            path: line.path,
            after: u32::try_from(after).unwrap_or(u32::MAX),
        })
        .collect()
}

/// The body the entry has once the author's text and media are put together: each media line stands after as many blocks of the text as it
/// says, a line that is as it was keeps its bytes, and a body that says what it said is left as it is.
pub(super) fn body_with(
    body: &str,
    text: Option<&str>,
    media: Option<&[EntryMedia]>,
) -> Option<String> {
    let before = take_apart(body);
    let prose: Vec<String> = match text {
        Some(text) => {
            let document = vivarium_core::Document::parse(text.to_owned());
            document
                .blocks()
                .iter()
                .map(|block| document.text_of(block).to_owned())
                .collect()
        }
        None => before.prose.clone(),
    };
    let wanted = wanted_media(body, &before.prose, &prose, media);
    if prose == before.prose && wanted == media_in(body) {
        return None;
    }
    let mut spare = before.media;
    let mut lines: Vec<(usize, String)> = Vec::new();
    for item in &wanted {
        let kind = core_kind(item.file_kind);
        let at = spare.iter().position(|(_, line, _)| {
            line.kind == kind && line.text == item.text && line.path == item.path
        });
        let raw = match at {
            Some(at) => spare.remove(at).2,
            None => vivarium_core::media_line(kind, &item.text, &item.path),
        };
        lines.push((item.after as usize, raw));
    }
    let mut blocks: Vec<String> = Vec::new();
    for (index, block) in prose.iter().enumerate() {
        blocks.extend(
            lines
                .iter()
                .filter(|(after, _)| *after == index)
                .map(|(_, raw)| raw.clone()),
        );
        blocks.push(block.clone());
    }
    blocks.extend(
        lines
            .iter()
            .filter(|(after, _)| *after >= prose.len())
            .map(|(_, raw)| raw.clone()),
    );
    Some(join_keeping_gaps(&blocks, &before.blocks))
}

/// The media lines the body is to have: the ones given, or, when only the text changed, each line beside the prose it stood beside,
/// wherever that is now.
fn wanted_media(
    body: &str,
    old: &[String],
    new: &[String],
    media: Option<&[EntryMedia]>,
) -> Vec<EntryMedia> {
    media.map_or_else(
        || {
            let mut kept = media_in(body);
            for item in &mut kept {
                item.after =
                    u32::try_from(follow(old, new, item.after as usize)).unwrap_or(u32::MAX);
            }
            kept
        },
        <[EntryMedia]>::to_vec,
    )
}

/// Where a media line that stood after `after` blocks of the old prose stands among the new prose: after the block it followed when that
/// block is still there, before the block that followed it when that one is, and otherwise where the number said, as far as the text goes.
fn follow(old: &[String], new: &[String], after: usize) -> usize {
    let paired = pair_up(old, new);
    if let Some(index) = after
        .checked_sub(1)
        .and_then(|before| paired.get(before))
        .copied()
        .flatten()
    {
        return index + 1;
    }
    if let Some(index) = paired.get(after).copied().flatten() {
        return index;
    }
    after.min(new.len())
}

/// For each block of `old`, the place of the same block in `new`, found in order (the longest run both share).
fn pair_up(old: &[String], new: &[String]) -> Vec<Option<usize>> {
    let (rows, columns) = (old.len(), new.len());
    let mut length = vec![vec![0_usize; columns + 1]; rows + 1];
    for row in (0..rows).rev() {
        for column in (0..columns).rev() {
            length[row][column] = if old[row] == new[column] {
                length[row + 1][column + 1] + 1
            } else {
                length[row + 1][column].max(length[row][column + 1])
            };
        }
    }
    let mut paired = vec![None; rows];
    let (mut row, mut column) = (0, 0);
    while row < rows && column < columns {
        if old[row] == new[column] {
            paired[row] = Some(column);
            row += 1;
            column += 1;
        } else if length[row + 1][column] >= length[row][column + 1] {
            row += 1;
        } else {
            column += 1;
        }
    }
    paired
}

/// The blocks one after the other: two that were neighbours in the old body keep the bytes that were between them, any other pair gets one
/// blank line.
fn join_keeping_gaps(blocks: &[String], before: &[(String, String)]) -> String {
    let old: Vec<String> = before.iter().map(|(text, _)| text.clone()).collect();
    let paired = pair_up(blocks, &old);
    let mut out = String::new();
    for (index, block) in blocks.iter().enumerate() {
        out.push_str(block);
        if index + 1 >= blocks.len() {
            break;
        }
        let gap = match (paired[index], paired[index + 1]) {
            (Some(here), Some(there)) if there == here + 1 => before[here].1.as_str(),
            _ => "\n\n",
        };
        out.push_str(gap);
    }
    out
}

#[cfg(test)]
mod media_tests {
    use super::*;
    use crate::text::payload::MediaBlockKind;

    const BODY: &str = "Uno.\n\n![Faro](e.assets/f.jpg)\n\nDos.\n\n\n\nTres.\n";

    fn image(text: &str, path: &str, after: u32) -> EntryMedia {
        EntryMedia {
            file_kind: MediaBlockKind::Image,
            text: text.to_owned(),
            path: path.to_owned(),
            after,
        }
    }

    #[test]
    fn the_text_holds_the_prose_only_and_the_media_know_where_they_stand() {
        let taken = take_apart(BODY);
        assert_eq!(taken.prose, ["Uno.", "Dos.", "Tres."]);
        assert_eq!(media_in(BODY), [image("Faro", "e.assets/f.jpg", 1)]);
    }

    #[test]
    fn what_says_what_it_said_is_left_as_it_is() {
        let text = "Uno.\n\nDos.\n\nTres.";
        assert_eq!(body_with(BODY, Some(text), Some(&media_in(BODY))), None);
        assert_eq!(body_with(BODY, None, None), None);
    }

    #[test]
    fn a_new_description_changes_only_its_line_and_keeps_its_place() {
        let media = [image("Faro de noche", "e.assets/f.jpg", 1)];
        assert_eq!(
            body_with(BODY, None, Some(&media)).as_deref(),
            Some("Uno.\n\n![Faro de noche](e.assets/f.jpg)\n\nDos.\n\n\n\nTres.")
        );
    }

    #[test]
    fn a_media_line_added_or_taken_away_leaves_the_prose_as_it_was() {
        let added = [
            image("Faro", "e.assets/f.jpg", 1),
            image("", "e.assets/g.png", 3),
        ];
        assert_eq!(
            body_with(BODY, None, Some(&added)).as_deref(),
            Some("Uno.\n\n![Faro](e.assets/f.jpg)\n\nDos.\n\n\n\nTres.\n\n![](e.assets/g.png)")
        );
        assert_eq!(
            body_with(BODY, None, Some(&[])).as_deref(),
            Some("Uno.\n\nDos.\n\n\n\nTres.")
        );
    }

    #[test]
    fn a_paragraph_added_above_leaves_the_picture_beside_its_prose() {
        // The picture stood after "Uno.": it still does, with the new paragraph before both.
        assert_eq!(
            body_with(BODY, Some("Cero.\n\nUno.\n\nDos.\n\nTres."), None).as_deref(),
            Some("Cero.\n\nUno.\n\n![Faro](e.assets/f.jpg)\n\nDos.\n\n\n\nTres.")
        );
    }

    #[test]
    fn new_text_keeps_the_media_between_the_same_blocks() {
        assert_eq!(
            body_with(BODY, Some("Uno.\n\nDos cambiada.\n\nTres."), None).as_deref(),
            Some("Uno.\n\n![Faro](e.assets/f.jpg)\n\nDos cambiada.\n\nTres.")
        );
    }
}

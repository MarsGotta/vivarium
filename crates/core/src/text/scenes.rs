//! Scenes inside a part: the scene break the kit gives, an id comment that keeps a scene's identity,
//! and the author's data about the scene (when, where, who is there, what kind it is).
//!
//! # The marker
//!
//! A scene is the stretch of prose between two scene breaks: a row of asterisks, or any thematic row
//! that carries a scene's marker. A row of dashes alone only divides the text. The identity of a scene
//! lives in the file as an HTML comment that no Markdown reader shows, written on the line right
//! after the scene break, so the pair travels as one read-only block:
//!
//! ```text
//! * * *
//! <!-- scene: k7x2q9f1
//! when: 2026-11-15 20:30
//! place: El puerto
//! present: Iris, Theo
//! kind: conversation
//! -->
//! ```
//!
//! The first scene of a part has no break before it, so its marker is a block of its own at the top of
//! the body. A scene whose break has no marker (a part written before scenes) is still a scene; it has
//! no id until something refers to it. The comment holds `key: value` lines; a key this version does
//! not know is kept as it was written.
//!
//! The editor already keeps a block it cannot model byte for byte, so the markers travel through every
//! edit unchanged. Everything here is plain functions over text: the functions that change a file give
//! back the new text and touch nothing else.

use std::collections::HashSet;
use std::fmt;
use std::ops::Range;

use crate::text::document::{Block, BlockKind, Document};
use crate::text::private::inside_comments;
use crate::text::scene_marker::{
    SceneMeta, is_break_with_marker, is_marker_alone, marker_comment, read_marker,
};

/// One scene of a part.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scene {
    /// Its place in the part, from 0.
    pub index: usize,
    /// Its identity, when it has been given one.
    pub id: Option<String>,
    /// What the author said about it.
    pub meta: SceneMeta,
    /// The identifier of the block that is the break opening it; none for the first scene.
    pub break_block: Option<String>,
    /// The identifier of the block that holds its marker when the marker is a block of its own (the
    /// first scene's), when it has one.
    pub marker_block: Option<String>,
    /// The identifier of the first block of its prose, when it has any.
    pub first_block: Option<String>,
    /// The identifier of the last block of its prose, when it has any.
    pub last_block: Option<String>,
    /// The bytes of the file it covers, from its break to the next scene's break.
    pub region: Range<usize>,
    /// The bytes of its prose, without the break and the marker; empty when it has none.
    pub text: Range<usize>,
    marker: Option<MarkerAt>,
    /// The index of the block that is its break.
    break_at: Option<usize>,
    /// The indexes of the blocks that are its prose.
    content: Range<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct MarkerAt {
    /// The comment's bytes in the file.
    comment: Range<usize>,
    /// The index of the block that holds it and whether the block is only the marker.
    block: usize,
    alone: bool,
}

/// Why a change to the scenes was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SceneError {
    /// No scene or block has that identifier.
    Unknown(String),
    /// The change would leave a scene without prose, join nothing, or need a scene's marker inside a comment of
    /// the author's.
    Empty,
}

impl fmt::Display for SceneError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unknown(what) => write!(f, "there is no scene or block {what}"),
            Self::Empty => f.write_str("no scene can be started, joined or described there"),
        }
    }
}

impl std::error::Error for SceneError {}

// ── Reading the scenes of a document ────────────────────────────────────────────────────────────

/// What a block's text is as far as scene markers go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MarkerBlock {
    /// Neither.
    No,
    /// A marker alone.
    Alone,
    /// A scene break with its marker on the next line.
    WithBreak,
}

pub(crate) fn marker_block(kind: BlockKind, text: &str) -> MarkerBlock {
    match kind {
        BlockKind::Fixed { rule: true }
            if is_break_with_marker(&text.lines().collect::<Vec<_>>()) =>
        {
            MarkerBlock::WithBreak
        }
        BlockKind::Fixed { rule: false } if is_marker_alone(text) => MarkerBlock::Alone,
        _ => MarkerBlock::No,
    }
}

/// How a break between scenes reads wherever the text goes, whatever row the file has for it.
pub(crate) const STARS: &str = "***";

/// Whether a thematic row is asterisks, which is a change of scene; one of dashes only divides the text.
pub(crate) fn is_starred(row: &str) -> bool {
    row.trim_start().starts_with('*')
}

impl Document {
    /// Whether a block is a row that opens a scene: it is asterisks, or a scene's marker stands at it.
    pub(crate) fn opens_scene(&self, block: &Block) -> bool {
        // Only a row is looked for among the blocks: of a long part, nearly none is one.
        block.kind == (BlockKind::Fixed { rule: true })
            && self
                .blocks()
                .iter()
                .position(|found| found.id == block.id)
                .is_some_and(|at| self.opens_scene_at(at))
    }

    pub(crate) fn opens_scene_at(&self, at: usize) -> bool {
        self.blocks().get(at).is_some_and(|block| {
            block.kind == BlockKind::Fixed { rule: true }
                && (is_starred(self.text_of(block)) || self.is_marked_row(at))
        })
    }

    /// Whether the row at `at` has a scene's marker, on its own next line or in the block after it.
    fn is_marked_row(&self, at: usize) -> bool {
        self.marker_at(at, MarkerBlock::WithBreak).is_some()
            || self.marker_at(at + 1, MarkerBlock::Alone).is_some()
    }

    /// Whether a marker may be written at a byte of the file. A marker is a comment: inside one of the author's
    /// it would close it, and what she hid would go out.
    fn takes_markers(&self) -> impl Fn(usize) -> bool + '_ {
        let inside = inside_comments(self.body());
        move |at| !inside(at.saturating_sub(self.body_start))
    }
}

impl Scene {
    /// The index of the scene a block of the part is in, among the part's `scenes`. A block before
    /// the first break is in the first scene.
    #[must_use]
    pub fn containing(scenes: &[Scene], block: usize) -> usize {
        scenes
            .iter()
            .rposition(|scene| scene.break_at.unwrap_or(0) <= block)
            .unwrap_or(0)
    }

    /// The index of the first block of its prose, when it has any.
    #[must_use]
    pub fn first_prose_block(&self) -> Option<usize> {
        (!self.content.is_empty()).then_some(self.content.start)
    }
}

/// What opens a scene while it is being read.
struct Opening {
    break_at: Option<usize>,
    marker: Option<MarkerAt>,
}

impl Document {
    /// The scenes of the part, in order. A part with no scene break is one scene.
    #[must_use]
    pub fn scenes(&self) -> Vec<Scene> {
        let blocks = self.blocks();
        let mut out: Vec<Scene> = Vec::new();
        let mut open = Opening {
            break_at: None,
            marker: None,
        };
        let mut first = 0;
        if let Some(marker) = self.marker_at(0, MarkerBlock::Alone) {
            open.marker = Some(marker);
            first = 1;
        }
        let mut content_from = first;
        let mut opened = self.body_start;
        for (i, block) in blocks.iter().enumerate().skip(first) {
            if i < content_from || !self.opens_scene_at(i) {
                continue;
            }
            out.push(self.close_scene(out.len(), open, content_from..i, opened..block.span.start));
            open = Opening {
                break_at: Some(i),
                marker: self.marker_at(i, MarkerBlock::WithBreak),
            };
            content_from = i + 1;
            if open.marker.is_none()
                && let Some(own) = self.marker_at(i + 1, MarkerBlock::Alone)
            {
                open.marker = Some(own);
                content_from = i + 2;
            }
            opened = block.span.start;
        }
        let end = self.source().len();
        out.push(self.close_scene(
            out.len(),
            open,
            content_from.min(blocks.len())..blocks.len(),
            opened..end,
        ));
        out
    }

    fn marker_at(&self, at: usize, wanted: MarkerBlock) -> Option<MarkerAt> {
        let block = self.blocks().get(at)?;
        let text = self.text_of(block);
        if marker_block(block.kind, text) != wanted {
            return None;
        }
        let found = read_marker(text)?;
        Some(MarkerAt {
            comment: block.span.start + found.at.start..block.span.start + found.at.end,
            block: at,
            alone: wanted == MarkerBlock::Alone,
        })
    }

    fn close_scene(
        &self,
        index: usize,
        open: Opening,
        content: Range<usize>,
        region: Range<usize>,
    ) -> Scene {
        let blocks = self.blocks();
        let read = open
            .marker
            .as_ref()
            .and_then(|marker| read_marker(&self.source()[marker.comment.clone()]));
        let text = if content.is_empty() {
            region.end..region.end
        } else {
            blocks[content.start].span.start..blocks[content.end - 1].span.end
        };
        let id_of = |at: usize| blocks[at].id.clone();
        Scene {
            index,
            id: read.as_ref().map(|found| found.id.clone()),
            meta: read.map(|found| found.meta).unwrap_or_default(),
            break_block: open.break_at.map(id_of),
            marker_block: open
                .marker
                .as_ref()
                .filter(|marker| marker.alone)
                .map(|marker| id_of(marker.block)),
            first_block: (!content.is_empty()).then(|| id_of(content.start)),
            last_block: (!content.is_empty()).then(|| id_of(content.end - 1)),
            region,
            text,
            marker: open.marker,
            break_at: open.break_at,
            content,
        }
    }

    /// The index of the scene a byte of the file is in.
    #[must_use]
    pub fn scene_at(&self, offset: usize) -> Option<usize> {
        let scenes = self.scenes();
        scenes
            .iter()
            .position(|scene| scene.region.contains(&offset))
            .or_else(|| scenes.len().checked_sub(1))
    }

    /// The prose of a scene, as the file has it, without its break and its marker.
    #[must_use]
    pub fn scene_text(&self, scene: &Scene) -> &str {
        &self.source()[scene.text.clone()]
    }

    /// The text of the whole file without any scene marker, so that what is published or exported
    /// carries none. A break keeps its own line.
    #[must_use]
    pub fn without_scene_markers(&self) -> String {
        let source = self.source();
        let mut out = String::new();
        let mut at = 0;
        for scene in self.scenes() {
            let Some(marker) = scene.marker else { continue };
            let block = &self.blocks()[marker.block];
            let (from, to) = if marker.alone {
                let next = self.blocks().get(marker.block + 1);
                (
                    block.span.start,
                    next.map_or(source.len(), |next| next.span.start),
                )
            } else {
                let row_end = source[block.span.start..]
                    .find(['\r', '\n'])
                    .map_or(block.span.end, |n| block.span.start + n);
                (row_end, block.span.end)
            };
            out.push_str(&source[at..from]);
            at = to;
        }
        out.push_str(&source[at..]);
        out
    }

    fn known_ids(&self) -> HashSet<String> {
        self.scenes()
            .into_iter()
            .filter_map(|scene| scene.id)
            .collect()
    }

    /// The text of the file with an id given to every scene that has none: the first scene gets a
    /// marker of its own at the top of the body, and each later one gets it on the line after its
    /// break, unless that is inside a comment. `None` when there is none to write. Nothing but the markers
    /// is added.
    pub fn with_scene_ids(&self, mint: &mut dyn FnMut() -> String) -> Option<String> {
        let mut known = self.known_ids();
        let mut next = || loop {
            let id = mint();
            if known.insert(id.clone()) {
                return id;
            }
        };
        let edits = self.id_edits(&mut next);
        (!edits.is_empty()).then(|| apply_insertions(self.source(), edits))
    }

    fn id_edits(&self, mint: &mut dyn FnMut() -> String) -> Vec<(usize, String)> {
        let eol = self.eol();
        let takes = self.takes_markers();
        let mut edits = Vec::new();
        for scene in self.scenes() {
            let row_end = scene.break_at.map(|at| self.blocks()[at].span.end);
            if scene.marker.is_some() || row_end.is_some_and(|end| !takes(end)) {
                continue;
            }
            let comment = marker_comment(&mint(), &SceneMeta::default(), eol);
            match scene.break_at {
                Some(at) => edits.push((self.blocks()[at].span.end, format!("{eol}{comment}"))),
                None => {
                    let at = self
                        .blocks()
                        .first()
                        .map_or(self.source().len(), |b| b.span.start);
                    let after = if self.blocks().is_empty() {
                        eol.to_owned()
                    } else {
                        format!("{eol}{eol}")
                    };
                    edits.push((at, format!("{comment}{after}")));
                }
            }
        }
        edits
    }

    /// The text with a marker on the line after every thematic row that has none, dashes included, for a
    /// part brought in from the author's own folder: the first scene is left as the author wrote it, and
    /// so is every other byte. A row with no more than other rows after it opens no scene and stays as it is,
    /// as does one inside a comment. `None` when no row is to be marked.
    pub fn with_break_markers(&self, mint: &mut dyn FnMut() -> String) -> Option<String> {
        let mut known = self.known_ids();
        let eol = self.eol();
        let takes = self.takes_markers();
        let row = BlockKind::Fixed { rule: true };
        let last_words = self.blocks().iter().rposition(|block| block.kind != row);
        let edits: Vec<(usize, String)> = (0..last_words.unwrap_or(0))
            .filter(|&at| self.blocks()[at].kind == row)
            .filter(|&at| !self.is_marked_row(at) && takes(self.blocks()[at].span.end))
            .map(|at| {
                let id = loop {
                    let id = mint();
                    if known.insert(id.clone()) {
                        break id;
                    }
                };
                let comment = marker_comment(&id, &SceneMeta::default(), eol);
                (self.blocks()[at].span.end, format!("{eol}{comment}"))
            })
            .collect();
        (!edits.is_empty()).then(|| apply_insertions(self.source(), edits))
    }

    /// The text of the file with a new scene starting after the block `block`: a break (`rule`, the
    /// kit's scene break) and a marker for the new scene, and a marker for any scene that had none.
    /// Returns the text and the new scene's id.
    ///
    /// # Errors
    /// When the block is not in the part, or is a break or a marker (the new scene would be empty
    /// before the next one starts), or ends inside a comment (the new marker would close it).
    pub fn split_scene_after(
        &self,
        block: &str,
        rule: &str,
        mint: &mut dyn FnMut() -> String,
    ) -> Result<(String, String), SceneError> {
        let at = self
            .blocks()
            .iter()
            .position(|b| b.id == block)
            .ok_or_else(|| SceneError::Unknown(block.to_owned()))?;
        let found = &self.blocks()[at];
        if marker_block(found.kind, self.text_of(found)) != MarkerBlock::No
            || found.kind == (BlockKind::Fixed { rule: true })
            || !self.takes_markers()(found.span.end)
        {
            return Err(SceneError::Empty);
        }
        let mut known = self.known_ids();
        let mut next = || loop {
            let id = mint();
            if known.insert(id.clone()) {
                return id;
            }
        };
        let mut edits = self.id_edits(&mut next);
        let eol = self.eol();
        let id = next();
        let comment = marker_comment(&id, &SceneMeta::default(), eol);
        let gap = self.parting(self.text_of(found), &self.blank_line(), rule);
        edits.push((found.span.end, format!("{gap}{rule}{eol}{comment}")));
        Ok((apply_insertions(self.source(), edits), id))
    }

    /// The text of the file with scene `index` joined to the one before it: its break, with its own mark, and its
    /// marker go and its prose follows the earlier scene's. The earlier scene keeps its id and its data.
    ///
    /// # Errors
    /// When there is no such scene, or it is the first.
    pub fn join_scene(&self, index: usize) -> Result<String, SceneError> {
        let scenes = self.scenes();
        let scene = scenes
            .get(index)
            .filter(|_| index > 0)
            .ok_or_else(|| SceneError::Unknown(index.to_string()))?;
        let at = scene.break_at.ok_or(SceneError::Empty)?;
        let opener = scene
            .marker
            .as_ref()
            .filter(|m| m.alone)
            .map_or(at, |m| m.block);
        // The row's own mark, left behind, would keep back the first paragraph of the joined scene. Over a row
        // with its marker on the next line the mark is of what follows, and stays.
        let own = self
            .block_marks()
            .contains_key(self.blocks()[at].id.as_str());
        let mut gone = if own { self.marks_over(at) } else { Vec::new() };
        gone.extend(at..=opener);
        Ok(self.cut_out(&gone))
    }

    /// The text of the file with the data of scene `index` replaced, in its marker. `meta` is the
    /// complete data: the lines this version does not know stay unless `meta.extra` says otherwise.
    ///
    /// # Errors
    /// When there is no such scene, or it has no marker yet (see [`Document::with_scene_ids`]).
    pub fn with_scene_meta(&self, index: usize, meta: &SceneMeta) -> Result<String, SceneError> {
        let scenes = self.scenes();
        let scene = scenes
            .get(index)
            .ok_or_else(|| SceneError::Unknown(index.to_string()))?;
        let (Some(marker), Some(id)) = (&scene.marker, &scene.id) else {
            return Err(SceneError::Empty);
        };
        let mut source = self.source().to_owned();
        source.replace_range(
            marker.comment.clone(),
            &marker_comment(id, meta, self.eol()),
        );
        Ok(source)
    }
}

/// Inserts each text at its byte, all offsets as they are in `source`.
fn apply_insertions(source: &str, mut edits: Vec<(usize, String)>) -> String {
    edits.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
    let mut out = source.to_owned();
    for (at, text) in edits {
        out.insert_str(at, &text);
    }
    out
}

/// A part brought in from the author's folder with a marker after each of its scene breaks. The ids come
/// from the part's own text, so bringing the same folder in twice gives the same file.
#[must_use]
pub fn mark_breaks(body: &str, seed: &str) -> String {
    let mut count = 0_u64;
    let mut mint = || {
        count += 1;
        let hash = seed
            .bytes()
            .chain(count.to_le_bytes())
            .fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
                (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
            });
        format!("{:08x}", hash >> 32)
    };
    Document::parse(body.to_owned())
        .with_break_markers(&mut mint)
        .unwrap_or_else(|| body.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Said;
    use crate::text::document::Edit;

    const FRONT: &str = "---\ntype: Branch\n---\n\n";
    const MARKED: &str = "---\ntype: Branch\n---\n\n<!-- scene: aaa111 -->\n\nUno.\n\n* * *\n<!-- scene: bbb222\nwhen: 2026-11-15 20:30\nplace: El puerto\npresent: Iris, Theo\nkind: conversation\nmood: tensa\n-->\n\nDos.\n\nTres.\n";

    #[test]
    fn a_hand_written_line_without_a_key_survives_a_rewrite_of_the_marker() {
        let block = "<!-- scene: abc123\nwhen: ayer\nrecordar la llave\n-->";
        let again = read_marker(block)
            .map(|marker| marker_comment("abc123", &marker.meta, "\n"))
            .unwrap_or_default();
        assert!(again.contains("recordar la llave"), "{again}");
        assert!(again.contains("when: ayer"), "{again}");
    }

    fn ids() -> impl FnMut() -> String {
        let mut n = 0;
        move || {
            n += 1;
            format!("n{n:03}")
        }
    }

    #[test]
    fn a_part_without_a_break_is_one_scene_with_no_id() {
        let doc = Document::parse(format!("{FRONT}Uno.\n\nDos.\n"));
        let scenes = doc.scenes();
        assert_eq!(scenes.len(), 1);
        assert_eq!(scenes[0].id, None);
        assert_eq!(doc.scene_text(&scenes[0]), "Uno.\n\nDos.");
    }

    #[test]
    fn markers_give_ids_and_the_author_data_and_keep_what_they_do_not_know() {
        let doc = Document::parse(MARKED.to_owned());
        let scenes = doc.scenes();
        assert_eq!(scenes.len(), 2);
        assert_eq!(scenes[0].id.as_deref(), Some("aaa111"));
        assert_eq!(doc.scene_text(&scenes[0]), "Uno.");
        let second = &scenes[1];
        assert_eq!(second.id.as_deref(), Some("bbb222"));
        assert_eq!(doc.scene_text(second), "Dos.\n\nTres.");
        assert_eq!(second.meta.when.as_deref(), Some("2026-11-15 20:30"));
        assert_eq!(second.meta.place.as_deref(), Some("El puerto"));
        assert_eq!(second.meta.present, ["Iris", "Theo"]);
        assert_eq!(second.meta.kind.as_deref(), Some("conversation"));
        assert_eq!(second.meta.extra, [("mood".to_owned(), "tensa".to_owned())]);
    }

    #[test]
    fn a_break_with_its_marker_is_one_block_and_still_a_break() {
        let doc = Document::parse(MARKED.to_owned());
        let kinds: Vec<_> = doc.blocks().iter().map(|b| b.kind).collect();
        assert_eq!(
            kinds,
            [
                BlockKind::Fixed { rule: false },
                BlockKind::Paragraph,
                BlockKind::Fixed { rule: true },
                BlockKind::Paragraph,
                BlockKind::Paragraph
            ]
        );
    }

    #[test]
    fn the_editor_round_trip_keeps_every_byte_of_every_marker() {
        for source in [
            MARKED.to_owned(),
            MARKED.replace('\n', "\r\n"),
            format!("\u{feff}{MARKED}"),
        ] {
            let doc = Document::parse(source.clone());
            let edits: Vec<Edit> = doc.blocks().iter().map(|b| doc.unchanged_edit(b)).collect();
            assert_eq!(
                doc.compose(&edits).map(|d| d.source().to_owned()),
                Ok(source)
            );
        }
    }

    #[test]
    fn a_marker_beside_a_blank_line_after_its_break_is_still_that_scenes_marker() {
        let doc = Document::parse(format!(
            "{FRONT}Uno.\n\n---\n\n<!-- scene: x1 -->\n\nDos.\n"
        ));
        let scenes = doc.scenes();
        assert_eq!(scenes[1].id.as_deref(), Some("x1"));
        assert_eq!(doc.scene_text(&scenes[1]), "Dos.");
    }

    #[test]
    fn ids_are_given_to_every_scene_without_one_and_nothing_else_changes() -> Result<(), String> {
        let source = format!("{FRONT}Uno.\n\n* * *\n\nDos.\n\n* * *\n\nTres.\n");
        let doc = Document::parse(source.clone());
        let written = doc.with_scene_ids(&mut ids());
        let written = written.ok_or("three scenes lack an id")?;
        assert_eq!(
            written,
            format!(
                "{FRONT}<!-- scene: n001 -->\n\nUno.\n\n* * *\n<!-- scene: n002 -->\n\nDos.\n\n* * *\n<!-- scene: n003 -->\n\nTres.\n"
            )
        );
        let again = Document::parse(written.clone());
        assert_eq!(
            again.with_scene_ids(&mut ids()),
            None,
            "a second pass changes nothing"
        );
        // Taking the markers back out gives the author's bytes.
        assert_eq!(
            again.without_scene_markers().replace("\n\n\n", "\n\n"),
            source
        );
        Ok(())
    }

    #[test]
    fn splitting_after_a_paragraph_adds_a_break_and_a_marker_and_marks_the_old_scenes()
    -> Result<(), String> {
        let doc = Document::parse(format!("{FRONT}Uno.\n\nDos.\n\nTres.\n"));
        let (written, id) = doc
            .split_scene_after("b1", "* * *", &mut ids())
            .map_err(|e| e.to_string())?;
        assert_eq!(
            written,
            format!(
                "{FRONT}<!-- scene: n001 -->\n\nUno.\n\nDos.\n\n* * *\n<!-- scene: {id} -->\n\nTres.\n"
            )
        );
        let scenes = Document::parse(written).scenes();
        assert_eq!(scenes.len(), 2);
        assert_eq!(scenes[1].id.as_deref(), Some(id.as_str()));
        Ok(())
    }

    #[test]
    fn splitting_after_the_last_paragraph_opens_an_empty_scene_at_the_end() -> Result<(), String> {
        let doc = Document::parse(format!("{FRONT}Uno.\n"));
        let (written, _) = doc
            .split_scene_after("b0", "* * *", &mut ids())
            .map_err(|e| e.to_string())?;
        assert!(
            written.ends_with("Uno.\n\n* * *\n<!-- scene: n002 -->\n"),
            "{written:?}"
        );
        assert_eq!(Document::parse(written).scenes().len(), 2);
        Ok(())
    }

    #[test]
    fn a_scene_that_opens_after_code_the_file_leaves_open_is_no_code() -> Result<(), String> {
        let doc = Document::parse(format!("{FRONT}```\nuna\n"));
        let (written, _) = doc
            .split_scene_after("b0", "* * *", &mut ids())
            .map_err(|e| e.to_string())?;
        assert!(
            written.ends_with("```\nuna\n```\n\n* * *\n<!-- scene: n002 -->\n"),
            "{written:?}"
        );
        Ok(())
    }

    #[test]
    fn a_break_or_a_marker_cannot_be_split_after() {
        let doc = Document::parse(MARKED.to_owned());
        assert_eq!(
            doc.split_scene_after("b0", "* * *", &mut ids()),
            Err(SceneError::Empty)
        );
        assert_eq!(
            doc.split_scene_after("b2", "* * *", &mut ids()),
            Err(SceneError::Empty)
        );
        assert_eq!(
            doc.split_scene_after("zz", "* * *", &mut ids()),
            Err(SceneError::Unknown("zz".to_owned()))
        );
    }

    /// The lines the file sends out, without the blank ones and the rows between scenes, which a join takes away.
    fn words_out(source: &str) -> Vec<String> {
        let plain = Document::parse(source.to_owned()).publishing_copy().plain;
        let lines = plain.lines().filter(|line| !matches!(*line, "" | "***"));
        lines.map(str::to_owned).collect()
    }

    const KEPT: &str = "<!-- vivarium: only-me -->";
    const SENT: &str = "<!-- vivarium: goes-out -->";
    const MARKER: &str = "<!-- scene: bbb222 -->";

    /// Joins the second scene of `body`, and says that the file is `joined` and sends out `out` before and after.
    fn joins_sending_the_same(body: &str, joined: &str, out: &[&str]) -> Result<(), String> {
        let source = format!("{FRONT}{body}");
        let next = Document::parse(source.clone())
            .join_scene(1)
            .map_err(|e| e.to_string())?;
        assert_eq!(next, format!("{FRONT}{joined}"));
        assert_eq!(words_out(&source), out, "{body:?} before");
        assert_eq!(words_out(&next), out, "{body:?} after");
        Ok(())
    }

    #[test]
    fn a_mark_leaves_with_the_row_that_takes_it() -> Result<(), String> {
        let joined = "Uno.\n\nDos.\n";
        for body in [
            format!("Uno.\n\n{KEPT}\n* * *\n\nDos.\n"),
            format!("Uno.\n\n{KEPT}\n* * *\n\n{MARKER}\n\nDos.\n"),
        ] {
            joins_sending_the_same(&body, joined, &["Uno.", "Dos."])?;
        }
        Ok(())
    }

    /// With its marker on the next line a row takes no mark: the one above it waits for what follows.
    #[test]
    fn a_mark_that_waits_past_a_row_stays_over_what_follows() -> Result<(), String> {
        joins_sending_the_same(
            &format!("Uno.\n\n{KEPT}\n* * *\n{MARKER}\n\nSECRETO.\n"),
            &format!("Uno.\n\n{KEPT}\n\nSECRETO.\n"),
            &["Uno."],
        )?;
        joins_sending_the_same(
            &format!("{KEPT}\n<!-- scene: aaa111 -->\n\n* * *\n{MARKER}\n\nSECRETO.\n"),
            &format!("{KEPT}\n<!-- scene: aaa111 -->\n\nSECRETO.\n"),
            &[],
        )?;
        joins_sending_the_same(
            &format!("Uno.\n\n{SENT}\n* * *\n{MARKER}\n\n- [ ] Llamar.\n"),
            &format!("Uno.\n\n{SENT}\n\n- [ ] Llamar.\n"),
            &["Uno.", "• Llamar."],
        )
    }

    /// «Solo para mí» keeps back the lines glued under a row, or under the block over it, too.
    #[test]
    fn what_a_mark_runs_on_to_past_a_row_stays_back() -> Result<(), String> {
        for row in ["***", "\n***"] {
            let body = format!("Uno.\n\n{KEPT}\n{row}\nSECRETO.\n");
            let joined = format!("Uno.\n\n{KEPT}\nSECRETO.\n");
            joins_sending_the_same(&body, &joined, &["Uno."])?;
        }
        joins_sending_the_same(
            &format!("{KEPT}\nUno.\n***\nSECRETO.\n"),
            &format!("{KEPT}\nUno.\n\n{KEPT}\nSECRETO.\n"),
            &[],
        )
    }

    #[test]
    fn joining_keeps_the_earlier_scenes_id_and_all_the_prose() -> Result<(), String> {
        let doc = Document::parse(MARKED.to_owned());
        let joined = doc.join_scene(1).map_err(|e| e.to_string())?;
        assert_eq!(
            joined,
            format!("{FRONT}<!-- scene: aaa111 -->\n\nUno.\n\nDos.\n\nTres.\n")
        );
        assert_eq!(doc.join_scene(0), Err(SceneError::Unknown("0".to_owned())));
        Ok(())
    }

    #[test]
    fn joining_an_empty_last_scene_leaves_the_text_it_follows() {
        let doc = Document::parse(format!("{FRONT}Uno.\n\n* * *\n<!-- scene: z9 -->\n"));
        assert_eq!(doc.join_scene(1), Ok(format!("{FRONT}Uno.\n")));
    }

    #[test]
    fn joining_two_scenes_does_not_join_the_paragraphs_glued_to_their_break() {
        let doc = Document::parse(format!("{FRONT}Uno.\n* * *\nDos.\n"));
        assert_eq!(doc.join_scene(1), Ok(format!("{FRONT}Uno.\n\nDos.\n")));
    }

    #[test]
    fn split_then_join_gives_back_the_text_with_only_the_first_marker() -> Result<(), String> {
        let original = format!("{FRONT}Uno.\n\nDos.\n\nTres.\n");
        let doc = Document::parse(original.clone());
        let (split, _) = doc
            .split_scene_after("b1", "* * *", &mut ids())
            .map_err(|e| e.to_string())?;
        let joined = Document::parse(split)
            .join_scene(1)
            .map_err(|e| e.to_string())?;
        assert_eq!(Document::parse(joined).without_scene_markers(), original);
        Ok(())
    }

    #[test]
    fn the_data_of_a_scene_is_written_in_its_marker_alone() -> Result<(), String> {
        let doc = Document::parse(MARKED.to_owned());
        let mut meta = doc.scenes()[1].meta.clone();
        meta.place = Some("La casa".to_owned());
        meta.present = vec!["Iris".to_owned()];
        let written = doc.with_scene_meta(1, &meta).map_err(|e| e.to_string())?;
        assert_eq!(
            written,
            MARKED
                .replace("place: El puerto", "place: La casa")
                .replace("present: Iris, Theo", "present: Iris")
        );
        let empty = doc
            .with_scene_meta(0, &SceneMeta::default())
            .map_err(|e| e.to_string())?;
        assert_eq!(
            empty, MARKED,
            "a marker with nothing to say stays on one line"
        );
        let plain = Document::parse(format!("{FRONT}Uno.\n"));
        assert_eq!(plain.with_scene_meta(0, &meta), Err(SceneError::Empty));
        Ok(())
    }

    #[test]
    fn who_the_author_accepted_from_the_ai_is_kept_apart_from_who_the_author_lists()
    -> Result<(), String> {
        let doc = Document::parse(MARKED.to_owned());
        let meta = doc.scenes()[1].meta.with_ai_present("Aida Barnes");
        assert_eq!(
            meta.present,
            ["Iris", "Theo"],
            "the author's list is untouched"
        );
        assert_eq!(meta.ai_present(), ["Aida Barnes"]);
        let again = meta
            .with_ai_present("Aida Barnes")
            .with_ai_present("Edith, Ward");
        assert_eq!(again.ai_present(), ["Aida Barnes", "Edith Ward"]);
        let written = doc.with_scene_meta(1, &meta).map_err(|e| e.to_string())?;
        assert!(written.contains(
            "present: Iris, Theo\nkind: conversation\nmood: tensa\npresent-ai: Aida Barnes\n-->"
        ));
        let read = Document::parse(written).scenes()[1].meta.clone();
        assert_eq!(read.ai_present(), ["Aida Barnes"]);
        assert_eq!(read.present, ["Iris", "Theo"]);
        Ok(())
    }

    #[test]
    fn a_value_cannot_close_the_comment_or_break_the_line() {
        let meta = SceneMeta {
            place: Some("a --> b\nc".to_owned()),
            present: vec!["Ana, Luis".to_owned()],
            ..SceneMeta::default()
        };
        let comment = marker_comment("q1", &meta, "\n");
        let doc = Document::parse(format!("{FRONT}{comment}\n\nUno.\n"));
        let scenes = doc.scenes();
        assert_eq!(scenes[0].meta.place.as_deref(), Some("a -- > b c"));
        assert_eq!(scenes[0].meta.present, ["Ana Luis"]);
    }

    #[test]
    fn ids_follow_their_markers_when_the_author_reorders_scenes_in_the_file() {
        let swapped = format!(
            "{FRONT}<!-- scene: bbb222 -->\n\nDos.\n\n* * *\n<!-- scene: aaa111 -->\n\nUno.\n"
        );
        let scenes = Document::parse(swapped.clone()).scenes();
        let doc = Document::parse(swapped);
        let seen: Vec<_> = scenes
            .iter()
            .map(|s| {
                (
                    s.id.clone().unwrap_or_default(),
                    doc.scene_text(s).to_owned(),
                )
            })
            .collect();
        assert_eq!(
            seen,
            [
                ("bbb222".to_owned(), "Dos.".to_owned()),
                ("aaa111".to_owned(), "Uno.".to_owned())
            ]
        );
    }

    #[test]
    fn the_prose_of_a_scene_edited_in_the_editor_changes_only_its_bytes() -> Result<(), String> {
        let doc = Document::parse(MARKED.to_owned());
        let edits: Vec<Edit> = doc
            .blocks()
            .iter()
            .map(|b| match doc.unchanged_edit(b) {
                Edit::Paragraph { id, mut runs } => {
                    if doc.text_of(b) == "Dos." {
                        runs[0].text = "Dos despacio.".to_owned();
                    }
                    Edit::Paragraph { id, runs }
                }
                other => other,
            })
            .collect();
        let written = doc
            .compose(&edits)
            .map_err(|e| e.to_string())?
            .source()
            .to_owned();
        assert_eq!(written, MARKED.replace("Dos.\n", "Dos despacio.\n"));
        Ok(())
    }

    #[test]
    fn what_is_published_carries_no_marker_and_keeps_its_break() {
        let copy = Document::parse(MARKED.to_owned()).publishing_copy();
        assert_eq!(copy.plain, "\nUno.\n\n***\n\nDos.\n\nTres.\n");
        assert!(!copy.html.contains("scene"));
        assert!(copy.html.contains("***") && !copy.html.contains("<hr"));
    }

    #[test]
    fn a_row_of_dashes_only_divides_the_text_unless_a_marker_stands_at_it() {
        let doc = Document::parse("Uno.\n\n---\n\nDos.\n".to_owned());
        assert_eq!(doc.scenes().len(), 1);
        let marked = doc.with_scene_ids(&mut ids()).unwrap_or_default();
        let top_only = "<!-- scene: n001 -->\n\nUno.\n\n---\n\nDos.\n";
        assert_eq!(marked, top_only, "nothing is written under the dashes");
        let marked = Document::parse(marked);
        assert!(
            marked
                .publishing_copy()
                .plain
                .ends_with("Uno.\n\n---\n\nDos.\n")
        );
        for named in ["---\n<!-- scene: abc -->", "---\n\n<!-- scene: abc -->"] {
            let doc = Document::parse(format!("Uno.\n\n{named}\n\nDos.\n"));
            assert_eq!(doc.scenes().len(), 2, "{named}");
        }
    }

    #[test]
    fn bringing_in_marks_each_break_and_nothing_else_and_does_it_the_same_way_twice() {
        let body = "Uno.\n\n* * *\n\nDos.\n\n---\n\nTres.\n";
        let marked = mark_breaks(body, "parte");
        assert_eq!(Document::parse(marked.clone()).scenes().len(), 3);
        assert_eq!(
            marked
                .lines()
                .filter(|l| l.starts_with("<!-- scene:"))
                .count(),
            2
        );
        assert_eq!(marked, mark_breaks(body, "parte"));
        assert_eq!(
            mark_breaks(&marked, "parte"),
            marked,
            "a part already marked is left alone"
        );
        assert_eq!(mark_breaks("Sin escenas.\n", "x"), "Sin escenas.\n");
        assert!(marked.starts_with("Uno.\n\n* * *\n<!-- scene: "));
    }

    #[test]
    fn asterisks_after_a_hard_or_em_space_with_their_marker_still_break_the_scene()
    -> Result<(), String> {
        for space in ["\u{a0}", "\u{2003}"] {
            let source = format!(
                "Antes.\n\n{space}***\n<!-- scene: 064c67a9\nplace: El puerto\n-->\n\nFinal.\n"
            );
            let doc = Document::parse(source.clone());
            let scenes = doc.scenes();
            assert_eq!(scenes.len(), 2, "{space:?}");
            assert_eq!(scenes[1].id.as_deref(), Some("064c67a9"), "{space:?}");
            assert_eq!(
                scenes[1].meta.place.as_deref(),
                Some("El puerto"),
                "{space:?}"
            );
            assert_eq!(doc.scene_text(&scenes[1]), "Final.", "{space:?}");
            let edits: Vec<Edit> = doc.blocks().iter().map(|b| doc.unchanged_edit(b)).collect();
            let written = doc.compose(&edits).map_err(|e| e.to_string())?;
            assert_eq!(written.source(), source, "{space:?}");
            assert_eq!(
                doc.with_scene_ids(&mut ids())
                    .map(|text| text.matches("<!--").count()),
                Some(2)
            );
        }
        Ok(())
    }

    const DISCARDED: &str = "# La barca\n\nLena empujó la barca.\n\n<!-- Escena descartada:\n\nSaúl la esperaba.\n\n---\n\nNadie debe leer esto.\n-->\n\nSaúl no la vio.\n";

    #[test]
    fn no_marker_is_written_inside_a_comment() {
        assert_eq!(mark_breaks(DISCARDED, "barca"), DISCARDED);
        let open = "Uno.\n\n<!-- sin cerrar\n\n---\n\nDos.";
        assert_eq!(mark_breaks(open, "barca"), open);
        let kept = format!("{KEPT}\n{DISCARDED}");
        assert_eq!(mark_breaks(&kept, "barca"), kept);
        let beside = format!("{DISCARDED}\n---\n\nFin.\n");
        let marked = mark_breaks(&beside, "barca");
        assert!(marked.starts_with(DISCARDED), "{marked}");
        assert!(marked.contains("\n---\n<!-- scene: "), "{marked}");

        let hers = DISCARDED.replace("\n---\n", "\n***\n");
        let written = Document::parse(hers.clone())
            .with_scene_ids(&mut ids())
            .unwrap_or_default();
        assert_eq!(written, format!("<!-- scene: n001 -->\n\n{hers}"));
    }

    #[test]
    fn a_new_scene_cannot_start_inside_a_comment() {
        let doc = Document::parse(DISCARDED.to_owned());
        let inside = doc
            .blocks()
            .iter()
            .find(|block| doc.text_of(block) == "Saúl la esperaba.")
            .map(|block| block.id.clone())
            .unwrap_or_default();
        assert_eq!(
            doc.split_scene_after(&inside, "* * *", &mut ids()),
            Err(SceneError::Empty)
        );
    }

    #[test]
    fn a_row_with_nothing_after_it_gets_no_marker() {
        for row in ["---", "***"] {
            let last = format!("Uno.\n\n{row}\n");
            assert_eq!(mark_breaks(&last, "parte"), last);
            let rows = format!("Uno.\n\n{row}\n\n\n{row}\n\n");
            assert_eq!(mark_breaks(&rows, "parte"), rows);
            let between = format!("Uno.\n\n{row}\n\nDos.\n\n{row}\n");
            let marked = mark_breaks(&between, "parte");
            assert_eq!(marked.matches("<!-- scene:").count(), 1, "{marked}");
            assert!(marked.ends_with(&format!("Dos.\n\n{row}\n")), "{marked}");
        }
    }

    #[test]
    fn a_marked_row_that_touches_another_block_still_breaks_the_scene() {
        let marked = "\u{a0}***\n<!-- scene: d1d62daa -->";
        let comment = "<!-- Escena 2: el puerto -->";
        for block in [
            format!("{marked}\n{comment}"),
            format!("## El puerto\n{marked}"),
            format!("> Una voz.\n{marked}"),
            format!("[^1]: Una nota.\n{marked}"),
            format!("{marked}\n## El puerto"),
            format!("{marked}\n> Una voz."),
        ] {
            let source = format!("Antes.\n\n{block}\n\nFinal.\n");
            let doc = Document::parse(source.clone());
            let scenes = doc.scenes();
            assert_eq!(scenes.len(), 2, "{block:?}");
            assert_eq!(scenes[1].id.as_deref(), Some("d1d62daa"), "{block:?}");
            let edits: Vec<Edit> = doc.blocks().iter().map(|b| doc.unchanged_edit(b)).collect();
            let written = doc.compose(&edits).map(|d| d.source().to_owned());
            assert_eq!(written, Ok(source), "{block:?}");
        }
        let unmarked = Document::parse(format!("## El puerto\n\u{a0}***\n{comment}\n"));
        assert_eq!(unmarked.scenes().len(), 1);
    }

    #[test]
    fn a_scene_is_found_by_a_byte_of_the_file() -> Result<(), String> {
        let doc = Document::parse(MARKED.to_owned());
        let at = MARKED.find("Tres.").ok_or("in the text")?;
        assert_eq!(doc.scene_at(at), Some(1));
        assert_eq!(
            doc.scene_at(MARKED.find("Uno.").ok_or("in the text")?),
            Some(0)
        );
        Ok(())
    }

    #[test]
    fn a_block_belongs_to_the_scene_whose_break_came_last() {
        let doc = Document::parse(format!("{FRONT}Uno.\n\n* * *\n\nDos.\n\n* * *\n\nTres.\n"));
        let scenes = doc.scenes();
        // Blocks: 0 prose, 1 break, 2 prose, 3 break, 4 prose.
        let of: Vec<usize> = (0..5)
            .map(|block| Scene::containing(&scenes, block))
            .collect();
        assert_eq!(of, [0, 1, 1, 2, 2]);
        assert_eq!(scenes[1].first_prose_block(), Some(2));
    }

    #[test]
    fn what_the_author_says_about_a_character_is_written_beside_the_lists_and_taken_back()
    -> Result<(), String> {
        let doc = Document::parse(MARKED.to_owned());
        let meta = doc.scenes()[1]
            .meta
            .with_said("Aida Barnes", Some(Said::NotThere));
        let written = doc.with_scene_meta(1, &meta).map_err(|e| e.to_string())?;
        assert_eq!(
            written,
            MARKED.replace(
                "mood: tensa\n-->",
                "mood: tensa\npresent-not: Aida Barnes\n-->"
            )
        );
        let doc = Document::parse(written);
        let flipped = doc.scenes()[1]
            .meta
            .with_said("Aida Barnes", Some(Said::There));
        assert_eq!(flipped.set_aside_present(), Vec::<String>::new());
        assert_eq!(flipped.confirmed_present(), ["Aida Barnes"]);
        let cleared = flipped.with_said("Aida Barnes", None);
        assert_eq!(cleared, doc.scenes()[1].meta.with_said("Aida Barnes", None));
        let back = doc
            .with_scene_meta(1, &cleared)
            .map_err(|e| e.to_string())?;
        assert_eq!(back, MARKED, "taking it back leaves the marker as it was");
        Ok(())
    }
}

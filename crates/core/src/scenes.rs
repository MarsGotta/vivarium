//! Scenes inside a part: the scene break the kit gives, an id comment that keeps a scene's identity,
//! and the author's data about the scene (when, where, who is there, what kind it is).
//!
//! # The marker
//!
//! A scene is the stretch of prose between two scene breaks (any thematic break line). Its identity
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

use crate::blocks::is_thematic_row;
use crate::document::{Block, BlockKind, Document};
use crate::lines::lines;

const OPEN: &str = "<!--";
const CLOSE: &str = "-->";
const TAG: &str = "scene:";

/// What the author says about a scene. Every slot is optional and the author's own words.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SceneMeta {
    /// When the scene happens in the story, as the author writes it («2026-11-15 20:30», «la víspera»).
    pub when: Option<String>,
    /// Where it happens.
    pub place: Option<String>,
    /// Who is present, by the names the author uses.
    pub present: Vec<String>,
    /// What kind of scene it is, by the id the kit gives («intimacy», «conversation»), or the author's word.
    pub kind: Option<String>,
    /// Lines this version does not know, kept as written.
    pub extra: Vec<(String, String)>,
}

/// The marker's key for who the author accepted from the AI's proposals: present, but never written
/// by the author in the list of who is there. It is one of the lines the marker keeps as written, so
/// every older flow keeps it.
const AI_PRESENT_KEY: &str = "present-ai";

/// The marker's key for who the author confirmed is in the scene, whatever the names say.
const CONFIRMED_KEY: &str = "present-yes";
/// The marker's key for who the author said is not in the scene, whatever the names say.
const SET_ASIDE_KEY: &str = "present-not";

/// What the author said about one character in one scene, over what the text shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Said {
    /// They are in the scene.
    There,
    /// They are not in the scene.
    NotThere,
}

impl SceneMeta {
    fn names_under(&self, wanted: &str) -> Vec<String> {
        self.extra
            .iter()
            .filter(|(key, _)| key == wanted)
            .flat_map(|(_, value)| value.split(','))
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .map(str::to_owned)
            .collect()
    }

    /// The names the author confirmed are in the scene.
    #[must_use]
    pub fn confirmed_present(&self) -> Vec<String> {
        self.names_under(CONFIRMED_KEY)
    }

    /// The names the author said are not in the scene.
    #[must_use]
    pub fn set_aside_present(&self) -> Vec<String> {
        self.names_under(SET_ASIDE_KEY)
    }

    /// This meta with what the author says about `name` in the scene: confirmed, set aside, or (with
    /// `None`) nothing, which leaves the names to decide. The author's own list is never touched.
    #[must_use]
    pub fn with_said(&self, name: &str, said: Option<Said>) -> Self {
        let name = clean(&name.replace(',', " "));
        let mut meta = self.clone();
        for (key, wanted) in [
            (CONFIRMED_KEY, Some(Said::There)),
            (SET_ASIDE_KEY, Some(Said::NotThere)),
        ] {
            let mut names = self.names_under(key);
            names.retain(|kept| *kept != name);
            if said == wanted && !name.is_empty() {
                names.push(name.clone());
            }
            meta.extra.retain(|(found, _)| found != key);
            if !names.is_empty() {
                meta.extra.push((key.to_owned(), names.join(", ")));
            }
        }
        meta
    }

    /// The names the author accepted from the AI as present in the scene.
    #[must_use]
    pub fn ai_present(&self) -> Vec<String> {
        self.extra
            .iter()
            .filter(|(key, _)| key == AI_PRESENT_KEY)
            .flat_map(|(_, value)| value.split(','))
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .map(str::to_owned)
            .collect()
    }

    /// This meta with `name` also accepted from the AI; as it was when the name is already there.
    #[must_use]
    pub fn with_ai_present(&self, name: &str) -> Self {
        let name = clean(&name.replace(',', " "));
        let mut names = self.ai_present();
        if !name.is_empty() && !names.contains(&name) {
            names.push(name);
        }
        let mut meta = self.clone();
        meta.extra.retain(|(key, _)| key != AI_PRESENT_KEY);
        if !names.is_empty() {
            meta.extra
                .push((AI_PRESENT_KEY.to_owned(), names.join(", ")));
        }
        meta
    }
}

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
    /// The change would leave a scene without prose, or join nothing.
    Empty,
}

impl fmt::Display for SceneError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unknown(what) => write!(f, "there is no scene or block {what}"),
            Self::Empty => f.write_str("that would leave a scene with no prose"),
        }
    }
}

impl std::error::Error for SceneError {}

// ── Reading the marker ──────────────────────────────────────────────────────────────────────────

struct Marker {
    id: String,
    meta: SceneMeta,
    /// Where the comment starts and ends inside the text it was read from.
    at: Range<usize>,
}

/// Where the marker starts in a block's text: after the break's line when the block opens with one.
fn marker_start(block: &str) -> Option<usize> {
    let first = block.lines().next()?;
    if block.len() > first.len() && is_thematic_row(first) {
        return lines(block).into_iter().next().map(|line| line.end);
    }
    Some(0)
}

/// The marker a block's text holds: a comment alone, or a comment on the line after a break.
fn read_marker(block: &str) -> Option<Marker> {
    let start = marker_start(block)?;
    let inner = block[start..].strip_prefix(OPEN)?;
    let end = inner.find(CLOSE)?;
    if !inner[end + CLOSE.len()..].trim().is_empty() {
        return None;
    }
    let body = inner[..end].trim_start().strip_prefix(TAG)?;
    let mut rows = body.lines();
    let id = rows.next()?.split_whitespace().next()?.to_owned();
    if !id
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
    {
        return None;
    }
    Some(Marker {
        id,
        meta: read_meta(rows),
        at: start..start + OPEN.len() + end + CLOSE.len(),
    })
}

/// What the lines of a marker say, one `key: value` each.
fn read_meta<'a>(rows: impl Iterator<Item = &'a str>) -> SceneMeta {
    let mut meta = SceneMeta::default();
    for row in rows {
        let Some((key, value)) = row.split_once(':') else {
            // A line the author wrote by hand with no `key:` is kept as it is, under no key.
            if !row.trim().is_empty() {
                meta.extra.push((String::new(), row.trim().to_owned()));
            }
            continue;
        };
        let (key, value) = (key.trim(), value.trim());
        match key {
            "" => {}
            "when" => meta.when = non_empty(value),
            "place" => meta.place = non_empty(value),
            "kind" => meta.kind = non_empty(value),
            "present" => {
                meta.present = value
                    .split(',')
                    .map(str::trim)
                    .filter(|name| !name.is_empty())
                    .map(str::to_owned)
                    .collect();
            }
            _ => meta.extra.push((key.to_owned(), value.to_owned())),
        }
    }
    meta
}

fn non_empty(value: &str) -> Option<String> {
    (!value.is_empty()).then(|| value.to_owned())
}

/// Whether a block's text is a scene break, with or without its marker.
pub(crate) fn is_break_with_marker(rows: &[&str]) -> bool {
    rows.len() > 1 && is_thematic_row(rows[0]) && read_marker(&rows.join("\n")).is_some()
}

/// Whether a block's text is a scene marker alone.
fn is_marker_alone(block: &str) -> bool {
    !is_thematic_row(block.lines().next().unwrap_or_default()) && read_marker(block).is_some()
}

/// The comment written for a scene: one line when the author said nothing else.
#[must_use]
pub fn marker_comment(id: &str, meta: &SceneMeta, eol: &str) -> String {
    let mut rows: Vec<String> = Vec::new();
    let mut put = |key: &str, value: &str| {
        let value = clean(value);
        if value.is_empty() {
            return;
        }
        rows.push(if key.is_empty() {
            value
        } else {
            format!("{key}: {value}")
        });
    };
    put("when", meta.when.as_deref().unwrap_or_default());
    put("place", meta.place.as_deref().unwrap_or_default());
    let names: Vec<String> = meta
        .present
        .iter()
        .map(|name| clean(&name.replace(',', " ")))
        .filter(|name| !name.is_empty())
        .collect();
    put("present", &names.join(", "));
    put("kind", meta.kind.as_deref().unwrap_or_default());
    for (key, value) in &meta.extra {
        // A hand-written line has no key: it goes back as it was.
        if key.is_empty() {
            put("", value);
        } else {
            put(key, value);
        }
    }
    if rows.is_empty() {
        return format!("{OPEN} {TAG} {id} {CLOSE}");
    }
    format!("{OPEN} {TAG} {id}{eol}{}{eol}{CLOSE}", rows.join(eol))
}

/// A value on one line that cannot close the comment.
fn clean(value: &str) -> String {
    value
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace(CLOSE, "-- >")
}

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
    /// Whether a row opens a scene: it is asterisks, or the scene that starts at it has a name of its own.
    pub(crate) fn opens_scene(&self, block: &Block) -> bool {
        block.kind == BlockKind::Fixed { rule: true }
            && (is_starred(self.text_of(block))
                || self.scenes().iter().any(|scene| {
                    scene.id.is_some() && scene.break_block.as_ref() == Some(&block.id)
                }))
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
            if i < content_from || block.kind != (BlockKind::Fixed { rule: true }) {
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
    /// break. `None` when every scene already has one. Nothing but the markers is added.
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
        let mut edits = Vec::new();
        for scene in self.scenes() {
            if scene.marker.is_some() {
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

    /// The text with a marker on the line after every scene break that has none, for a part brought in
    /// from the author's own folder: the first scene is left as the author wrote it, and so is every
    /// other byte. `None` when no break lacks a marker.
    pub fn with_break_markers(&self, mint: &mut dyn FnMut() -> String) -> Option<String> {
        let mut known = self.known_ids();
        let eol = self.eol();
        let edits: Vec<(usize, String)> = self
            .scenes()
            .iter()
            .filter(|scene| scene.marker.is_none())
            .filter_map(|scene| scene.break_at)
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
    /// before the next one starts).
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
        edits.push((found.span.end, format!("{eol}{eol}{rule}{eol}{comment}")));
        Ok((apply_insertions(self.source(), edits), id))
    }

    /// The text of the file with scene `index` joined to the one before it: its break and its marker
    /// go and its prose follows the earlier scene's. The earlier scene keeps its id and its data.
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
        let blocks = self.blocks();
        let mut source = self.source().to_owned();
        let opener = scene
            .marker
            .as_ref()
            .filter(|m| m.alone)
            .map_or(at, |m| m.block);
        if scene.content.is_empty() {
            // Nothing follows the break: the text ends where the earlier scene's does.
            let from = blocks
                .get(at.wrapping_sub(1))
                .map_or(blocks[at].span.start, |b| b.span.end);
            source.replace_range(from..blocks[opener].span.end, "");
        } else {
            source.replace_range(
                blocks[at].span.start..blocks[scene.content.start].span.start,
                "",
            );
        }
        Ok(source)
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
    use crate::document::Edit;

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

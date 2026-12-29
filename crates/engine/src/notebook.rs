//! The work's notebook: its working memory, kept apart from what the text names. A decision, a note on a
//! revision and whatever the kit adds (for narrative, who knows what) are entries, one Markdown file each.
//!
//! New entries live under `notebook/<kind>/`. A decision the author recorded as a root, under the
//! kit's decision folder in `roots/`, is read as a decision of the notebook and stays where it is.
//! Every write goes through the store.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::{RootHeader, RootSpec, root_file, split, with_entry_text, with_list};

use crate::error::EngineError;
use crate::kit::DecisionsConfig;
use crate::roots;
use crate::roots::{root_slug, root_sources};
use crate::store::{self, Directory, Store};

/// Where new entries go, inside the work.
pub(crate) const FOLDER: &str = "notebook";

/// The kind of entry every work has for what the author decided, and its folder.
pub(crate) const DECISION: &str = "decision";
/// The kind of entry every work has for a dated note on a part, and its folder.
pub(crate) const REVISION: &str = "revision";
/// The kind of entry every work has for a loose idea, and its folder. A note decides nothing.
pub(crate) const NOTE: &str = "note";

const REVISION_TYPE: &str = "Revision";
const NOTE_TYPE: &str = "Note";

/// The key of a note that holds a conversation of the chat, with the conversation it was: its text is not only the author's.
pub(crate) const CONVERSATION: &str = "x-vivarium-conversation";

/// The key of a note that says when the author last edited it: the list goes by it.
pub(crate) const EDITED: &str = "x-vivarium-edited";

/// The keys of a revision Vivarium noted: the passage as it read and as it reads.
pub(crate) const BEFORE: &str = "x-vivarium-before";
/// See [`BEFORE`].
pub(crate) const AFTER: &str = "x-vivarium-after";
/// The key of a decision that lists the places the author said are already right.
pub(crate) const KEPT: &str = "x-vivarium-kept";

/// One kind of entry and where its files are.
#[derive(Debug, Clone)]
pub(crate) struct KindDef {
    pub(crate) id: String,
    /// The OKF type of its files.
    pub(crate) type_id: String,
    /// The folder under `notebook/`.
    pub(crate) folder: String,
    /// The name the kit gives its section; the kinds every work has are named by the interface.
    pub(crate) label: Option<String>,
    pub(crate) hint: Option<String>,
    /// Whether the section also shows the roots that declare who knows what.
    pub(crate) ledger: bool,
    /// Whether the kind lives in the roots' view of who knows what, not in the notebook.
    pub(crate) in_roots: bool,
}

impl KindDef {
    /// A kind that needs no kit.
    fn of_every_work(id: &str, type_id: &str, folder: &str) -> Self {
        Self {
            id: id.to_owned(),
            type_id: type_id.to_owned(),
            folder: folder.to_owned(),
            label: None,
            hint: None,
            ledger: false,
            in_roots: false,
        }
    }
}

impl DecisionsConfig {
    /// The kind every work has for what the author decided.
    pub(crate) fn decision_kind(&self) -> KindDef {
        KindDef::of_every_work(DECISION, &self.decision_type, "decisions")
    }

    /// The kinds of the work: decisions, revisions, notes, then what the kit adds.
    pub(crate) fn kinds(&self) -> Vec<KindDef> {
        let mut kinds = vec![
            self.decision_kind(),
            KindDef::of_every_work(REVISION, REVISION_TYPE, "revisions"),
            KindDef::of_every_work(NOTE, NOTE_TYPE, "notes"),
        ];
        kinds.extend(self.notebook.kinds.iter().map(|kind| KindDef {
            id: kind.id.clone(),
            type_id: kind.type_id.clone(),
            folder: kind.folder.clone(),
            label: Some(kind.label.clone()),
            hint: Some(kind.hint.clone()),
            ledger: kind.ledger,
            in_roots: kind.in_roots,
        }));
        kinds
    }

    pub(crate) fn kind(&self, id: &str) -> Option<KindDef> {
        self.kinds().into_iter().find(|kind| kind.id == id)
    }
}

/// One entry of the notebook.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NotebookEntry {
    /// The file's id in the work.
    pub id: String,
    /// The hash of the file as read: what a save is based on.
    pub revision: String,
    /// The kind: `decision`, `revision`, `note` or one the kit adds.
    pub kind: String,
    /// What the entry is called.
    pub title: String,
    /// The day it is about, as the author wrote it.
    pub date: Option<String>,
    /// When the author last edited it, for a note she has edited.
    pub edited: Option<String>,
    /// Whether it is a note with no title of its own: `title` is then its first sentence.
    pub untitled: bool,
    /// A few plain words of its text, for a note's line in the list.
    pub excerpt: String,
    /// The branch it is about, when it is linked to one.
    pub about: Option<String>,
    /// Where that branch sits, when it is still in the work.
    pub about_name: Option<String>,
    /// Who decided it.
    pub decided_by: Option<String>,
    /// What holds now.
    pub decision: Option<String>,
    /// What it replaced.
    pub replaces: Option<String>,
    /// How the replaced version was told: the phrases Revisar looks for.
    pub phrases: Vec<String>,
    /// The places the author said already tell it right, as `file#phrase`.
    pub kept: Vec<String>,
    /// The passage as it read, when Vivarium noted a revision.
    pub before: Option<String>,
    /// The passage as it reads now, when Vivarium noted a revision.
    pub after: Option<String>,
    /// The state the author gave it, as written.
    pub state: Option<String>,
    /// Whether it is retired: it is no longer watched.
    pub retired: bool,
    /// Where it was brought in from, when it was: a file of the author's, as its path says.
    pub origin: Option<String>,
    /// The conversation of the chat this note was saved from, when it was: what it says is not only the author's.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub conversation: Option<String>,
    /// Who the entry is about, when it says what somebody knows.
    pub who: Option<String>,
    /// Until when what it says holds, as the author wrote it.
    pub until: Option<String>,
    /// Its text.
    pub text: String,
    /// The pictures, sounds and films its text holds on lines of their own, in order.
    pub media: Vec<EntryMedia>,
    /// Whether it is a root kept in the decision folder of `roots/`, where it stays.
    pub legacy: bool,
}

/// A picture, sound or film on its own line of an entry's file. The text box shows the prose only; the media are a list of their own, and
/// each one remembers after how many blocks of the text it stands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct EntryMedia {
    /// What the file is.
    pub file_kind: crate::payload::MediaBlockKind,
    /// The alt text of a picture, the caption of a sound or film.
    pub text: String,
    /// The path as the line writes it, relative to the entry's file.
    pub path: String,
    /// How many blocks of the text come before it.
    pub after: u32,
}

/// An entry's body taken apart: the blocks of its text, and the media lines with the number of blocks before each and their own bytes.
struct Body {
    prose: Vec<String>,
    media: Vec<(usize, vivarium_core::MediaLine, String)>,
    /// Every block of the body in its order (a prose block or a media line, as its bytes), with the bytes between it and the next.
    blocks: Vec<(String, String)>,
}

fn take_apart(body: &str) -> Body {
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

fn kind_of(kind: vivarium_core::MediaKind) -> crate::payload::MediaBlockKind {
    match kind {
        vivarium_core::MediaKind::Image => crate::payload::MediaBlockKind::Image,
        vivarium_core::MediaKind::Audio => crate::payload::MediaBlockKind::Audio,
        vivarium_core::MediaKind::Video => crate::payload::MediaBlockKind::Video,
    }
}

fn core_kind(kind: crate::payload::MediaBlockKind) -> vivarium_core::MediaKind {
    match kind {
        crate::payload::MediaBlockKind::Image => vivarium_core::MediaKind::Image,
        crate::payload::MediaBlockKind::Audio => vivarium_core::MediaKind::Audio,
        crate::payload::MediaBlockKind::Video => vivarium_core::MediaKind::Video,
    }
}

/// The media of an entry's body, as the interface lists them.
fn media_in(body: &str) -> Vec<EntryMedia> {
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
fn body_with(body: &str, text: Option<&str>, media: Option<&[EntryMedia]>) -> Option<String> {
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

/// What the author changes in an entry. A field left out stays as it is; an empty one is taken away.
#[derive(Debug, Clone, Default, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NotebookEdit {
    /// The new title.
    pub title: Option<String>,
    /// The new day.
    pub date: Option<String>,
    /// The branch it is about.
    pub about: Option<String>,
    /// Who decided it.
    pub decided_by: Option<String>,
    /// What holds now.
    pub decision: Option<String>,
    /// What it replaced.
    pub replaces: Option<String>,
    /// The state.
    pub state: Option<String>,
    /// The retired phrases, all of them.
    pub phrases: Option<Vec<String>>,
    /// The text.
    pub text: Option<String>,
    /// The pictures, sounds and films, all of them, in order.
    pub media: Option<Vec<EntryMedia>>,
}

fn text_of(header: &RootHeader<'_>, key: &str) -> Option<String> {
    header
        .text(key)
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
}

/// The entry a file says it is, or nothing when its front matter cannot be read.
pub(crate) fn entry_of(
    keys: &DecisionsConfig,
    kind: &str,
    id: &str,
    source: &str,
    legacy: bool,
) -> Option<NotebookEntry> {
    let parts = split(source);
    let header = RootHeader::read(parts.front)?;
    let config = keys;
    let state = header
        .text(&config.state)
        .unwrap_or_default()
        .trim()
        .to_lowercase();
    let gist = Gist::of(kind, id, &header, parts.body);
    Some(NotebookEntry {
        id: id.to_owned(),
        revision: store::hash(source.as_bytes()),
        kind: kind.to_owned(),
        title: gist.title,
        edited: text_of(&header, EDITED),
        untitled: gist.untitled,
        excerpt: gist.excerpt,
        date: text_of(&header, &config.decided_on)
            .or_else(|| text_of(&header, &keys.notebook.date)),
        about: text_of(&header, &keys.notebook.about),
        about_name: None,
        decided_by: text_of(&header, &config.decided_by),
        decision: text_of(&header, &config.decision),
        replaces: text_of(&header, &config.replaces),
        phrases: header
            .values(&config.retired_phrases)
            .into_iter()
            .map(|phrase| phrase.trim().to_owned())
            .filter(|phrase| !phrase.is_empty())
            .collect(),
        kept: header.values(KEPT),
        before: text_of(&header, BEFORE),
        after: text_of(&header, AFTER),
        state: text_of(&header, &config.state),
        retired: config.retired_states.contains(&state),
        origin: text_of(&header, &keys.notebook.origin),
        conversation: text_of(&header, CONVERSATION),
        who: text_of(&header, &keys.notebook.who)
            .or_else(|| told(parts.body, &keys.notebook.told.who)),
        until: text_of(&header, &keys.notebook.until)
            .or_else(|| told(parts.body, &keys.notebook.told.until)),
        text: take_apart(parts.body).prose.join("\n\n"),
        media: media_in(parts.body),
        legacy,
    })
}

/// How an entry is named in a list: its title and, for a note, a few words of its text.
struct Gist {
    title: String,
    untitled: bool,
    excerpt: String,
}

/// How many characters of a note's text its line in the list may take.
const EXCERPT: usize = 160;

impl Gist {
    fn of(kind: &str, id: &str, header: &RootHeader<'_>, body: &str) -> Self {
        let note = kind == NOTE;
        let text = match (note, header.text(CONVERSATION)) {
            (false, _) => String::new(),
            (true, None) => body.to_owned(),
            (true, Some(_)) => vivarium_core::read_talk(body)
                .first()
                .map_or_else(String::new, |part| part.text(body)),
        };
        let excerpt = vivarium_core::plain_words(&text);
        let written = text_of(header, "title").map(|title| vivarium_core::tidy_title(&title));
        let name = Path::new(id).file_stem().and_then(|stem| stem.to_str());
        Self {
            untitled: note && written.is_none(),
            title: written
                .or_else(|| vivarium_core::first_sentence(&text))
                .unwrap_or_else(|| name.unwrap_or(id).to_owned()),
            excerpt: excerpt.chars().take(EXCERPT).collect(),
        }
    }
}

/// What a line of the text says under a bold label, as the bring-in wrote it: «**Quién.** Aida. **Hasta.** el episodio 6.»
/// gives «Aida» for `Quién`. The file is only read: nothing is written back.
fn told(body: &str, label: &str) -> Option<String> {
    let open = format!("**{label}.**");
    let rest = &body[body.find(&open)? + open.len()..];
    let end = [rest.find("**"), rest.find("\n\n")]
        .into_iter()
        .flatten()
        .min()
        .unwrap_or(rest.len());
    let said = rest[..end].trim().trim_end_matches('.').trim();
    (!said.is_empty()).then(|| said.split_whitespace().collect::<Vec<_>>().join(" "))
}

fn read_text(work: &Directory, id: &Path) -> Option<String> {
    String::from_utf8(work.read(id).ok()?).ok()
}

fn files_of(work: &Directory, folder: &str) -> Vec<PathBuf> {
    let base = Path::new(FOLDER).join(folder);
    let mut found: Vec<PathBuf> = work
        .entries(&base)
        .unwrap_or_default()
        .into_iter()
        .filter(|(name, directory)| {
            let name = name.to_string_lossy();
            !directory
                && name.ends_with(".md")
                && !name.starts_with('.')
                && name != "index.md"
                && name != "log.md"
        })
        .map(|(name, _)| base.join(name))
        .collect();
    found.sort();
    found
}

/// Every entry of the notebook, in both places: the files under `notebook/` and the decisions that are
/// roots. Newest first inside a kind; what has no day comes last.
pub(crate) fn read_entries(work: &Directory, keys: &DecisionsConfig) -> Vec<NotebookEntry> {
    let mut found = Vec::new();
    for kind in keys.kinds() {
        for path in files_of(work, &kind.folder) {
            let id = path.to_string_lossy().into_owned();
            let entry = read_text(work, &path)
                .and_then(|source| entry_of(keys, &kind.id, &id, &source, false));
            found.extend(entry);
        }
    }
    for root in root_sources(work) {
        let is_decision = RootHeader::read(split(root.seen()).front)
            .is_some_and(|header| header.text("type") == Some(keys.decision_type.as_str()));
        if is_decision {
            found.extend(entry_of(keys, DECISION, &root.id, &root.source, true));
        }
    }
    newest_first(&mut found);
    found
}

/// The order of a kind's entries: newest first, a note by the day it was last edited, and what has no day last.
pub(crate) fn newest_first(found: &mut [NotebookEntry]) {
    let day = |entry: &NotebookEntry| entry.edited.clone().or_else(|| entry.date.clone());
    found.sort_by(|left, right| {
        day(right)
            .cmp(&day(left))
            .then_with(|| left.title.to_lowercase().cmp(&right.title.to_lowercase()))
            .then_with(|| left.id.cmp(&right.id))
    });
}

/// Every file of the notebook as its kind and its id, unread.
pub(crate) fn listed(work: &Directory, keys: &DecisionsConfig) -> Vec<(String, PathBuf)> {
    let files = |kind: KindDef| {
        let found = files_of(work, &kind.folder).into_iter();
        found.map(move |path| (kind.id.clone(), path))
    };
    keys.kinds().into_iter().flat_map(files).collect()
}

/// The entries an assistant may be given: every reader that feeds a model takes them from here, or
/// leaves out the ones of [`kept_from_team`].
pub(crate) fn read_team_entries(work: &Directory, keys: &DecisionsConfig) -> Vec<NotebookEntry> {
    let mut entries = read_entries(work, keys);
    let kept = kept_from_team(work, &entries);
    entries.retain(|entry| !kept.contains(&entry.id));
    entries
}

/// The ids of the entries the author keeps from the team: the one that says
/// `x-vivarium-context: never`, and the one that says anything of a root she keeps, under any key of
/// its header. A header that cannot be read says neither.
pub(crate) fn kept_from_team(work: &Directory, entries: &[NotebookEntry]) -> BTreeSet<String> {
    let headers = entries.iter().filter_map(|entry| {
        let bytes = work.read(Path::new(&entry.id)).ok()?;
        let source = String::from_utf8_lossy(&bytes).into_owned();
        Some((entry.id.as_str(), source))
    });
    let mut kept = roots::headers_speaking_of_kept(work, headers);
    // Old notes say who and what they are about in their text, not in their header.
    let in_the_text = entries.iter().flat_map(|entry| {
        let said = [&entry.about, &entry.who, &entry.until]
            .into_iter()
            .flatten();
        said.map(|said| (entry.id.as_str(), said.as_str()))
    });
    kept.extend(roots::speaking_of_kept(work, in_the_text));
    let marked = entries
        .iter()
        .filter(|entry| says_never(work, &entry.id) || roots::kept_from_team(work, &entry.id));
    kept.extend(marked.map(|entry| entry.id.clone()));
    kept
}

/// Whether the entry's own header keeps it back. One whose file cannot be read is not offered.
fn says_never(work: &Directory, id: &str) -> bool {
    work.read(Path::new(id)).map_or(true, |bytes| {
        let source = String::from_utf8_lossy(&bytes);
        RootHeader::keeps_back(split(&source).front)
    })
}

/// A file of the notebook, and the kind its folder says it is, or nothing when the id is not one.
fn kind_of_path(keys: &DecisionsConfig, id: &str) -> Option<KindDef> {
    let path = Path::new(id);
    let mut parts = path.components();
    let (first, second) = (parts.next()?, parts.next()?);
    (first.as_os_str() == FOLDER && parts.count() == 1)
        .then(|| {
            keys.kinds()
                .into_iter()
                .find(|kind| second.as_os_str() == Path::new(&kind.folder).as_os_str())
        })
        .flatten()
}

/// Whether the id is that of a file of the notebook's notes.
pub(crate) fn is_note(keys: &DecisionsConfig, id: &str) -> bool {
    kind_of_path(keys, id).is_some_and(|kind| kind.id == NOTE)
}

/// A note whose file cannot be read as one: its id and its file's name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct UnreadableNote {
    /// The file's id in the work.
    pub id: String,
    /// The file's name, without its ending.
    pub title: String,
}

/// The notes that are there and cannot be read.
pub(crate) fn unreadable_notes(work: &Directory, keys: &DecisionsConfig) -> Vec<UnreadableNote> {
    let folder = keys.kind(NOTE).map(|kind| kind.folder).unwrap_or_default();
    files_of(work, &folder)
        .into_iter()
        .filter_map(|path| {
            let id = path.to_string_lossy().into_owned();
            let read =
                read_text(work, &path).and_then(|source| entry_of(keys, NOTE, &id, &source, false));
            let title = path.file_stem()?.to_string_lossy().into_owned();
            read.is_none().then_some(UnreadableNote { id, title })
        })
        .collect()
}

fn first_free(work: &Directory, folder: &Path, title: &str) -> PathBuf {
    let stem = root_slug(title);
    let mut path = folder.join(format!("{stem}.md"));
    let mut suffix = 2;
    while work.has_name(&path).unwrap_or(false) {
        path = folder.join(format!("{stem}-{suffix}.md"));
        suffix += 1;
    }
    path
}

fn quoted(key: &str, value: &str) -> String {
    format!("{key}: {}", vivarium_core::quote(value))
}

/// What a new entry starts with.
#[derive(Default)]
pub(crate) struct NewEntry<'a> {
    /// The kind it is of.
    pub(crate) kind: &'a str,
    pub(crate) title: &'a str,
    /// The day it is made.
    pub(crate) date: &'a str,
    /// The branch it is about, when it is about one.
    pub(crate) about: Option<&'a str>,
    /// The conversation it was saved from, when it was.
    pub(crate) conversation: Option<&'a str>,
    /// Its text, when it already has one.
    pub(crate) body: &'a str,
}

/// The file of a new entry of `kind`.
fn new_file(
    keys: &DecisionsConfig,
    kind: &KindDef,
    title: &str,
    new: &NewEntry<'_>,
) -> Result<String, EngineError> {
    let mut lines = vec![quoted(&keys.notebook.date, new.date)];
    if let Some(about) = new.about.filter(|about| !about.is_empty()) {
        lines.push(quoted(&keys.notebook.about, about));
    }
    lines.extend(
        new.conversation
            .map(|conversation| quoted(CONVERSATION, conversation)),
    );
    if kind.id == DECISION {
        lines.push(format!("{}: decidida", keys.state));
    }
    let text = root_file(&RootSpec {
        kind: &kind.type_id,
        title,
        draft: false,
        lines,
        sources: Vec::new(),
        body: new.body,
    });
    if title.is_empty() {
        return with_front(&text, "title", "");
    }
    Ok(text)
}

/// The file with one key of its front matter set, or taken away when the value is empty, and nothing else touched.
pub(crate) fn with_front(source: &str, key: &str, value: &str) -> Result<String, EngineError> {
    let parts = split(source);
    let front = set(parts.front, key, value)?;
    Ok(format!("{}{front}{}", parts.bom, parts.body))
}

/// What a new entry's file is named after: its title, or, for a note that has only text, the first sentence of it.
fn name_for(new: &NewEntry<'_>, title: &str) -> Result<String, EngineError> {
    let name = match (title.is_empty(), new.kind == NOTE) {
        (false, _) => Some(title.to_owned()),
        (true, true) => vivarium_core::first_sentence(new.body)
            .or_else(|| (!new.body.trim().is_empty()).then(|| NOTE.to_owned())),
        (true, false) => None,
    };
    name.ok_or_else(|| EngineError::Invalid("an entry needs a title".to_owned()))
}

/// Writes a new entry through the store, at the first free name for its title.
pub(crate) fn create(
    store: &mut Store,
    work: &Directory,
    keys: &DecisionsConfig,
    new: &NewEntry<'_>,
) -> Result<NotebookEntry, EngineError> {
    let title = new.title.split_whitespace().collect::<Vec<_>>().join(" ");
    let name = name_for(new, &title)?;
    let kind = keys
        .kind(new.kind)
        .ok_or_else(|| EngineError::Invalid("unknown notebook kind".to_owned()))?;
    let text = new_file(keys, &kind, &title, new)?;
    let folder = Path::new(FOLDER).join(&kind.folder);
    loop {
        let path = first_free(work, &folder, &name);
        match store.create_inside(work, &path, text.as_bytes(), true) {
            Ok(()) => {
                let id = path.to_string_lossy().into_owned();
                return entry_of(keys, &kind.id, &id, &text, false)
                    .ok_or_else(|| EngineError::Invalid("the entry cannot be read".to_owned()));
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error.into()),
        }
    }
}

/// Writes a new entry with `lines` as its front matter and no text, at the first free name.
pub(crate) fn create_with(
    store: &mut Store,
    work: &Directory,
    keys: &DecisionsConfig,
    kind: &str,
    title: &str,
    lines: &[(&str, &str)],
) -> Result<PathBuf, EngineError> {
    let kind = keys
        .kind(kind)
        .ok_or_else(|| EngineError::Invalid("unknown notebook kind".to_owned()))?;
    let text = root_file(&RootSpec {
        kind: &kind.type_id,
        title,
        draft: false,
        lines: lines
            .iter()
            .map(|(key, value)| quoted(key, value))
            .collect(),
        sources: Vec::new(),
        body: "",
    });
    let folder = Path::new(FOLDER).join(&kind.folder);
    let path = first_free(work, &folder, title);
    store.create_inside(work, &path, text.as_bytes(), true)?;
    Ok(path)
}

fn set(front: &str, key: &str, value: &str) -> Result<String, EngineError> {
    let header = RootHeader::read(front).ok_or_else(unreadable)?;
    if value.is_empty() {
        return if header.text(key).is_none() {
            Ok(front.to_owned())
        } else {
            header.without(key).ok_or_else(unreadable)
        };
    }
    header.with_text(key, value).ok_or_else(unreadable)
}

fn unreadable() -> EngineError {
    EngineError::Invalid("the entry has front matter that cannot be edited".to_owned())
}

/// The file with the author's changes applied, and nothing else touched.
pub(crate) fn edited(
    keys: &DecisionsConfig,
    source: &str,
    edit: &NotebookEdit,
) -> Result<String, EngineError> {
    let parts = split(source);
    let mut front = parts.front.to_owned();
    let words = keys;
    let single = [
        ("title", edit.title.as_deref()),
        (words.decided_on.as_str(), edit.date.as_deref()),
        (words.decided_by.as_str(), edit.decided_by.as_deref()),
        (words.decision.as_str(), edit.decision.as_deref()),
        (words.replaces.as_str(), edit.replaces.as_deref()),
        (words.state.as_str(), edit.state.as_deref()),
        (keys.notebook.about.as_str(), edit.about.as_deref()),
    ];
    for (key, value) in single {
        if let Some(value) = value {
            let value = value.split_whitespace().collect::<Vec<_>>().join(" ");
            if key == "title" && value.is_empty() {
                return Err(EngineError::Invalid("an entry needs a title".to_owned()));
            }
            front = set(&front, key, &value)?;
        }
    }
    if let Some(phrases) = &edit.phrases {
        let phrases: Vec<String> = phrases
            .iter()
            .map(|phrase| phrase.split_whitespace().collect::<Vec<_>>().join(" "))
            .filter(|phrase| !phrase.is_empty())
            .collect();
        front = with_list(&front, &words.retired_phrases, &phrases).ok_or_else(unreadable)?;
    }
    let source = format!("{}{front}{}", parts.bom, parts.body);
    let body = split(&source).body.to_owned();
    Ok(
        match body_with(&body, edit.text.as_deref(), edit.media.as_deref()) {
            Some(body) => with_entry_text(&source, &body),
            None => source,
        },
    )
}

/// The kind of the entry this path holds, and whether it is a decision kept as a root.
fn entry_kind(
    work: &Directory,
    keys: &DecisionsConfig,
    id: &str,
) -> Result<(String, bool), EngineError> {
    match kind_of_path(keys, id) {
        Some(kind) => Ok((kind.id, false)),
        None if is_legacy(work, keys, id) => Ok((DECISION.to_owned(), true)),
        None => Err(EngineError::NotFound(id.to_owned())),
    }
}

/// A note she changed also says when.
fn stamped(kind: &str, now: &str, before: &str, next: String) -> Result<String, EngineError> {
    if next != before && kind == NOTE {
        with_front(&next, EDITED, now)
    } else {
        Ok(next)
    }
}

/// Saves the author's changes to an entry, when the file is still the one they saw.
pub(crate) fn save(
    store: &mut Store,
    work: &Directory,
    keys: &DecisionsConfig,
    id: &str,
    (base, now): (&str, &str),
    edit: &NotebookEdit,
) -> Result<NotebookEntry, EngineError> {
    let (kind, legacy) = entry_kind(work, keys, id)?;
    let path = Path::new(id);
    let bytes = work
        .read(path)
        .map_err(|_| EngineError::ExternalEditConflict)?;
    if store::hash(&bytes) != base {
        return Err(EngineError::ExternalEditConflict);
    }
    let source = String::from_utf8(bytes).map_err(|_| unreadable())?;
    let next = stamped(&kind, now, &source, edited(keys, &source, edit)?)?;
    if next != source {
        store
            .write_inside(work, path, next.as_bytes(), base)
            .map_err(crate::engine::refused)?;
    }
    entry_of(keys, &kind, id, &next, legacy)
        .ok_or_else(|| EngineError::Invalid("the entry cannot be read".to_owned()))
}

/// The bytes of a note of the notebook as they are saved, when they are the ones the author saw (`base`).
/// Only a file of the notebook itself goes: a decision kept as a root is deleted as a root.
pub(crate) fn removal(
    work: &Directory,
    keys: &DecisionsConfig,
    id: &str,
    base: &str,
) -> Result<Vec<u8>, EngineError> {
    kind_of_path(keys, id).ok_or_else(|| EngineError::NotFound(id.to_owned()))?;
    let bytes = work
        .read(Path::new(id))
        .map_err(|_| EngineError::NotFound(id.to_owned()))?;
    if store::hash(&bytes) != base {
        return Err(EngineError::ExternalEditConflict);
    }
    Ok(bytes)
}

/// Takes a note out of the notebook: its file goes, over the bytes the author saw, through the store.
pub(crate) fn delete(
    store: &mut Store,
    work: &Directory,
    keys: &DecisionsConfig,
    id: &str,
    base: &str,
) -> Result<(), EngineError> {
    let bytes = removal(work, keys, id, base)?;
    let change = store::Change {
        path: PathBuf::from(id),
        before: Some(bytes),
        after: None,
        permissions: None,
    };
    store
        .reorder(work, &[change])
        .map_err(crate::engine::refused)
}

fn is_legacy(work: &Directory, keys: &DecisionsConfig, id: &str) -> bool {
    root_sources(work).iter().any(|root| {
        root.id == id
            && RootHeader::read(split(root.seen()).front)
                .is_some_and(|header| header.text("type") == Some(keys.decision_type.as_str()))
    })
}

#[cfg(test)]
mod media_tests {
    use super::*;
    use crate::payload::MediaBlockKind;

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

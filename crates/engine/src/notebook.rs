//! The work's notebook: its working memory, kept apart from what the text names. A decision, a note on a
//! revision and whatever the kit adds (for narrative, who knows what) are entries, one Markdown file each.
//!
//! New entries live under `notebook/<kind>/`. A decision the author recorded as a root, under the
//! kit's decision folder in `roots/`, is read as a decision of the notebook and stays where it is.
//! Every write goes through the store.

pub(crate) mod api;
pub(crate) mod decisions;
mod media;
pub(crate) mod notes;
mod reading;
pub(crate) mod rewrites;
mod writing;

pub(crate) use reading::filed;
pub(crate) use reading::is_note;
pub(crate) use reading::kept_from_team;
pub(crate) use reading::listed;
pub(crate) use reading::newest_first;
pub(crate) use reading::read_entries;
pub(crate) use reading::read_team_entries;
pub(crate) use reading::unreadable_notes;
pub(crate) use writing::NewEntry;
pub(crate) use writing::create;
pub(crate) use writing::delete;
pub(crate) use writing::removal;
pub(crate) use writing::save;
pub(crate) use writing::with_front;

use std::path::Path;

use media::{media_in, take_apart};
use reading::entries_among;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vivarium_core::{RootHeader, split};
use writing::create_with;

use crate::kit::DecisionsConfig;
use crate::store;
use crate::text::payload::MediaBlockKind;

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
    pub file_kind: MediaBlockKind,
    /// The alt text of a picture, the caption of a sound or film.
    pub text: String,
    /// The path as the line writes it, relative to the entry's file.
    pub path: String,
    /// How many blocks of the text come before it.
    pub after: u32,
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

/// A note whose file cannot be read as one: its id and its file's name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct UnreadableNote {
    /// The file's id in the work.
    pub id: String,
    /// The file's name, without its ending.
    pub title: String,
}

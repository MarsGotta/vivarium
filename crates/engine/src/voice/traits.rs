//! What the domain knows of its traits.

use std::path::Path;

use vivarium_core::split;

use crate::base::error::EngineError;
use crate::base::reads;
use crate::kit::payload::TypeInfo;
use crate::kit::{self, VoiceKind};
use crate::store::layout::{self, VOICE};
use crate::store::{Directory, Stamp};
use crate::tree::{self, Node};
use crate::voice;
use crate::voice::payload::{
    VoiceChange, VoiceEvidence, VoiceMoved, VoicePending, VoiceQuote, VoiceToward, VoiceView,
};
use crate::writing::taken_back;

/// The most sentences a search for a passage hands back.
pub(crate) const SENTENCES: usize = 20;

/// Which of the two voices the author edits by hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VoicePart {
    /// How the author writes today.
    Current,
    /// What the author declares for the ideal voice.
    Ideal,
}

/// How often the author accepted voice comments of the chapter of `node` that touch the same passage,
/// counted from the decision log and the comments' labels.
pub(crate) fn evidence(
    work: &Path,
    nodes: &[Node],
    node: &Node,
    (quote, cut): (&str, Option<&str>),
) -> Option<VoiceEvidence> {
    let chapter = node.parent?;
    let folder = Directory::open(work).ok()?;
    let log = tree::decision_journal(&folder);
    let (mut accepted, mut decided) = (0, 0);
    let taken = taken_back::undone(&folder);
    for line in log.lines() {
        let entry: serde_json::Value = serde_json::from_str(line).unwrap_or_default();
        let Some(yes) = decided_as(&entry, &taken) else {
            continue;
        };
        let branch = entry["branch"].as_str().unwrap_or_default();
        let same_chapter = nodes
            .iter()
            .any(|other| other.id == branch && other.parent == Some(chapter));
        let said = entry["quote"].as_str().unwrap_or_default();
        let touches = touches(said, quote, cut);
        if same_chapter
            && touches
            && comment_is_voice(
                work,
                branch,
                entry["commentId"].as_str().unwrap_or_default(),
            )
        {
            decided += 1;
            accepted += u32::from(yes);
        }
    }
    (decided > 0).then(|| VoiceEvidence {
        accepted,
        decided,
        level: TypeInfo::from(&nodes[chapter].level),
        number: nodes[chapter].number,
    })
}

/// Whether the entry is a comment she accepted or one she rejected; nothing for any other, nor for an
/// acceptance she took back, which says nothing about her voice.
pub(crate) fn decided_as(
    entry: &serde_json::Value,
    taken: &std::collections::BTreeSet<String>,
) -> Option<bool> {
    match entry["kind"].as_str()? {
        "rejectComment" => Some(false),
        "acceptComment" => {
            let back = taken_back::id_of(entry).is_some_and(|id| taken.contains(id));
            (!back).then_some(true)
        }
        _ => None,
    }
}

/// Whether a decided comment's quote is about the same passage as the proposal: its cut when it has one,
/// otherwise the quote itself.
pub(crate) fn touches(said: &str, quote: &str, cut: Option<&str>) -> bool {
    !said.is_empty()
        && cut.map_or_else(
            || said.contains(quote) || quote.contains(said),
            |cut| said.contains(cut),
        )
}

/// Whether the comment of a branch has the voice label.
pub(crate) fn comment_is_voice(work: &Path, branch: &str, id: &str) -> bool {
    reads::read_to_string(work.join(".vivarium/leaves").join(format!("{branch}.json")))
        .ok()
        .and_then(|source| serde_json::from_str::<serde_json::Value>(&source).ok())
        .is_some_and(|leaves| {
            leaves["comments"].as_array().is_some_and(|comments| {
                comments
                    .iter()
                    .any(|comment| comment["id"] == id && comment["label"] == "voz")
            })
        })
}

pub(crate) fn work_id(work: &Path) -> String {
    layout::folder_name(work)
}

/// Where a branch sits, written whole in the author's voice files: the screens name it as the rest of the app does.
pub(crate) fn place(nodes: &[Node], index: usize) -> String {
    let mut trail = vec![&nodes[index]];
    let mut at = nodes[index].parent;
    while let Some(parent) = at {
        trail.push(&nodes[parent]);
        at = nodes[parent].parent;
    }
    trail.reverse();
    trail
        .iter()
        .map(|node| node.compact_label())
        .collect::<Vec<_>>()
        .join(" · ")
}

pub(crate) fn missing() -> EngineError {
    EngineError::Invalid("the published branch or its close is no longer available".to_owned())
}

/// Why a proposal to the voice is refused before it is recorded, if it is.
pub(crate) fn check_proposal(
    known: &VoiceView,
    toward: VoiceToward,
    text: &str,
    replaces: Option<&str>,
) -> Result<(), EngineError> {
    let refuse = |why: &str| Err(EngineError::Invalid(why.to_owned()));
    if known.blocked {
        return refuse("a work already uses the folder name of the voice");
    }
    if toward == VoiceToward::Ideal && !known.polish {
        return refuse("polish is off, so nothing is proposed toward the ideal voice");
    }
    let names = || known.kinds.iter().flat_map(|kind| kind.items.iter());
    if replaces.is_some_and(|old| !names().any(|item| item.name == old)) {
        return refuse("there is no trait of that name to change");
    }
    let repeated = replaces.is_none() && names().any(|item| item.name == text.trim());
    if toward == VoiceToward::Current && repeated {
        return refuse("that trait is already in the current voice");
    }
    Ok(())
}

/// Where one voice's skill goes and what it says. One voice goes where she chose. Several go side by
/// side there, one file for each kind of writing that has a voice, named after the chosen file and the kind.
pub(crate) fn skill_file(
    author: &str,
    target: &Path,
    several: Option<&VoiceKind>,
    current: &str,
    log: Option<&str>,
) -> (std::path::PathBuf, String) {
    let Some(kind) = several else {
        return (
            target.to_path_buf(),
            voice::skill_text(author, None, current, log),
        );
    };
    let stem = target
        .file_stem()
        .map_or_else(String::new, |stem| stem.to_string_lossy().into_owned());
    let extension = target
        .extension()
        .map_or_else(|| "md".to_owned(), |ext| ext.to_string_lossy().into_owned());
    let text = voice::skill_text(author, Some((&kind.id, &kind.name)), current, log);
    (
        target.with_file_name(format!("{stem}-{}.{extension}", kind.id)),
        text,
    )
}

/// Whether `target` names a file in a folder that exists and is not inside the space.
pub(crate) fn saved_outside(root: &Path, target: &Path) -> bool {
    let parent = target
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .and_then(|parent| std::fs::canonicalize(parent).ok());
    parent.is_some_and(|parent| !parent.starts_with(root)) && target.file_name().is_some()
}

/// A kind of writing, what its voice says today and the log.
pub(crate) type ExportedVoice<'a> = (&'a VoiceKind, String, Option<String>);

pub(crate) fn known_kind(id: &str) -> Result<&'static VoiceKind, EngineError> {
    kit::registry()
        .iter()
        .map(|data| &data.voice)
        .find(|known| known.id == id)
        .ok_or_else(|| EngineError::NotFound(id.to_owned()))
}

/// The folders of the space that are works, in name order.
pub(crate) fn work_folders(root: &Path) -> Vec<std::path::PathBuf> {
    let Ok(entries) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    let mut works: Vec<_> = entries
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .map(|entry| entry.path())
        .filter(|path| path.join("index.md").is_file())
        .collect();
    works.sort();
    works
}

/// The link a voice file keeps to a part of a work of the space.
pub(crate) fn part_link(work_id: &str, branch_id: &str) -> String {
    format!("../../{work_id}/{branch_id}")
}

/// What happened to a passage a part no longer says.
pub(crate) fn moved(file: &Path, source: &str, text: &str) -> Option<VoiceMoved> {
    let sentences = vivarium_core::sentences_of(source);
    let said = vivarium_core::shown_words(text);
    let whole = vivarium_core::shown_words(&sentences.join(" "));
    if whole.contains(&said) || vivarium_core::shown_words(split(source).body).contains(&said) {
        return None;
    }
    Some(VoiceMoved {
        at: Stamp::of(file).ok()?.seconds(),
        sentence: vivarium_core::closest_sentence(&sentences, text),
    })
}

/// A voice proposal of a close, still to decide, as Tu voz shows it.
pub(crate) struct Waiting<'a> {
    pub(crate) work: &'a Path,
    pub(crate) nodes: &'a [Node],
    pub(crate) node: &'a Node,
    /// The proposal's id, the trait as it would be and the words it comes from.
    pub(crate) id: &'a str,
    pub(crate) text: &'a str,
    pub(crate) quote: &'a str,
    pub(crate) change: &'a VoiceChange,
}

impl Waiting<'_> {
    /// Without what the voice says now of the trait it changes, which [`tell_replaced`] adds.
    pub(crate) fn view(&self) -> VoicePending {
        let change = self.change;
        let closed = self
            .node
            .parent
            .map_or(self.node, |parent| &self.nodes[parent]);
        let mut quotes = vec![VoiceQuote {
            quote: self.quote.to_owned(),
            cut: change.cut.clone(),
        }];
        quotes.extend(change.also.iter().cloned());
        let at = self.nodes.iter().position(|node| node.id == self.node.id);
        VoicePending {
            work_id: layout::folder_name(self.work),
            branch_id: self.node.id.clone(),
            id: self.id.to_owned(),
            toward: change.toward,
            text: self.text.to_owned(),
            quote: self.quote.to_owned(),
            cut: change.cut.clone(),
            evidence: evidence(
                self.work,
                self.nodes,
                self.node,
                (self.quote, change.cut.as_deref()),
            ),
            how: change.how.clone(),
            replaces: change.replaces.clone(),
            replaced_how: String::new(),
            quotes,
            agent: change.agent.clone(),
            level: TypeInfo::from(&closed.level),
            number: closed.number,
            place: at.map_or_else(String::new, |at| tree::code_label(self.nodes, at)),
            kind: change.kind.clone(),
            toward_declared: false,
        }
    }
}

/// Says what the trait a proposal changes says now, and whether changing it goes toward what she
/// declares: she wants to change it and there is an ideal voice.
pub(crate) fn tell_replaced(root: &Path, pending: &mut VoicePending) {
    let read = |role: &str| {
        let file = format!("{}.md", pending.kind);
        reads::read_to_string(root.join(VOICE).join(role).join(file)).unwrap_or_default()
    };
    let Some(name) = &pending.replaces else {
        return;
    };
    let found = vivarium_core::trait_items(&read("current"))
        .into_iter()
        .find(|found| found.item.name == *name);
    if let Some(found) = found {
        let declared = !vivarium_core::declared(&read("ideal")).is_empty();
        pending.toward_declared = found.item.change && declared;
        pending.replaced_how = found.item.how;
    }
}

/// For each chapter with published parts, in order: its node and how often `cut` is in those parts,
/// whose files `text` gives.
pub(crate) fn chapter_counts<'a>(
    kit: &vivarium_core::Kit,
    nodes: &[Node],
    cut: &str,
    text: impl Fn(usize) -> Option<&'a str>,
) -> Option<Vec<(usize, u32)>> {
    let owners = tree::group_owners(nodes);
    let mut chapters: Vec<(usize, u32)> = Vec::new();
    for (index, _) in nodes
        .iter()
        .enumerate()
        .filter(|(_, node)| kit.is_publishable(&node.level.id) && node.firm)
    {
        let body = split(text(index)?).body;
        let count = u32::try_from(vivarium_core::occurrences(body, cut)).ok()?;
        // A text that no group holds is its own group: nothing aborts for lacking a parent.
        let parent = owners[index].unwrap_or(index);
        match chapters
            .last_mut()
            .filter(|(chapter, _)| *chapter == parent)
        {
            Some((_, total)) => *total += count,
            None => chapters.push((parent, count)),
        }
    }
    Some(chapters)
}

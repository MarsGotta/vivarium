//! What the phone keeps of what was decided on it, for the Mac to write down.

use std::io;
use std::path::Path;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::base::error::EngineError;
use crate::base::trouble_log::Heeded;
use crate::base::who::CommentAuthor;
use crate::language::IgnoreEdit;
use crate::phone::rounds::relative;
use crate::store::places::moved_path;
use crate::store::{self, Action, Decision};
use crate::team::review::{SecondReadingSkip, SecondReadingTrigger};
use crate::tree::draft::RootIdeaCard;
use crate::writing::comments::{self, Comment, CommentAction, CommentStatus, Review};

/// What she decided in the conversation that started a tree on the phone, as the Mac's record is to hold it.
#[derive(Clone, Debug, Deserialize, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TreeRecord {
    /// The work's folder.
    pub work_id: String,
    /// When she created the tree: the date the work's decision log gives its lines.
    pub date: String,
    /// The roots she accepted or discarded, in the conversation's order.
    pub roots: Vec<RootIdeaCard>,
}

/// One thing she did on the phone that the Mac's record is to hold.
#[derive(Clone, Debug, Deserialize, Serialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum PhoneRecord {
    /// A decision on a review card (accepted, rejected or resolved), as the card stood once she took it.
    Card {
        /// The part's file in the space.
        path: String,
        /// The day of the decision.
        date: String,
        /// The card as she left it.
        comment: Comment,
        /// What the proposal said before she changed its words, when she did.
        proposed: Option<String>,
    },
    /// A card's record removed.
    Deleted {
        /// The part's file in the space.
        path: String,
        /// The day she removed it.
        date: String,
        /// The card.
        id: String,
        /// The words it was about.
        quote: String,
    },
    /// The norm check of a part ran.
    Check {
        /// The part's file in the space.
        path: String,
        /// The day it ran.
        date: String,
        /// How many slips it found.
        warnings: u32,
    },
    /// A word or a name left alone in a work, or marked again.
    Ignore {
        /// The work.
        work_id: String,
        /// What she did.
        edit: IgnoreEdit,
    },
    /// She went on without the second reading of a part.
    Unread {
        /// The part's file in the space.
        path: String,
        /// The day.
        date: String,
        /// Why there was none.
        reason: SecondReadingSkip,
        /// What made the app offer it.
        trigger: SecondReadingTrigger,
    },
    /// An alias kept where it is in Salud.
    KeepAlias {
        /// The work.
        work_id: String,
        /// The alias.
        alias: String,
    },
}

impl PhoneRecord {
    /// The record says the place its part, or its work, has now.
    pub(crate) fn goes_by(&mut self, from: &str, to: &str) -> bool {
        let at = match self {
            Self::Card { path, .. }
            | Self::Deleted { path, .. }
            | Self::Check { path, .. }
            | Self::Unread { path, .. } => path,
            Self::Ignore { work_id, .. } | Self::KeepAlias { work_id, .. } => work_id,
        };
        moved_path(at, from, to).is_some_and(|now| {
            *at = now;
            true
        })
    }

    /// The part's file the record is about, for the ones that are about a part.
    pub(crate) fn path(&self) -> Option<&str> {
        match self {
            Self::Card { path, .. }
            | Self::Deleted { path, .. }
            | Self::Check { path, .. }
            | Self::Unread { path, .. } => Some(path),
            Self::Ignore { .. } | Self::KeepAlias { .. } => None,
        }
    }

    /// The work the record is about.
    pub(crate) fn work(&self) -> &str {
        match self {
            Self::Ignore { work_id, .. } | Self::KeepAlias { work_id, .. } => work_id,
            _ => self
                .path()
                .and_then(|path| path.split_once('/'))
                .map_or("", |(work, _)| work),
        }
    }
}

/// The most records that wait on the phone; past it the oldest go first, as the queue's own.
pub(crate) const KEPT: usize = 2_000;

/// The longest text a record carries.
pub(crate) const MAX_TEXT: usize = 64 * 1024;

/// Held while the phone reads and writes what waits for the Mac's record.
pub(crate) static WAITING: Mutex<()> = Mutex::new(());

/// What a decision on a card comes to for the Mac's record: read before the action (for a removal, the words the card was about),
/// and made a record after it from the card as she left it.
pub(crate) enum CardAsk {
    Decided {
        id: String,
        proposed: Option<String>,
    },
    Deleted {
        id: String,
        quote: String,
    },
}

impl CardAsk {
    /// What to keep of an action on a card; nothing for a note she writes, which travels itself.
    pub(crate) fn of(action: &CommentAction, review: &Review) -> Option<Self> {
        match action {
            CommentAction::Note { .. } => None,
            CommentAction::Delete { id } => Some(Self::Deleted {
                id: id.clone(),
                quote: review.comment(id)?.quote.clone(),
            }),
            CommentAction::Resolve { id } | CommentAction::Reject { id, .. } => {
                Some(Self::Decided {
                    id: id.clone(),
                    proposed: None,
                })
            }
            CommentAction::Accept {
                id,
                proposal,
                replacement,
                ..
            } => Some(Self::Decided {
                id: id.clone(),
                proposed: replacement
                    .as_ref()
                    .filter(|words| *words != proposal)
                    .map(|_| proposal.clone()),
            }),
        }
    }

    /// The record of what she did, once the card stands decided or removed.
    pub(crate) fn record(self, path: String, date: &str, review: &Review) -> Option<PhoneRecord> {
        match self {
            Self::Decided { id, proposed } => {
                let comment = review.comment(&id)?.clone();
                (comment.status != CommentStatus::Open).then(|| PhoneRecord::Card {
                    path,
                    date: date.to_owned(),
                    comment,
                    proposed,
                })
            }
            Self::Deleted { id, quote } => {
                review.comment(&id).is_none().then(|| PhoneRecord::Deleted {
                    path,
                    date: date.to_owned(),
                    id,
                    quote,
                })
            }
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub(crate) struct Waiting {
    pub(crate) id: String,
    pub(crate) record: PhoneRecord,
}

pub(crate) fn waiting(root: &Path) -> io::Result<Vec<Waiting>> {
    store::phone_record(root, store::RECORDS)
}

/// What waits, about to be added to: a list that cannot be read is put aside first.
pub(crate) fn waiting_to_add(root: &Path) -> io::Result<Vec<Waiting>> {
    store::phone_record_anew(root, store::RECORDS)
}

pub(crate) fn keep(root: &Path, waiting: &[Waiting]) -> Result<(), EngineError> {
    let bytes = serde_json::to_vec_pretty(waiting).map_err(|e| EngineError::Io(e.to_string()))?;
    store::set_phone_file(root, store::RECORDS, &bytes)
        .map_err(|e| EngineError::SaveFailed(e.to_string()))
}

/// The part of a path in the space: its work and the part's file inside it.
pub(crate) fn part_of(path: &str) -> Option<(&str, &str)> {
    relative(path).filter(|_| path.ends_with(".md"))?;
    path.split_once('/')
}

/// Whether a date is a day or a clock's text, as the engine gives one.
pub(crate) fn day(date: &str) -> bool {
    !date.is_empty()
        && date.len() <= 64
        && date
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | ':' | '.' | '+'))
}

pub(crate) fn short(text: &str) -> bool {
    text.len() <= MAX_TEXT
}

/// Whether a decision on a card is one the Mac writes: a day, a card she decided, its texts within bounds.
pub(crate) fn sound_card(date: &str, comment: &Comment, proposed: Option<&str>) -> bool {
    day(date)
        && comment.status != CommentStatus::Open
        && short(&comment.quote)
        && short(&comment.rationale)
        && comment.proposal.as_deref().is_none_or(short)
        && proposed.is_none_or(short)
}

/// Whether a record that came from the phone is one the Mac writes: plain paths and dates, texts within bounds.
pub(crate) fn sound(record: &PhoneRecord) -> bool {
    if !record.path().is_none_or(|path| part_of(path).is_some()) {
        return false;
    }
    match record {
        PhoneRecord::Card {
            date,
            comment,
            proposed,
            ..
        } => sound_card(date, comment, proposed.as_deref()),
        PhoneRecord::Deleted {
            date, id, quote, ..
        } => day(date) && id.len() <= 64 && short(quote),
        PhoneRecord::Check { date, .. } | PhoneRecord::Unread { date, .. } => day(date),
        PhoneRecord::Ignore { work_id, .. } | PhoneRecord::KeepAlias { work_id, .. } => {
            !work_id.is_empty() && !work_id.contains('/')
        }
    }
}

/// Writes a record about a part: a decision on a card with the desktop's own records, a removal or a check as their lines.
pub(crate) fn part_record(
    store: &mut store::Store,
    work: &Path,
    branch: &str,
    record: PhoneRecord,
) -> Result<bool, EngineError> {
    let line = |decision: &Decision<'_>| {
        serde_json::to_string(decision)
            .map(|line| format!("{line}\n"))
            .map_err(|e| EngineError::Io(e.to_string()))
    };
    match record {
        PhoneRecord::Card {
            date,
            comment,
            proposed,
            ..
        } => comments::record_card(store, work, branch, &date, comment, proposed),
        PhoneRecord::Deleted {
            date, id, quote, ..
        } => {
            let action = Action::DeleteComment {
                comment_id: &id,
                quote: &quote,
                decided_by: CommentAuthor::Author,
            };
            let written = line(&Decision {
                date: &date,
                branch,
                action,
            })?;
            Ok(store.append_decision_lines(work, &written)?)
        }
        PhoneRecord::Check { date, warnings, .. } => {
            let norm_warnings = usize::try_from(warnings).unwrap_or(usize::MAX);
            let action = Action::Check {
                norm_warnings,
                consistency: false,
            };
            store.append_decision(
                work,
                &Decision {
                    date: &date,
                    branch,
                    action,
                },
            )?;
            Ok(true)
        }
        _ => Err(EngineError::Invalid("not a record of a part".to_owned())),
    }
}

/// Whether a record can go: its part is on the Mac and no note of it waits for her choice.
pub(crate) fn record_waits(root: &Path, record: &PhoneRecord) -> bool {
    let Some(path) = record.path() else {
        return false;
    };
    let held = store::phone_record::<Vec<serde_json::Value>>(root, store::NOTE_CONFLICTS);
    // Not knowing what waits for her, the record waits too.
    let Some(held) = held.noted("device", "held-notes-unreadable") else {
        return true;
    };
    !store::phone_base(root).files.contains_key(path)
        || held.iter().any(|item| item["path"] == path)
}

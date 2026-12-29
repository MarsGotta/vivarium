//! What she does on the phone that the desktop keeps in a work's hidden files, carried to the Mac's record as the tree's decisions are
//! (`phone_tree_record.rs`): her decisions on review cards (with the outcome and the correction the lessons read), a norm check that
//! ran, a word or a name she leaves alone and an alias she keeps in Salud. The phone keeps each, in the order she did them, with an
//! id of its own, in `.vivarium/phone/records.json` (it never travels); a sync sends them after the notes they refer to, and the
//! Mac's engine writes each with the desktop's own functions, once.

use crate::trouble_log::Heeded;
use std::path::Path;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use super::phone_ai::{guard, refusal, remember, seen};
use super::{Engine, Moment, lock};
use crate::comments::{self, Comment, CommentAction, CommentAuthor, CommentStatus, Review};
use crate::error::EngineError;
use crate::hub::Session;
use crate::language::IgnoreEdit;
use crate::mac_ai::{AiCall, AiContext, AiReply};
use crate::second_reading::{SecondReadingSkip, SecondReadingTrigger};
use crate::store::{self, Action, Decision, Directory};
use crate::sync::{moved_path, relative};

/// The most records that wait on the phone; past it the oldest go first, as the queue's own.
const KEPT: usize = 2_000;
/// The longest text a record carries.
const MAX_TEXT: usize = 64 * 1024;

/// Held while the phone reads and writes what waits for the Mac's record.
static WAITING: Mutex<()> = Mutex::new(());

/// One thing she did on the phone that the Mac's record is to hold.
#[derive(Clone, Debug, Deserialize, Serialize)]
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
    fn goes_by(&mut self, from: &str, to: &str) -> bool {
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
    fn path(&self) -> Option<&str> {
        match self {
            Self::Card { path, .. }
            | Self::Deleted { path, .. }
            | Self::Check { path, .. }
            | Self::Unread { path, .. } => Some(path),
            Self::Ignore { .. } | Self::KeepAlias { .. } => None,
        }
    }

    /// The work the record is about.
    fn work(&self) -> &str {
        match self {
            Self::Ignore { work_id, .. } | Self::KeepAlias { work_id, .. } => work_id,
            _ => self
                .path()
                .and_then(|path| path.split_once('/'))
                .map_or("", |(work, _)| work),
        }
    }
}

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
struct Waiting {
    id: String,
    record: PhoneRecord,
}

fn waiting(root: &Path) -> Vec<Waiting> {
    // A missing or damaged file is nothing waiting, as for the phone's other lists.
    serde_json::from_slice(&store::phone_file(root, store::RECORDS)).unwrap_or_default()
}

fn keep(root: &Path, waiting: &[Waiting]) -> Result<(), EngineError> {
    let bytes = serde_json::to_vec_pretty(waiting).map_err(|e| EngineError::Io(e.to_string()))?;
    store::set_phone_file(root, store::RECORDS, &bytes)
        .map_err(|e| EngineError::SaveFailed(e.to_string()))
}

fn settle(root: &Path, id: &str) {
    let _waiting = guard(&WAITING);
    let mut left = waiting(root);
    left.retain(|item| item.id != id);
    // Not written now, it is sent again and the Mac, which knows its id, writes nothing twice.
    keep(root, &left).noted("device", "records-not-kept");
}

/// The part of a path in the space: its work and the part's file inside it.
fn part_of(path: &str) -> Option<(&str, &str)> {
    relative(path).filter(|_| path.ends_with(".md"))?;
    path.split_once('/')
}

/// Whether a date is a day or a clock's text, as the engine gives one.
fn day(date: &str) -> bool {
    !date.is_empty()
        && date.len() <= 64
        && date
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | ':' | '.' | '+'))
}

fn short(text: &str) -> bool {
    text.len() <= MAX_TEXT
}

/// Whether a decision on a card is one the Mac writes: a day, a card she decided, its texts within bounds.
fn sound_card(date: &str, comment: &Comment, proposed: Option<&str>) -> bool {
    day(date)
        && comment.status != CommentStatus::Open
        && short(&comment.quote)
        && short(&comment.rationale)
        && comment.proposal.as_deref().is_none_or(short)
        && proposed.is_none_or(short)
}

/// Whether a record that came from the phone is one the Mac writes: plain paths and dates, texts within bounds.
fn sound(record: &PhoneRecord) -> bool {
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

// ---------------------------------------------------------------------------------------------------------------------
// The phone
// ---------------------------------------------------------------------------------------------------------------------

impl Engine {
    /// What waits for the Mac's record goes by the place its part, or its work, has now.
    pub(super) fn records_go_by(root: &Path, from: &str, to: &str) {
        {
            let _waiting = guard(&WAITING);
            let mut all = waiting(root);
            let mut moved = false;
            for item in &mut all {
                moved |= item.record.goes_by(from, to);
            }
            if moved {
                keep(root, &all).noted("device", "records-not-kept");
            }
        }
        Self::tree_records_go_by(root, from, to);
    }

    /// Keeps what she did for the Mac's record, on the phone only. It is a courtesy to the Mac's record: what she did stands whatever
    /// happens here.
    pub(crate) fn keep_record(&self, record: PhoneRecord) {
        if !self.phone {
            return;
        }
        let (Ok(root), Ok(id)) = (self.root(), crate::random::uuid()) else {
            return;
        };
        let _waiting = guard(&WAITING);
        let mut all = waiting(&root);
        all.push(Waiting { id, record });
        if all.len() > KEPT {
            all.drain(..all.len() - KEPT);
        }
        keep(&root, &all).noted("device", "records-not-kept");
    }

    /// What an action on a card will come to for the Mac's record, read before it is taken; nothing off the phone.
    pub(crate) fn card_asked(&self, action: &CommentAction, review: &Review) -> Option<CardAsk> {
        if self.phone {
            CardAsk::of(action, review)
        } else {
            None
        }
    }

    /// Keeps what she decided on a card for the Mac's record, once the card stands decided or removed.
    pub(crate) fn keep_card(
        &self,
        asked: Option<CardAsk>,
        path: String,
        date: &str,
        review: &Review,
    ) {
        if let Some(record) = asked.and_then(|asked| asked.record(path, date, review)) {
            self.keep_record(record);
        }
    }

    /// Whether a record can go: its part is on the Mac and no note of it waits for her choice.
    fn record_waits(root: &Path, record: &PhoneRecord) -> bool {
        let Some(path) = record.path() else {
            return false;
        };
        let held = serde_json::from_slice::<Vec<serde_json::Value>>(&store::phone_file(
            root,
            store::NOTE_CONFLICTS,
        ))
        .unwrap_or_default();
        !store::phone_base(root).files.contains_key(path)
            || held.iter().any(|item| item["path"] == path)
    }

    /// Carries what waits, oldest first, after the notes went. A record leaves only when the Mac says it is in its record; one whose
    /// work is gone from the phone has nothing to carry. Nothing here fails the sync. Says how many went.
    pub(super) async fn carry_records(&self, root: &Path, session: &mut Session) -> u32 {
        let mut carried = 0;
        for item in waiting(root) {
            if lock(&self.state).work(item.record.work()).is_err() {
                settle(root, &item.id);
                continue;
            }
            if Self::record_waits(root, &item.record) {
                continue;
            }
            let call = AiCall::Record {
                id: item.id.clone(),
                record: item.record,
            };
            match session.ai(call).await {
                Ok(AiReply::Recorded { .. }) => {
                    settle(root, &item.id);
                    carried += 1;
                }
                Ok(_) => {}
                Err(_) => break,
            }
        }
        carried
    }

    /// What follows the merge of the texts on the same connection, in order: the notes, then what she decided on them and the other
    /// records, then the conversations of new trees. Says how many parts' notes were taken in and how many records went.
    pub(super) async fn after_merge(
        &self,
        root: &Path,
        session: &mut Session,
        sync: &str,
    ) -> (u32, u32) {
        let notes = match self.exchange_notes(root, session, sync).await {
            Ok(notes) => {
                // Nothing of this sync is left to ask the Mac about.
                super::phone_sync::forget_offer(root).noted("device", "offer-not-forgotten");
                notes
            }
            Err(notes) => notes,
        };
        if notes > 0 {
            self.arrived();
        }
        let records = self.carry_records(root, session).await;
        let trees = self.carry_tree_records(root, session).await;
        (notes, records + trees)
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// The Mac
// ---------------------------------------------------------------------------------------------------------------------

impl Engine {
    /// Writes one record of the phone with the desktop's own functions, once for each of the phone's ids.
    pub(super) fn phone_record(
        &self,
        context: &AiContext<'_>,
        id: &str,
        record: PhoneRecord,
    ) -> AiReply {
        let _starting = guard(&self.phone_ai.starting);
        if seen(context.folder, id).is_some() {
            return AiReply::Recorded { repeated: true };
        }
        if !sound(&record) {
            return AiReply::refused("invalid");
        }
        match self.write_record(record) {
            Ok(wrote) => {
                remember(context.folder, id, "record");
                if wrote {
                    self.version(Moment::Now);
                }
                AiReply::Recorded { repeated: !wrote }
            }
            Err(error) => refusal(&error),
        }
    }

    fn write_record(&self, record: PhoneRecord) -> Result<bool, EngineError> {
        match record {
            PhoneRecord::Ignore { work_id, edit } => {
                self.ignore_spelling(&work_id, edit)?;
                Ok(true)
            }
            PhoneRecord::KeepAlias { work_id, alias } => {
                self.keep_alias(&work_id, &alias)?;
                Ok(true)
            }
            PhoneRecord::Unread {
                path,
                reason,
                trigger,
                ..
            } => {
                let (work, branch) =
                    part_of(&path).ok_or_else(|| EngineError::Invalid(path.clone()))?;
                self.record_unread(work, branch, (reason, trigger))?;
                Ok(true)
            }
            in_part => self.write_part_record(in_part),
        }
    }

    /// Writes a record about a part in its work's decision log, as the desktop writes it, under the work's review lock.
    fn write_part_record(&self, record: PhoneRecord) -> Result<bool, EngineError> {
        let path = record.path().unwrap_or_default().to_owned();
        let (work_id, branch) = part_of(&path).ok_or_else(|| EngineError::Invalid(path.clone()))?;
        let mut state = lock(&self.state);
        let work = state.work(work_id)?;
        let _files = store::review::lock_at(&Directory::open(&work)?)?;
        part_record(&mut state.store, &work, branch, record)
    }
}

/// Writes a record about a part: a decision on a card with the desktop's own records, a removal or a check as their lines.
fn part_record(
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

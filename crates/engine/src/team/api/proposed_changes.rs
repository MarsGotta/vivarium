//! Accepting a card of changes. Each change goes through the engine function its screen calls, after its
//! target is looked at again: when one says something else than when it was proposed, nothing of the card
//! is written and it says which. The changes of a card are then applied in order.

use std::collections::BTreeMap;
use std::path::Path;

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::base::who::CommentAuthor;
use crate::engine::Engine;
use crate::kit::templates::{root_type, root_types_of};
use crate::publishing::deliveries::{DeliveryChange, DeliveryMove};
use crate::roots;
use crate::roots::property_views::PropertyChange;
use crate::store::{self, Action, Decision, Directory, Moment, Store};
use crate::team::chat::{self, ChatAction, ChatDecision, Conversation};
use crate::team::proposals::{
    At, ChangeBlock, ChangeCard, ChangeItem, DELIVERY, Looker, NewProperty, OUTLINE, PartEdit,
    ProposedChange, RootEdit, Said, Taken, names_of, only_written, remember, revision,
    spread_files,
};
use crate::tree::Locations;
use crate::writing::open_part::Open;
use crate::writing::point_of_view::{self, teller_path};

fn stored(work: &Directory, conversation: &str) -> Result<Conversation, EngineError> {
    let file = chat::file(work, conversation)?;
    chat::load(&file, conversation)
}

pub(crate) fn card_of(
    work: &Directory,
    (conversation, card): At<'_>,
) -> Result<ChangeCard, EngineError> {
    stored(work, conversation)?
        .card(card)
        .cloned()
        .ok_or_else(|| EngineError::NotFound(card.to_owned()))
}

/// The changes of the card that wait, each with its place and with her words when she rewrote them.
fn waiting_with(card: &ChangeCard, words: &[Option<String>]) -> Vec<(usize, ChangeItem)> {
    let open = card.items.iter().enumerate();
    open.filter(|(_, item)| item.status == ChatDecision::Open)
        .map(|(index, item)| {
            let mut wanted = item.clone();
            let edited = words.get(index).and_then(Option::as_deref);
            if let (Some(text), Some(place)) = (edited, wanted.change.words()) {
                text.clone_into(place);
            }
            (index, wanted)
        })
        .collect()
}

impl Engine {
    pub(crate) fn decide_changes(
        &self,
        work_id: &str,
        work: &Directory,
        at: At<'_>,
        action: ChatAction,
    ) -> Result<Conversation, EngineError> {
        let _one = lock(&self.applying);
        let card = card_of(work, at)?;
        if card.waits() {
            match action {
                ChatAction::Apply { shown, words } if *shown == card => {
                    self.apply_card(work_id, work, at, &words)?;
                }
                ChatAction::Reject { reason } => {
                    self.reject_card(work, at, reason.as_deref())?;
                }
                _ => return Err(EngineError::ExternalEditConflict),
            }
        }
        self.version(Moment::Now);
        self.refresh_mentions(work.path(), work_id);
        Ok(stored(work, at.0)?.followed(&chat::moves(work)))
    }

    /// Makes every change that waits, in order. None is made when one of them no longer fits: the card
    /// then says which.
    fn apply_card(
        &self,
        work_id: &str,
        work: &Directory,
        at: At<'_>,
        words: &[Option<String>],
    ) -> Result<(), EngineError> {
        let card = card_of(work, at)?;
        let wanted = waiting_with(&card, words);
        let blocked = self.no_longer_fit(work, &card, &wanted)?;
        if blocked.iter().any(Option::is_some) {
            return self.on_card(work, at, |card| {
                for ((index, mut item), blocked) in wanted.into_iter().zip(blocked) {
                    item.blocked = blocked;
                    card.items[index] = item;
                }
            });
        }
        for (index, wanted) in wanted {
            // The card keeps what was proposed; what is made is that, about the parts where they are now.
            let made = moved_since(&wanted, &chat::moves(work))?;
            let applied = self.apply_item(work_id, work, &card.undo_key(index), &made);
            let stopped = applied.is_err();
            self.keep_item(work, at, index, wanted, applied)?;
            if stopped {
                break;
            }
        }
        Ok(())
    }

    /// Why each change that waits cannot be made, for those that cannot: looked at in order over the work
    /// before any is made, as when they were proposed, and with her words for what she rewrote.
    fn no_longer_fit(
        &self,
        work: &Directory,
        card: &ChangeCard,
        wanted: &[(usize, ChangeItem)],
    ) -> Result<Vec<Option<ChangeBlock>>, EngineError> {
        let types = root_types_of(work.path());
        let kit = self.work_kit(work.path());
        let mut proposed = Looker::new(work, &kit, &types);
        let rewritten = wanted
            .iter()
            .any(|(index, one)| one.change != card.items[*index].change);
        let mut hers = rewritten.then(|| Looker::new(work, &kit, &types));
        let moves = chat::moves(work);
        let look = |(index, one): &(usize, ChangeItem)| {
            let item = &card.items[*index];
            let change = item.change.followed(&moves)?;
            let looked = proposed.look(&change).map_err(|refusal| refusal.block);
            let written = one.change.followed(&moves)?;
            let hers = hers.as_mut().map(|hers| hers.look(&written));
            let theirs = looked.and_then(|looked| {
                (looked.seen == item.seen)
                    .then_some(())
                    .ok_or(ChangeBlock::Changed)
            });
            Ok(theirs
                .err()
                .or_else(|| hers.and_then(Result::err).map(|refusal| refusal.block)))
        };
        wanted.iter().map(look).collect()
    }

    /// Makes one change, and says how it can be taken back, or why nothing was written.
    fn apply_item(
        &self,
        work_id: &str,
        work: &Directory,
        key: &str,
        item: &ChangeItem,
    ) -> Result<Taken, ChangeBlock> {
        // Some changes do not say which file they write: those they may are looked at before and after.
        let spread = matches!(
            item.change,
            ProposedChange::Outline { .. }
                | ProposedChange::Template { .. }
                | ProposedChange::Tree { .. }
        );
        let held = if spread {
            spread_files(work)
        } else {
            BTreeMap::new()
        };
        let target = item.change.file();
        let before = target.and_then(|file| work.read(Path::new(file)).ok());
        let token = self
            .make(work_id, work, &item.change)
            .map_err(|error| match error {
                EngineError::ExternalEditConflict => ChangeBlock::Changed,
                _ => ChangeBlock::Refused,
            })?;
        let one = target
            .map(str::to_owned)
            .zip(before)
            .or_else(|| only_written(held, spread_files(work)).filter(|_| token.is_none()));
        let kept = one.is_some_and(|(file, before)| self.keep_card_undo(work, key, &file, before));
        Ok(Taken {
            undoable: kept || token.is_some(),
            token,
        })
    }

    /// Keeps what the root held before a change, with the revision Vivarium wrote: what the file says now may already be
    /// another program's. Without it the acceptance stands; it just cannot be taken back.
    fn keep_card_undo(&self, work: &Directory, key: &str, root: &str, before: Vec<u8>) -> bool {
        let Ok(before) = String::from_utf8(before) else {
            return false;
        };
        let mut state = self.state();
        let written = state.store.left_at(&work.path().join(root));
        let Some(after) = written.map(str::to_owned) else {
            return false;
        };
        roots::undo::keep(&mut state.store, work, key, root, &before, &after).is_ok()
    }

    /// Writes a branch that need not be the open one, and leaves the open one as her screen has it.
    pub(crate) fn on_branch(
        &self,
        work_id: &str,
        branch_id: &str,
        change: impl FnOnce(&mut Store, &mut Open, &str) -> Result<(), EngineError>,
    ) -> Result<(), EngineError> {
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        if let Ok((open, store)) = state.editing(work_id, branch_id) {
            let base = open.hash().to_owned();
            return change(store, open, &base);
        }
        let good = |now: &[u8]| state.good_text(work_id, branch_id, now);
        let (_, mut other) = self.read_branch(work.path(), (work_id, branch_id), None, good)?;
        let base = other.hash().to_owned();
        change(&mut state.store, &mut other, &base)
    }

    fn make(
        &self,
        work_id: &str,
        work: &Directory,
        change: &ProposedChange,
    ) -> Result<Option<String>, EngineError> {
        match change {
            ProposedChange::NewRoot { .. } => self.make_root(work_id, work, change)?,
            ProposedChange::Root { root, edit } => self.make_edit(work_id, work, root, edit)?,
            ProposedChange::Discovery { root, change } => {
                self.change_discovery(work_id, root, change)?;
            }
            ProposedChange::Property { root, change } => {
                self.make_property_change(work_id, work, root, change)?;
            }
            ProposedChange::Part { .. }
            | ProposedChange::Outline { .. }
            | ProposedChange::Scene { .. }
            | ProposedChange::Note { .. }
            | ProposedChange::Template { .. }
            | ProposedChange::Tree { .. }
            | ProposedChange::Unknown(_) => return self.make_in_tree(work_id, change),
        }
        Ok(None)
    }

    /// The changes whose way back is a token of their own.
    fn make_in_tree(
        &self,
        work_id: &str,
        change: &ProposedChange,
    ) -> Result<Option<String>, EngineError> {
        match change {
            ProposedChange::Part { part, edit } => self.make_part(work_id, part.as_deref(), edit),
            ProposedChange::Outline { change } => {
                let receipt = self.outline_change(work_id, change)?;
                Ok(receipt.undo.map(|token| format!("{OUTLINE}{token}")))
            }
            ProposedChange::Scene { part, edit } => {
                self.make_scene(work_id, part, edit).map(|()| None)
            }
            ProposedChange::Note { note, edit } => {
                let undo = self.make_note(work_id, note.as_deref(), edit)?;
                let token = undo.and_then(|undo| undo.undo);
                Ok(token.map(|token| format!("{DELIVERY}{token}")))
            }
            ProposedChange::Template { template, change } => self
                .make_template_change(work_id, template.as_deref(), change)
                .map(|()| None),
            ProposedChange::Tree { setting } => {
                self.make_tree_setting(work_id, setting).map(|()| None)
            }
            _ => Err(EngineError::Invalid("an unknown change".to_owned())),
        }
    }

    fn make_property_change(
        &self,
        work_id: &str,
        work: &Directory,
        root: &str,
        change: &PropertyChange,
    ) -> Result<(), EngineError> {
        let base = revision(work, root)?;
        self.change_root_property(work_id, root, &base, change)
            .map(drop)
    }

    /// A change to a part of the tree; the token of its «Deshacer» when the app has one.
    fn make_part(
        &self,
        work_id: &str,
        part: Option<&str>,
        edit: &PartEdit,
    ) -> Result<Option<String>, EngineError> {
        if let PartEdit::New {
            parent,
            level,
            name,
        } = edit
        {
            let at = (parent.as_deref(), level.as_deref());
            self.make_part_anew(work_id, at, name.as_deref())?;
            return Ok(None);
        }
        let part = part.ok_or_else(|| EngineError::Invalid("no part".to_owned()))?;
        match edit {
            PartEdit::Planned { day } => self.make_date(work_id, part, day.clone()),
            _ => self.make_header(work_id, part, edit).map(|()| None),
        }
    }

    fn make_part_anew(
        &self,
        work_id: &str,
        (parent, level): (Option<&str>, Option<&str>),
        name: Option<&str>,
    ) -> Result<(), EngineError> {
        let added = self.add_branch(work_id, parent, level)?;
        match name {
            Some(name) => self.rename_branch(work_id, &added.id, Some(name)).map(drop),
            None => Ok(()),
        }
    }

    fn make_date(
        &self,
        work_id: &str,
        part: &str,
        day: Option<String>,
    ) -> Result<Option<String>, EngineError> {
        let moves = [DeliveryMove {
            branch_id: part.to_owned(),
            change: DeliveryChange::Day { day },
        }];
        let done = self.change_deliveries(work_id, &moves)?;
        Ok(done.undo.map(|token| format!("{DELIVERY}{token}")))
    }

    fn make_header(&self, work_id: &str, part: &str, edit: &PartEdit) -> Result<(), EngineError> {
        match edit {
            PartEdit::New { .. } | PartEdit::Planned { .. } => Ok(()),
            PartEdit::Rename { name } => {
                let name = Some(name.as_str()).filter(|name| !name.is_empty());
                self.rename_branch(work_id, part, name).map(drop)
            }
            PartEdit::Move { to } => self.move_branch(work_id, part, to).map(drop),
            PartEdit::Type { level } => self
                .set_branch_type(work_id, part, level.as_deref())
                .map(drop),
            PartEdit::PointOfView { root } => {
                self.make_point_of_view(work_id, part, root.as_deref())
            }
        }
    }

    fn make_point_of_view(
        &self,
        work_id: &str,
        part: &str,
        root: Option<&str>,
    ) -> Result<(), EngineError> {
        let work = self.work(work_id)?;
        let written = root.map(|root| teller_path(&work, root)).transpose()?;
        self.on_branch(work_id, part, |store, open, base| {
            point_of_view::set(store, open, written.as_deref(), base).map(drop)
        })
    }

    fn make_edit(
        &self,
        work_id: &str,
        work: &Directory,
        root: &str,
        edit: &RootEdit,
    ) -> Result<(), EngineError> {
        let base = revision(work, root)?;
        match edit {
            RootEdit::Rename { to } => self.rename_root(work_id, root, &base, to).map(drop),
            // The page's own save, which turns a root in the old format too.
            RootEdit::AddAlias { .. } | RootEdit::RemoveAlias { .. } => self
                .save_root(work_id, root, &base, names_of(edit))
                .map(drop),
            RootEdit::Line { words } => self.describe_root(work_id, root, &base, words).map(drop),
            RootEdit::Template { template } => self.make_template(work_id, work, root, template),
            RootEdit::Move { group } => {
                let kind = template_of(work, root)?;
                self.move_root_to_group(work_id, &kind, root, group, &base)
                    .map(drop)
            }
            RootEdit::Retire { replacement } => self
                .deprecate_root(work_id, root, &base, replacement.as_deref())
                .map(drop),
            RootEdit::Order { before } => self
                .arrange_event(work_id, root, &base, before.as_deref())
                .map(drop),
            RootEdit::BringBack => self.reactivate_root(work_id, root, &base).map(drop),
        }
    }

    /// As the page does: a root with no type is given one, and one that has it changes template.
    fn make_template(
        &self,
        work_id: &str,
        work: &Directory,
        root: &str,
        template: &str,
    ) -> Result<(), EngineError> {
        if template_of(work, root)?.is_empty() {
            let base = revision(work, root)?;
            return self.set_root_type(work_id, root, &base, template).map(drop);
        }
        self.change_root_template(work_id, root, template)
    }

    fn make_root(
        &self,
        work_id: &str,
        work: &Directory,
        change: &ProposedChange,
    ) -> Result<(), EngineError> {
        let ProposedChange::NewRoot {
            template,
            name,
            line,
            text,
            properties,
        } = change
        else {
            return Err(EngineError::Invalid("not a new root".to_owned()));
        };
        let id = self.make_file(work_id, template, name, text.as_deref())?;
        if let Some(line) = line.as_deref().filter(|line| !line.trim().is_empty()) {
            let base = revision(work, &id)?;
            self.describe_root(work_id, &id, &base, line)?;
        }
        for property in properties {
            self.make_property(work_id, &id, property)?;
        }
        Ok(())
    }

    /// The new root's file: the one the screen makes, with its text after the header when it has one.
    fn make_file(
        &self,
        work_id: &str,
        template: &str,
        name: &str,
        text: Option<&str>,
    ) -> Result<String, EngineError> {
        let date = (self.now)();
        let Some(text) = text.map(str::trim).filter(|text| !text.is_empty()) else {
            let view = self.create_root_at(work_id, template, name.trim(), &date, None)?;
            return Ok(view.summary.id);
        };
        let mut hold = self.hold(work_id)?;
        let (state, work) = hold.parts();
        let kind = root_type(work.path(), template)?;
        let file = format!("{}{text}\n", roots::template(&kind, name.trim(), &date));
        let root = roots::create_text(
            &mut state.store,
            work.path(),
            &kind,
            None,
            name.trim(),
            file,
        )?;
        Ok(root.id().to_owned())
    }

    fn make_property(
        &self,
        work_id: &str,
        root: &str,
        property: &NewProperty,
    ) -> Result<(), EngineError> {
        let had = self.root_properties(work_id, root)?;
        let mut base = had.revision;
        if !had
            .properties
            .iter()
            .any(|one| vivarium_core::same_property(&one.name, &property.name))
        {
            let add = PropertyChange::Add {
                name: property.name.clone(),
                holds: property.holds.clone(),
            };
            base = self
                .change_root_property(work_id, root, &base, &add)?
                .revision;
        }
        let put = PropertyChange::Put {
            name: property.name.clone(),
            value: property.value.clone(),
        };
        self.change_root_property(work_id, root, &base, &put)
            .map(drop)
    }

    /// Writes on the card what became of one change, and in the log that she accepted it.
    fn keep_item(
        &self,
        work: &Directory,
        at: At<'_>,
        index: usize,
        mut item: ChangeItem,
        applied: Result<Taken, ChangeBlock>,
    ) -> Result<(), EngineError> {
        let accepted = applied.is_ok();
        match applied {
            Ok(taken) => {
                item.status = ChatDecision::Accepted;
                item.blocked = None;
                item.undoable = taken.undoable;
                item.token = taken.token;
            }
            Err(block) => item.blocked = Some(block),
        }
        let kept = item.clone();
        let key = self.on_card(work, at, |card| {
            let key = card.undo_key(index);
            // The outline keeps only its last change: the ones before it cannot be taken back.
            if kept
                .token
                .as_deref()
                .is_some_and(|token| token.starts_with(OUTLINE))
            {
                let earlier = card.items.iter_mut().take(index);
                for other in earlier.filter(|other| other.token.is_some()) {
                    other.undoable = false;
                }
            }
            if let Some(place) = card.items.get_mut(index) {
                *place = kept;
            }
            key
        })?;
        if accepted {
            self.log_change(
                work,
                &Said {
                    key: &key,
                    item: &item,
                    accepted: true,
                    reason: None,
                },
            )?;
        }
        Ok(())
    }

    fn reject_card(
        &self,
        work: &Directory,
        at: At<'_>,
        reason: Option<&str>,
    ) -> Result<(), EngineError> {
        let reason = reason.map(str::trim).filter(|reason| !reason.is_empty());
        let rejected = self.on_card(work, at, |card| {
            let mut rejected = Vec::new();
            for index in 0..card.items.len() {
                let key = card.undo_key(index);
                let item = &mut card.items[index];
                if item.status == ChatDecision::Open {
                    item.status = ChatDecision::Rejected;
                    rejected.push((key, item.clone()));
                }
            }
            rejected
        })?;
        for (key, item) in &rejected {
            self.log_change(
                work,
                &Said {
                    key,
                    item,
                    accepted: false,
                    reason,
                },
            )?;
        }
        Ok(())
    }

    /// Changes a card where its conversation keeps it.
    pub(super) fn on_card<T>(
        &self,
        work: &Directory,
        (conversation, card): At<'_>,
        change: impl FnOnce(&mut ChangeCard) -> T,
    ) -> Result<T, EngineError> {
        let mut state = self.state();
        let _files = store::review::lock_at(work)?;
        let mut file = chat::file(work, conversation)?;
        let mut held = chat::load(&file, conversation)?;
        let found = held
            .card(card)
            .ok_or_else(|| EngineError::NotFound(card.to_owned()))?;
        let done = change(found);
        file.save(&mut state.store, &held)?;
        Ok(done)
    }

    fn log_change(&self, work: &Directory, said: &Said<'_>) -> Result<(), EngineError> {
        let at = (self.now)();
        let words = said.item.summary();
        let before = said.item.before.clone().unwrap_or_default();
        let action = if said.accepted {
            Action::AcceptChatProposal {
                proposal_id: said.key,
                quote: &before,
                proposed: &words,
                accepted: &words,
                rewritten: false,
                proposed_by: CommentAuthor::Ai,
                decided_by: CommentAuthor::Author,
            }
        } else {
            Action::RejectChatProposal {
                proposal_id: said.key,
                quote: &before,
                proposed: &words,
                decided_by: CommentAuthor::Author,
                reason: said.reason,
            }
        };
        let target = said.item.change.file().unwrap_or("roots");
        let decision = Decision {
            date: &at,
            branch: target,
            action,
        };
        let mut state = self.state();
        state
            .store
            .append_review_decision(work.path(), &decision, said.key)?;
        remember(
            &mut state.store,
            work,
            (&at, target),
            (said, &words, &before),
        );
        Ok(())
    }
}

pub(crate) fn is_card(work: &Directory, conversation: &str, id: &str) -> Result<bool, EngineError> {
    Ok(stored(work, conversation)?.card(id).is_some())
}

fn moved_since(item: &ChangeItem, moves: &Locations) -> Result<ChangeItem, EngineError> {
    Ok(ChangeItem {
        change: item.change.followed(moves)?,
        ..item.clone()
    })
}

fn template_of(work: &Directory, root: &str) -> Result<String, EngineError> {
    let source = String::from_utf8(work.read(Path::new(root))?)
        .map_err(|_| EngineError::Invalid("the root is not text".to_owned()))?;
    let front = vivarium_core::split(&source).front;
    Ok(vivarium_core::field(front, "type").unwrap_or_default())
}

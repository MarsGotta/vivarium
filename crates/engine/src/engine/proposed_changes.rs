//! Accepting a card of changes. Each change goes through the engine function its screen calls, after its
//! target is looked at again: when that says something else than when it was proposed, nothing is written
//! and the card says so. The changes of a card are applied in order and stop at the first that cannot be.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::{Engine, Open, State, lock, refused};
use crate::agent::{self, Decided, Verdict};
use crate::ai::chat::{self, ChatAction, ChatDecision, Conversation};
use crate::comments::CommentAuthor;
use crate::deliveries::{DeliveryChange, DeliveryMove};
use crate::error::EngineError;
use crate::payload::RootEdits;
use crate::property_views::PropertyChange;
use crate::proposed_changes::{
    ChangeBlock, ChangeCard, ChangeItem, Looker, Moved, NewProperty, PartEdit, ProposedChange,
    RootEdit,
};
use crate::roots;
use crate::store::{self, Action, Decision, Directory, Moment};

/// A card of a conversation of the work.
type At<'a> = (&'a str, &'a str);

/// The marks of the app's own tokens.
const OUTLINE: &str = "outline:";
const DELIVERY: &str = "delivery:";

/// What the root's page saves for a name more or one less.
fn names_of(edit: &RootEdit) -> RootEdits {
    let mut changes = RootEdits::default();
    match edit {
        RootEdit::AddAlias { alias } => changes.aliases = vec![alias.clone()],
        RootEdit::RemoveAlias { alias } => changes.dropped = Some(vec![alias.clone()]),
        _ => {}
    }
    changes
}

/// The outline, the branches, the templates and the species: what a change that does not name its
/// file writes is among them.
fn spread_files(work: &Directory) -> BTreeMap<String, Vec<u8>> {
    let mut found = BTreeMap::new();
    let mut folders = ["branches", "templates", "roots"]
        .map(PathBuf::from)
        .to_vec();
    while let Some(folder) = folders.pop() {
        for (name, is_folder) in work.entries(&folder).unwrap_or_default() {
            let path = folder.join(name);
            if is_folder {
                folders.push(path);
            } else if let (Some(id), Ok(bytes)) = (path.to_str(), work.read(&path)) {
                found.insert(id.to_owned(), bytes);
            }
        }
    }
    for file in ["outline.md", "species.md"] {
        if let Ok(bytes) = work.read(Path::new(file)) {
            found.insert(file.to_owned(), bytes);
        }
    }
    found
}

/// The one file that was there and was written, when nothing else was.
fn only_written(
    before: BTreeMap<String, Vec<u8>>,
    after: BTreeMap<String, Vec<u8>>,
) -> Option<(String, Vec<u8>)> {
    if before.len() != after.len() {
        return None;
    }
    let mut written = before
        .into_iter()
        .filter(|(path, bytes)| after.get(path) != Some(bytes));
    let one = written.next()?;
    written.next().is_none().then_some(one)
}

fn stored(work: &Directory, conversation: &str) -> Result<Conversation, EngineError> {
    let file = chat::file(work, conversation)?;
    super::chat::load(&file, conversation)
}

fn card_of(work: &Directory, (conversation, card): At<'_>) -> Result<ChangeCard, EngineError> {
    stored(work, conversation)?
        .card(card)
        .cloned()
        .ok_or_else(|| EngineError::NotFound(card.to_owned()))
}

/// What taking a change back needs.
struct Taken {
    undoable: bool,
    token: Option<String>,
    moved: Option<Moved>,
}

/// What the log says of one change the author decided.
struct Said<'a> {
    key: &'a str,
    item: &'a ChangeItem,
    accepted: bool,
    reason: Option<&'a str>,
}

impl Engine {
    pub(super) fn is_card(
        &self,
        work: &Directory,
        conversation: &str,
        id: &str,
    ) -> Result<bool, EngineError> {
        Ok(stored(work, conversation)?.card(id).is_some())
    }

    pub(super) fn decide_changes(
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
        stored(work, at.0)
    }

    fn apply_card(
        &self,
        work_id: &str,
        work: &Directory,
        at: At<'_>,
        words: &[Option<String>],
    ) -> Result<(), EngineError> {
        let card = card_of(work, at)?;
        let mut checks = self.looked_again(work, &card).into_iter();
        for (index, item) in card.items.iter().enumerate() {
            if item.status != ChatDecision::Open {
                continue;
            }
            let mut wanted = item.clone();
            let edited = words.get(index).and_then(Option::as_deref);
            if let (Some(text), Some(place)) = (edited, wanted.change.words()) {
                text.clone_into(place);
            }
            let key = card.undo_key(index);
            let applied = checks
                .next()
                .unwrap_or(Err(ChangeBlock::Refused))
                .and_then(|()| self.hers(work, item, &wanted))
                .and_then(|()| self.apply_item(work_id, work, &key, &wanted));
            let stopped = applied.is_err();
            self.keep_item(work, at, index, wanted, applied)?;
            if stopped {
                break;
            }
        }
        Ok(())
    }

    /// Looks at every change that still waits as they were looked at when proposed: in order, over
    /// the work before any of them is made.
    fn looked_again(&self, work: &Directory, card: &ChangeCard) -> Vec<Result<(), ChangeBlock>> {
        let types = self.root_types_for(work.path());
        let kit = self.work_kit(work.path());
        let mut looker = Looker::new(work, &kit, &types);
        card.items
            .iter()
            .filter(|item| item.status == ChatDecision::Open)
            .map(|item| {
                let looked = looker.look(&item.change).map_err(|refusal| refusal.block)?;
                (looked.seen == item.seen)
                    .then_some(())
                    .ok_or(ChangeBlock::Changed)
            })
            .collect()
    }

    /// A change she rewrote is looked at with her words.
    fn hers(
        &self,
        work: &Directory,
        item: &ChangeItem,
        wanted: &ChangeItem,
    ) -> Result<(), ChangeBlock> {
        if wanted.change == item.change {
            return Ok(());
        }
        let types = self.root_types_for(work.path());
        Looker::new(work, &self.work_kit(work.path()), &types)
            .look(&wanted.change)
            .map(drop)
            .map_err(|refusal| refusal.block)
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
        let (token, moved) = self
            .keeping_open(work, || self.make_following(work_id, work, &item.change))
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
            moved,
        })
    }

    /// Makes a change, and says where a branch it moved is now.
    fn make_following(
        &self,
        work_id: &str,
        work: &Directory,
        change: &ProposedChange,
    ) -> Result<(Option<String>, Option<Moved>), EngineError> {
        if let ProposedChange::Part {
            part: Some(part),
            edit,
        } = change
            && let PartEdit::Move { to } = &**edit
        {
            let moved = Moved {
                from: part.clone(),
                to: self.move_branch(work_id, part, to)?.id,
            };
            return Ok((None, Some(moved)));
        }
        Ok((self.make(work_id, work, change)?, None))
    }

    /// Keeps what the root held before a change. Without it the acceptance stands; it just cannot be
    /// taken back.
    fn keep_card_undo(&self, work: &Directory, key: &str, root: &str, before: Vec<u8>) -> bool {
        let (Ok(before), Ok(after)) = (String::from_utf8(before), work.read(Path::new(root)))
        else {
            return false;
        };
        let mut state = lock(&self.state);
        roots::undo::keep(
            &mut state.store,
            work,
            key,
            root,
            &before,
            &store::hash(&after),
        )
        .is_ok()
    }

    /// Runs a change and leaves open the root her screen has open.
    fn keeping_open<T>(
        &self,
        work: &Directory,
        change: impl FnOnce() -> Result<T, EngineError>,
    ) -> Result<T, EngineError> {
        let had = lock(&self.state)
            .open_root
            .as_ref()
            .map(|root| root.id().to_owned());
        let done = change();
        let mut state = lock(&self.state);
        if let Some(had) = had
            && state.open_root.as_ref().is_none_or(|root| root.id() != had)
        {
            state.open_root = roots::OpenRoot::read(work.path(), &had).ok();
        }
        done
    }

    /// Writes a branch that need not be the open one, and leaves the open one as her screen has it.
    pub(super) fn on_branch(
        &self,
        work_id: &str,
        branch_id: &str,
        change: impl FnOnce(&mut crate::store::Store, &mut Open, &str) -> Result<(), EngineError>,
    ) -> Result<(), EngineError> {
        let mut state = lock(&self.state);
        let had = state.open.take();
        let done = self
            .open_branch_in(&mut state, work_id, branch_id, false)
            .and_then(|_| {
                let State { open, store, .. } = &mut *state;
                let open = open
                    .as_mut()
                    .ok_or_else(|| EngineError::NotFound(branch_id.to_owned()))?;
                let base = open.hash.clone();
                change(store, open, &base)
            });
        // The one she had stays open; when it is the one written, it is read again.
        if let Some(had) = had.filter(|had| had.branch_id != branch_id) {
            state.open = Some(had);
        }
        state.reported = None;
        done
    }

    fn revision(work: &Directory, root: &str) -> Result<String, EngineError> {
        Ok(store::hash(&work.read(Path::new(root))?))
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
        let base = Self::revision(work, root)?;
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
            // Made apart, since it says where the branch went.
            PartEdit::Move { .. } => Ok(()),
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
        let written = root
            .map(|root| self.character_path(&work, root))
            .transpose()?;
        self.on_branch(work_id, part, |store, open, base| {
            crate::point_of_view::set(store, open, written.as_deref(), base).map(drop)
        })
    }

    fn make_edit(
        &self,
        work_id: &str,
        work: &Directory,
        root: &str,
        edit: &RootEdit,
    ) -> Result<(), EngineError> {
        let base = Self::revision(work, root)?;
        match edit {
            RootEdit::Rename { to } => self.rename_root(work_id, root, &base, to).map(drop),
            RootEdit::AddAlias { .. } | RootEdit::RemoveAlias { .. } => {
                self.save_as_page(work_id, root, &base, names_of(edit))
            }
            RootEdit::Line { words } => self.describe_root(work_id, root, &base, words).map(drop),
            RootEdit::Template { template } => self.make_template(work_id, work, root, template),
            RootEdit::Move { group } => {
                let kind = self.template_of(work, root)?;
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

    /// The page's own save, which turns a root in the old format too.
    fn save_as_page(
        &self,
        work_id: &str,
        root: &str,
        base: &str,
        changes: RootEdits,
    ) -> Result<(), EngineError> {
        self.open_root(work_id, root)?;
        self.save_root(work_id, root, base, changes).map(drop)
    }

    fn template_of(&self, work: &Directory, root: &str) -> Result<String, EngineError> {
        let source = String::from_utf8(work.read(Path::new(root))?)
            .map_err(|_| EngineError::Invalid("the root is not text".to_owned()))?;
        let front = vivarium_core::split(&source).front;
        Ok(vivarium_core::field(front, "type").unwrap_or_default())
    }

    /// As the page does: a root with no type is given one, and one that has it changes template.
    fn make_template(
        &self,
        work_id: &str,
        work: &Directory,
        root: &str,
        template: &str,
    ) -> Result<(), EngineError> {
        if self.template_of(work, root)?.is_empty() {
            let base = Self::revision(work, root)?;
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
            let base = Self::revision(work, &id)?;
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
            let view = self.create_root(work_id, template, name.trim(), &date, None)?;
            return Ok(view.summary.id);
        };
        let mut state = lock(&self.state);
        let work = state.work(work_id)?;
        let _files = store::review::lock(&work)?;
        let kind = self.root_type(&work, template)?;
        let file = format!("{}{text}\n", roots::template(&kind, name.trim(), &date));
        let root = roots::create_text(&mut state.store, &work, &kind, None, name.trim(), file)?;
        let id = root.id().to_owned();
        state.open_root = Some(root);
        Ok(id)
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
                item.moved = taken.moved;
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
    fn on_card<T>(
        &self,
        work: &Directory,
        (conversation, card): At<'_>,
        change: impl FnOnce(&mut ChangeCard) -> T,
    ) -> Result<T, EngineError> {
        let mut state = lock(&self.state);
        let _files = store::review::lock_at(work)?;
        let mut file = chat::file(work, conversation)?;
        let mut held = super::chat::load(&file, conversation)?;
        let found = held
            .card(card)
            .ok_or_else(|| EngineError::NotFound(card.to_owned()))?;
        let done = change(found);
        file.save(&mut state.store, &held).map_err(refused)?;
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
        let mut state = lock(&self.state);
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

    /// Takes back every change of a card, the last one first.
    pub(super) fn undo_changes(
        &self,
        work_id: &str,
        work: &Directory,
        at: At<'_>,
    ) -> Result<(), EngineError> {
        let _one = lock(&self.applying);
        let card = card_of(work, at)?;
        if !card.can_reopen() {
            return Err(EngineError::Invalid(
                "the card cannot be taken back".to_owned(),
            ));
        }
        let accepted: Vec<usize> = (0..card.items.len())
            .rev()
            .filter(|index| card.items[*index].status == ChatDecision::Accepted)
            .collect();
        for &index in &accepted {
            if let Some(token) = &card.items[index].token {
                self.take_change_back(work_id, token)?;
            }
        }
        let keys: Vec<String> = accepted
            .iter()
            .filter(|index| card.items[**index].token.is_none())
            .map(|index| card.undo_key(*index))
            .collect();
        self.restore_all(work, &keys)?;
        self.on_card(work, at, |card| {
            card.reopen();
        })?;
        self.version(Moment::Now);
        self.refresh_mentions(work.path(), work_id);
        Ok(())
    }

    /// The app's own «Deshacer» of what was accepted.
    fn take_change_back(&self, work_id: &str, token: &str) -> Result<(), EngineError> {
        if let Some(token) = token.strip_prefix(OUTLINE) {
            return self.outline_undo(work_id, token);
        }
        self.take_back(work_id, token.trim_start_matches(DELIVERY))
    }

    /// Restores the pre-images, only when the newest of each file still is what the file holds.
    fn restore_all(&self, work: &Directory, keys: &[String]) -> Result<(), EngineError> {
        let mut state = lock(&self.state);
        let _files = store::review::lock_at(work)?;
        let mut checked = std::collections::BTreeSet::new();
        for key in keys {
            let target = roots::undo::target(work, key)?;
            if checked.insert(target) && roots::undo::stands(work, key).is_none() {
                return Err(EngineError::ExternalEditConflict);
            }
        }
        for key in keys {
            let target = roots::undo::restore(&mut state.store, work, key)?;
            state.read_again(work, &target);
            let at = (self.now)();
            let decision = Decision {
                date: &at,
                branch: &target,
                action: Action::UndoProposal {
                    proposal_id: key,
                    target: &target,
                    decided_by: CommentAuthor::Author,
                },
            };
            state.store.append_decision(work.path(), &decision)?;
        }
        Ok(())
    }
}

impl State {
    /// Lets what is open be read again when `target` is its file.
    fn read_again(&mut self, work: &Directory, target: &str) {
        let open_root = self.open_root.as_ref();
        if open_root.is_some_and(|root| root.id() == target) {
            self.open_root = roots::OpenRoot::read(work.path(), target).ok();
        }
        let open = self.open.as_ref();
        if open.is_some_and(|open| open.path == work.path().join(target)) {
            self.open = None;
            self.reported = None;
        }
    }
}

/// Keeps her correction and the verdict, as a card of a document does.
fn remember(
    store: &mut store::Store,
    work: &Directory,
    (at, target): (&str, &str),
    (said, words, before): (&Said<'_>, &str, &str),
) {
    let label = said.item.names.get("root").map_or(words, String::as_str);
    agent::keep_correction(
        store,
        work,
        &agent::Correction {
            at,
            id: said.key,
            kind: "chat",
            label,
            part: Some(target),
            quote: before,
            proposed: words,
            kept: said.accepted.then_some(words),
            reason: said.reason,
        },
    );
    agent::decided(
        store,
        work,
        at,
        &Verdict {
            kind: "chat",
            label,
            outcome: if said.accepted {
                Decided::Accepted
            } else {
                Decided::Rejected
            },
            id: said.key,
            part: None,
            quote: before,
            proposed: words,
        },
    );
}

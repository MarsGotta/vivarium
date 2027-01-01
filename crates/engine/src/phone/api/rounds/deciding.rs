//! What the Mac does about each file of a sync, decided before anything is written: which text goes where, what the phone has to do,
//! and what waits for the author. Nothing here writes.

use std::cell::OnceCell;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use vivarium_core::{Joined, Past, compare_texts, join_texts, later_base};

use crate::cloud;
use crate::engine::Engine;
use crate::phone::rounds::inbox::{Inbox, inbox_file, is_text};
use crate::phone::rounds::matching::{At, Item};
use crate::phone::rounds::{Conflict, Found, LeftOut, Listing, Moved, Snapshot};
use crate::roots;
use crate::store::places::{Agreed, moved_path};
use crate::store::spelling::left_its_place;
use crate::store::{self, Directory, Planned, hash};

/// One thing the Mac does to its files.
pub(super) enum Doing {
    Move { from: String, to: String },
    Write(store::Bytes),
    Remove,
}

/// What one file comes to.
#[derive(Default)]
pub(super) struct Outcome {
    /// Every place either side has it: what waits when it cannot be done.
    pub(super) around: Vec<String>,
    /// What the Mac does, in this order.
    pub(super) steps: Vec<(Planned, Doing)>,
    /// The place both already have it at, which is so whatever becomes of the rest.
    pub(super) met: Option<Agreed>,
    /// What both sides hold once that is done.
    pub(super) agreed: Vec<Agreed>,
    /// Where the phone has to take it.
    pub(super) moved: Option<Moved>,
    /// What waits for the author.
    pub(super) conflict: Option<Conflict>,
    /// It moved, and more than one could be it: all of them stay.
    pub(super) twice: Option<String>,
    /// Where both had it, when the Mac has nothing there now.
    pub(super) gone: Option<String>,
    /// The Mac has it at another place than before: where it was, and where it is.
    pub(super) followed: Option<(String, String)>,
}

impl Outcome {
    fn does(&mut self, planned: Planned, doing: Doing) {
        self.steps.push((planned, doing));
    }

    fn agrees(mut self, path: &str, hash: Option<&str>) -> Self {
        self.agreed.push(text(path, hash));
        self
    }
}

fn text(path: &str, hash: Option<&str>) -> Agreed {
    Agreed::Text {
        path: path.to_owned(),
        hash: hash.map(str::to_owned),
    }
}

/// What the Mac holds while it decides.
pub(super) struct Deciding<'a> {
    pub(super) engine: &'a Engine,
    pub(super) root: &'a Path,
    pub(super) space: &'a Directory,
    pub(super) inbox: &'a Inbox<'a>,
    /// The Mac's commit the phone is based on.
    pub(super) commit: &'a str,
    /// The works whose folder has another name there: the one in that commit, and the one it has by now.
    pub(super) renames: &'a [(String, String)],
    pub(super) mac: &'a BTreeMap<String, Found>,
    pub(super) listing: &'a Listing,
    /// The phone's versions the Mac has not recorded, oldest first.
    pub(super) snapshots: &'a [Snapshot],
    /// The texts of the files that are not where they were, by their hash, once one was looked for.
    pub(super) behind: &'a OnceCell<BTreeMap<String, Vec<u8>>>,
}

impl Deciding<'_> {
    /// Whether the Mac cannot say what `path` holds, nor that it is gone.
    pub(super) fn unknown(&self, path: &str) -> bool {
        self.listing.unknown(path)
            || (!self.mac.contains_key(path) && !left_its_place(self.space, self.mac, path))
    }

    /// The text with this hash that was once at one of `paths`.
    pub(super) fn known(&self, paths: &[&str], wanted: &str) -> Option<Vec<u8>> {
        let before = |path: &&str| {
            let mut renames = self.renames.iter();
            renames.find_map(|(was, now)| moved_path(path, now, was))
        };
        let before: Vec<String> = paths.iter().filter_map(before).collect();
        let paths: Vec<&str> = before
            .iter()
            .map(String::as_str)
            .chain(paths.iter().copied())
            .collect();
        store::text_known(self.root, self.commit, &paths, wanted)
            .or_else(|| self.inbox.get(wanted).ok().map(|bytes| (*bytes).clone()))
            .or_else(|| self.left_behind().get(wanted).cloned())
    }

    fn left_behind(&self) -> &BTreeMap<String, Vec<u8>> {
        let read = || store::left_behind(self.root, self.commit, |path| self.nothing_at(path));
        self.behind.get_or_init(read)
    }

    /// Whether the Mac has nothing any more at a path of the commit the phone is based on.
    fn nothing_at(&self, path: &str) -> bool {
        let mut renames = self.renames.iter();
        let now = renames.find_map(|(was, now)| moved_path(path, was, now));
        !self.mac.contains_key(now.as_deref().unwrap_or(path))
    }

    /// Decides one file. A reason, when it is left as each side has it.
    pub(super) fn decide(&self, item: &Item) -> Result<Outcome, &'static str> {
        let outcome = Outcome {
            around: item.places(),
            gone: item
                .base
                .as_ref()
                .map(|base| base.path.clone())
                .filter(|path| !self.mac.contains_key(path)),
            ..Outcome::default()
        };
        match (&item.base, &item.phone, &item.mac) {
            (_, None, None) | (None, None, Some(_)) => self.nowhere(item, outcome),
            (base, Some(phone), None) => {
                self.only_on_the_phone(base.as_ref(), phone, item, outcome)
            }
            (None, Some(phone), Some(mac)) => self.meet(None, (&mac.path, phone, mac), outcome),
            (Some(base), None, Some(mac)) => Ok(self.only_on_the_mac(base, mac, item, outcome)),
            (Some(base), Some(phone), Some(mac)) => self.on_both(base, phone, mac, outcome),
        }
    }

    /// The phone does not have it, and never did, or neither side does any more.
    fn nowhere(&self, item: &Item, outcome: Outcome) -> Result<Outcome, &'static str> {
        match &item.base {
            Some(base) if item.mac.is_none() => {
                if self.unknown(&base.path) {
                    return Err(LeftOut::AGAIN);
                }
                Ok(outcome.agrees(&base.path, None))
            }
            _ => Ok(outcome),
        }
    }

    /// The Mac does not have it: it is new, or the Mac removed it.
    fn only_on_the_phone(
        &self,
        base: Option<&At>,
        phone: &At,
        item: &Item,
        mut outcome: Outcome,
    ) -> Result<Outcome, &'static str> {
        if base.is_some_and(|base| self.unknown(&base.path)) || self.listing.unknown(&phone.path) {
            return Err(LeftOut::AGAIN);
        }
        if base == Some(phone) {
            // Nobody touched it on the phone: it goes there too.
            return Ok(outcome);
        }
        let mut agreed = Vec::new();
        if let Some(base) = base.filter(|base| base.path != phone.path) {
            // Its notes, which the side that took it out may still have, go with it.
            outcome.followed = Some((base.path.clone(), phone.path.clone()));
            agreed.push(Agreed::Moved {
                from: base.path.clone(),
                to: phone.path.clone(),
            });
        }
        agreed.push(text(&phone.path, Some(&phone.hash)));
        let bytes = self.inbox.get(&phone.hash)?;
        outcome.twice = item.may_be_another().then(|| phone.path.clone());
        outcome.does(
            Planned {
                at: phone.path.clone(),
                before: None,
                after: Some(phone.hash.clone()),
                agreed,
            },
            Doing::Write(bytes),
        );
        Ok(outcome)
    }

    /// The phone removed it. It goes from the Mac only when nobody touched it there since.
    fn only_on_the_mac(&self, base: &At, mac: &At, item: &Item, mut outcome: Outcome) -> Outcome {
        let touched = mac != base
            || (item.unclear
                && self
                    .engine
                    .part_notes(&mac.path)
                    .is_ok_and(|notes| !notes.is_empty()));
        if touched {
            outcome.twice = item.may_be_another().then(|| mac.path.clone());
            if mac.path != base.path {
                outcome.followed = Some((base.path.clone(), mac.path.clone()));
            }
            return outcome.agrees(&base.path, None);
        }
        outcome.does(
            Planned {
                at: mac.path.clone(),
                before: Some(mac.hash.clone()),
                after: None,
                agreed: vec![text(&base.path, None)],
            },
            Doing::Remove,
        );
        outcome
    }

    /// Both have it, at its place or at another one: it ends once, at the new place, with what each wrote. When each took it to a
    /// different one, the Mac's stands.
    fn on_both(
        &self,
        base: &At,
        phone: &At,
        mac: &At,
        mut outcome: Outcome,
    ) -> Result<Outcome, &'static str> {
        let to = if mac.path == base.path {
            &phone.path
        } else {
            outcome.followed = Some((base.path.clone(), mac.path.clone()));
            &mac.path
        };
        if to != &phone.path {
            outcome.moved = Some(Moved {
                was: base.path.clone(),
                from: phone.path.clone(),
                to: to.clone(),
            });
        }
        let moved = Agreed::Moved {
            from: base.path.clone(),
            to: to.clone(),
        };
        if to != &mac.path {
            if self.listing.unknown(to) {
                return Err(LeftOut::AGAIN);
            }
            outcome.does(
                Planned {
                    at: to.clone(),
                    before: None,
                    after: Some(mac.hash.clone()),
                    agreed: vec![moved],
                },
                Doing::Move {
                    from: mac.path.clone(),
                    to: to.clone(),
                },
            );
        } else if to == &phone.path && to != &base.path {
            outcome.met = Some(moved);
        }
        self.meet(Some(base), (to, phone, mac), outcome)
    }

    /// Both have a text of it: `to` is where the Mac has it by now.
    fn meet(
        &self,
        base: Option<&At>,
        (to, phone, mac): (&str, &At, &At),
        mut outcome: Outcome,
    ) -> Result<Outcome, &'static str> {
        // What the phone calls it until it takes it to its new place.
        let key = match (&outcome.moved, base) {
            (Some(_), Some(base)) => base.path.clone(),
            _ => to.to_owned(),
        };
        if phone.hash == mac.hash {
            return Ok(outcome.agrees(&key, Some(&phone.hash)));
        }
        if base.is_some_and(|base| base.hash == phone.hash) {
            // Only the Mac wrote in it: its text goes to the phone.
            return Ok(outcome);
        }
        if self.engine.typing_in(self.space, &mac.path) {
            return Err(LeftOut::TYPING);
        }
        let theirs = self.inbox.get(&phone.hash)?;
        let bytes = if base.is_some_and(|base| base.hash == mac.hash) {
            theirs
        } else {
            match self.joined(base, (to, phone, mac), &theirs)? {
                Ok(joined) => joined,
                Err(conflict) => {
                    outcome.conflict = Some(conflict);
                    return Ok(outcome);
                }
            }
        };
        let after = hash(&bytes);
        if after == mac.hash {
            return Ok(outcome.agrees(&key, Some(&phone.hash)));
        }
        outcome.does(
            Planned {
                at: to.to_owned(),
                before: Some(mac.hash.clone()),
                after: Some(after),
                agreed: vec![text(&key, Some(&phone.hash))],
            },
            Doing::Write(bytes),
        );
        Ok(outcome)
    }

    /// What the file said in the phone's versions, newest first.
    fn phone_past(&self, path: &str) -> Vec<Past> {
        let states = self.snapshots.iter().rev().flat_map(|taken| &taken.files);
        states
            .filter(|state| state.path == path)
            .filter_map(|state| {
                let hash = state.hash.as_ref()?;
                let bytes = self.inbox.get(hash).ok()?;
                Some((hash.clone(), String::from_utf8((*bytes).clone()).ok()?))
            })
            .collect()
    }

    /// The texts joined over a later version one of them already holds of the other's, when there is one: what reached a side
    /// through the copy is not its own news.
    fn over_later(
        &self,
        (mac, phone): (&str, &str),
        base: &str,
        [ours, theirs]: [&str; 2],
        joined: Joined,
    ) -> Joined {
        let path = mac;
        let mac = cloud::past_states(&store::cloud_git(self.root), "HEAD", self.commit, mac);
        let phone = self.phone_past(phone);
        match later_base(base, [(theirs, &phone), (ours, &mac)]) {
            Some((_, later)) => self::joined(path, Some(later), ours, theirs),
            None => joined,
        }
    }

    /// Joins the text each wrote, or says what waits for the author.
    fn joined(
        &self,
        base: Option<&At>,
        (to, phone, mac): (&str, &At, &At),
        theirs: &[u8],
    ) -> Result<Result<store::Bytes, Conflict>, &'static str> {
        let ours = self
            .space
            .read(Path::new(&mac.path))
            .ok()
            .filter(|bytes| hash(bytes) == mac.hash)
            .ok_or(LeftOut::AGAIN)?;
        let mut conflict = Conflict {
            path: to.to_owned(),
            mac_hash: Some(mac.hash.clone()),
            base_hash: None,
            binary: !is_text(&ours) || !is_text(theirs),
        };
        let (Ok(ours), Ok(theirs), false) = (
            std::str::from_utf8(&ours),
            std::str::from_utf8(theirs),
            conflict.binary,
        ) else {
            return Ok(Err(conflict));
        };
        let both = base
            .and_then(|base| {
                let bytes = self.known(&[&base.path, &mac.path, &phone.path], &base.hash)?;
                String::from_utf8(bytes).ok().map(|text| (base, text))
            })
            .filter(|(_, text)| is_text(text.as_bytes()));
        let base_text = both.as_ref().map(|(_, text)| text.as_str());
        let joined = joined(&mac.path, base_text, ours, theirs);
        let joined = match base_text {
            Some(text) if joined.whole().is_none() => {
                self.over_later((&mac.path, &phone.path), text, [ours, theirs], joined)
            }
            _ => joined,
        };
        if let Some(whole) = joined.whole() {
            return Ok(Ok(Arc::new(whole.into_bytes())));
        }
        if let Some((base, text)) = both {
            // The phone asks for it, to work the passages out by itself.
            let kept = std::fs::create_dir_all(self.inbox.dir)
                .and_then(|()| std::fs::write(inbox_file(self.inbox.dir, &base.hash), text));
            conflict.base_hash = kept.is_ok().then(|| base.hash.clone());
        }
        Ok(Err(conflict))
    }
}

/// Both sides of a text joined, a root's in one format.
pub(super) fn joined(path: &str, base: Option<&str>, ours: &str, theirs: &str) -> Joined {
    let [base, mine, other] = roots::alike(path, [base, Some(ours), Some(theirs)]);
    let (ours, theirs) = (
        mine.as_deref().unwrap_or(ours),
        other.as_deref().unwrap_or(theirs),
    );
    match base {
        Some(base) => join_texts(&base, ours, theirs),
        None => compare_texts(ours, theirs),
    }
}

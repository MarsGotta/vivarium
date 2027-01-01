//! What must hold after every sync of a life, and after her choices.

use std::collections::BTreeSet;

use vivarium_core::join_texts;

use super::super::lossy::Plan;
use super::super::*;
use super::life::{Held, Life, Notes, Read, Takes, Texts, marks};
use super::{BOTH, On, fail};
use crate::phone::rounds::LeftOut;

impl Life {
    /// Syncs, with what the plan does to it, and checks everything that must hold afterwards. `touched` is the part she saves in while
    /// it runs. Says what the sync did, when nothing cut it.
    pub(super) async fn sync(
        &mut self,
        plan: Plan,
        touched: Option<usize>,
    ) -> Result<Option<SyncReport>, Box<dyn Error>> {
        let held = self.held()?;
        self.plan(plan);
        let result = self.world.sync().await;
        let cut = self.was_cut();
        self.plan(Plan::default());
        self.log.push(format!("    {result:?}"));
        self.check(&held)?;
        let whole = result.as_ref().ok().filter(|_| !cut).cloned();
        // What she saves in while it is being sent goes with the next one.
        if whole.is_none() && !cut && touched.is_none() {
            return Err(fail(
                "error",
                format!("a sync nothing cut failed: {result:?}"),
            ));
        }
        if whole.is_some() {
            self.check_conflicts(&held.texts, touched)?;
            let base = store::phone_base(self.world.phone.root.path());
            self.met.extend(base.files.into_keys());
        }
        self.agree(&held.texts, touched)?;
        Ok(whole)
    }

    /// What held before a sync still holds after it.
    pub(super) fn check(&mut self, before: &Held) -> Test {
        self.check_hidden()?;
        let now = self.held()?;
        let twice = self.said_twice(&now)?;
        self.told_twice |= !twice.is_empty();
        for (n, on) in BOTH.into_iter().enumerate() {
            self.check_marks((on, &twice), &before.texts[n], &now.texts[n])?;
            self.check_notes(on, &before.notes[n], (&now.notes[n], &now.texts[n]))?;
            check_takes(on, &before.takes[n], &now.takes[n])?;
        }
        Ok(())
    }

    fn check_hidden(&self) -> Test {
        let (phone, mac) = (&self.world.phone, &self.world.mac);
        // The phone keeps a repository of its own, so only the rest is told apart by where it is.
        let own = [phone.path(".vivarium/agent"), mac.path(".vivarium/phone")];
        match own.iter().find(|path| path.exists()) {
            Some(path) => Err(fail("hidden", format!("{} travelled", path.display()))),
            None => Ok(()),
        }
    }

    /// The markers in the parts the app says that stay beside another they could be, wherever they are.
    fn said_twice(&self, now: &Held) -> Read<BTreeSet<String>> {
        let left = self.world.phone.engine.sync_state()?.left;
        let said = left.iter().filter(|one| one.reason == LeftOut::TWICE);
        let parts: BTreeSet<usize> = said.filter_map(|one| self.part_at(&one.path)).collect();
        let all = now.texts.iter().flatten();
        let of_them =
            all.filter(|(path, _)| self.part_at(path).is_some_and(|n| parts.contains(&n)));
        Ok(marks(of_them.map(|(_, text)| text)).into_keys().collect())
    }

    fn check_marks(
        &self,
        (on, twice): (On, &BTreeSet<String>),
        before: &Texts,
        now: &Texts,
    ) -> Test {
        let (was, is) = (marks(before.values()), marks(now.values()));
        for (mark, times) in is.iter().filter(|(mark, _)| !twice.contains(*mark)) {
            if *times > 1 && was.get(mark).is_none_or(|before| before < times) {
                let at: Vec<&String> = now
                    .iter()
                    .filter(|(_, text)| text.contains(mark.as_str()))
                    .map(|(path, _)| path)
                    .collect();
                return Err(fail(
                    "twice",
                    format!("{mark} is {times} times on {on:?}: {at:?}"),
                ));
            }
            if self.gone.contains(mark)
                && !self.may_return.contains(mark)
                && !was.contains_key(mark)
            {
                return Err(fail(
                    "back",
                    format!("{mark}, which she took out, came back on {on:?}"),
                ));
            }
        }
        match was
            .keys()
            .find(|mark| !is.contains_key(*mark) && !self.gone.contains(*mark))
        {
            Some(mark) => Err(fail(
                "loss",
                format!("{mark} is gone from {on:?}, and she neither took it out nor chose"),
            )),
            None => Ok(()),
        }
    }

    fn check_notes(&self, on: On, before: &Notes, (now, texts): (&Notes, &Texts)) -> Test {
        for (id, (path, says)) in before {
            let part = self.part_at(path);
            let went = part.is_some_and(|part| {
                self.deleted.contains(&part) && self.text_of(texts, part).is_none()
            });
            if !now.contains_key(id) && !went && !self.gone.contains(id) {
                return Err(fail(
                    "note-loss",
                    format!("the note {says:?} of {path} is gone from {on:?}"),
                ));
            }
        }
        let back = |id: &&String| {
            self.gone.contains(*id) && !self.may_return.contains(*id) && !before.contains_key(*id)
        };
        match now.keys().find(back) {
            Some(id) => Err(fail(
                "note-back",
                format!("a note she deleted came back on {on:?}: {id}"),
            )),
            None => Ok(()),
        }
    }

    /// She is asked only about a text both sides changed since they last held the same, and only when the changes do not fit.
    fn check_conflicts(&self, before: &[Texts; 2], touched: Option<usize>) -> Test {
        for conflict in self.world.phone.engine.sync_state()?.conflicts {
            if let Some(part) = self.part_at(&conflict.path)
                && touched != Some(part)
                && conflict.note.is_none()
            {
                self.is_a_conflict(&conflict.path, part, before)?;
            }
        }
        Ok(())
    }

    fn is_a_conflict(&self, path: &str, part: usize, before: &[Texts; 2]) -> Test {
        let texts = before.each_ref().map(|side| self.text_of(side, part));
        let (Some(agreed), [Some(phone), Some(mac)]) = (self.agreed.get(&part), texts) else {
            return Ok(());
        };
        if phone == agreed || mac == agreed {
            let what = format!("{path}: only one side changed it");
            return Err(fail("false-conflict", what));
        }
        if join_texts(agreed, mac, phone).whole().is_some() {
            let what = format!("{path}: the two changes fit");
            return Err(fail("needless-conflict", what));
        }
        Ok(())
    }

    /// Remembers what both sides hold of each part by now. A text the Mac took from the phone is one both start from, even when the
    /// phone never heard; and nothing is known of the part she saved in meanwhile, unless both hold the same.
    pub(super) fn agree(&mut self, before: &[Texts; 2], touched: Option<usize>) -> Test {
        let now = self.both()?;
        let parts: BTreeSet<usize> = now
            .iter()
            .flat_map(|side| side.keys())
            .filter_map(|path| self.part_at(path))
            .collect();
        for part in parts {
            let of = |texts: &Texts| self.text_of(texts, part).cloned();
            let (phone, mac) = (of(&now[0]), of(&now[1]));
            let (phone_before, mac_before) = (of(&before[0]), of(&before[1]));
            if phone == mac {
                self.agreed.extend(phone.map(|text| (part, text)));
            } else if touched == Some(part) {
                self.agreed.remove(&part);
            } else if mac != mac_before && phone == phone_before {
                self.agreed.extend(phone.map(|text| (part, text)));
            }
        }
        Ok(())
    }

    /// Both sides, left alone, end the same, and a sync more does nothing.
    pub(super) async fn quiet(&mut self) -> Test {
        for on in BOTH {
            self.side(on).engine.close_work();
        }
        self.sync(Plan::default(), None).await?;
        self.sync(Plan::default(), None).await?;
        if self.told_twice {
            return Ok(());
        }
        self.check_still().await?;
        self.check_the_same()?;
        self.check_nothing_is_left()
    }

    async fn check_still(&self) -> Test {
        let log = || {
            git(
                self.world.mac.root.path(),
                &["log", "-4", "--name-status", "--format=%h (%p) %s"],
            )
        };
        let before = log()?;
        let report = self.world.sync().await?;
        let after = log()?;
        if (report.taken, report.received, report.removed) != (0, 0, 0) || before != after {
            return Err(fail(
                "not-quiet",
                format!("the third quiet sync did something: {report:?} {after}"),
            ));
        }
        Ok(())
    }

    fn check_the_same(&self) -> Test {
        let conflicts = self.world.phone.engine.sync_state()?.conflicts;
        let waits: BTreeSet<&String> = conflicts
            .iter()
            .filter(|c| c.note.is_none())
            .map(|c| &c.path)
            .collect();
        let sides = [
            tree(self.world.phone.root.path())?,
            tree(self.world.mac.root.path())?,
        ];
        if let Some(path) = differs(&sides, &waits) {
            let there = sides.each_ref().map(|side| side.contains_key(path));
            return Err(fail(
                "diverge",
                format!("{path} is not the same; on the phone and the Mac: {there:?}"),
            ));
        }
        let asked: BTreeSet<&String> = conflicts
            .iter()
            .filter_map(|c| Some(&c.note.as_ref()?.id))
            .collect();
        let notes = [self.notes(On::Phone)?, self.notes(On::Mac)?];
        match differs(&notes, &asked) {
            Some(id) => Err(fail("note-diverge", format!("{id}: {notes:?}"))),
            None => Ok(()),
        }
    }

    /// Nothing is left to say, and the Mac's history holds what the Mac holds.
    fn check_nothing_is_left(&self) -> Test {
        let state = self.world.phone.engine.sync_state()?;
        if !state.left.is_empty() || !state.based {
            return Err(fail(
                "left",
                format!("{:?}, based {}", state.left, state.based),
            ));
        }
        let status = git(
            self.world.mac.root.path(),
            &["status", "--porcelain", "--untracked-files=all"],
        )?;
        // A recording made on the Mac is no text to join: a sync does not put it in the history. Nor does it take out of there a place
        // a text had on the Mac for a while and the phone was never based on.
        let never_met = |line: &str| {
            let gone = line.trim_start().strip_prefix("D ");
            gone.is_some_and(|path| !self.met.contains(path))
        };
        let unrecorded: Vec<&str> = status
            .lines()
            .filter(|line| !line.contains(".vivarium/") && !line.contains(".m4a"))
            .filter(|line| !never_met(line))
            .collect();
        if !unrecorded.is_empty() {
            return Err(fail(
                "unrecorded",
                format!("the Mac's history lacks {unrecorded:?}"),
            ));
        }
        Ok(())
    }

    /// The end of a life: both sides are left alone, she chooses what waits, and nothing does any more.
    pub(super) async fn end(&mut self) -> Test {
        self.quiet().await?;
        for _ in 0..3 {
            if self.told_twice {
                return Ok(());
            }
            self.choose_all()?;
            self.quiet().await?;
        }
        let waits = self.world.phone.engine.sync_state()?.conflicts;
        if !waits.is_empty() {
            return Err(fail("still-waits", format!("{waits:?}")));
        }
        Ok(())
    }

    fn choose_all(&mut self) -> Test {
        while !self.world.phone.engine.sync_state()?.conflicts.is_empty() {
            self.choose(0, true)?;
            self.choose_note(0, true)?;
        }
        Ok(())
    }

    /// She chooses on the sheet of a text. What her choice throws away, or brings back, is what the sheet showed her and nothing else.
    pub(super) fn choose(&mut self, which: usize, mine: bool) -> Test {
        let mut all = self.world.phone.engine.sync_state()?.conflicts;
        all.retain(|one| one.note.is_none());
        if all.is_empty() {
            return Ok(());
        }
        let shown = &all[which % all.len()];
        let mac = self.the_macs(&shown.path)?;
        let hers = self.world.phone.text(&shown.path)?;
        let choice = choice(mine);
        let engine = &self.world.phone.engine;
        engine.resolve_sync_conflict(&shown.path, choice, &shown.stamp)?;
        let kept = marks([&self.world.phone.text(&shown.path)?]);
        let sheet = format!("{:?}", shown.hunks);
        self.log.push(format!("    {} {choice:?}", shown.path));
        for (mark, times) in marks([&hers, &mac]) {
            let is_kept = kept.contains_key(&mark);
            self.settles((mark, times), is_kept, &sheet)?;
        }
        self.chose(&shown.path, mac)
    }

    /// The Mac's text of a part is what both start from once she has chosen.
    fn chose(&mut self, path: &str, mac: String) -> Test {
        let part = self.part_at(path).ok_or("a part from nowhere")?;
        if self.text_of(&self.both()?[1], part).is_none() {
            // She took it out on the Mac after the sheet was made: choosing the text it had there does not bring it back.
            self.gone.extend(marks([&mac]).into_keys());
        }
        self.agreed.insert(part, mac);
        Ok(())
    }

    /// The Mac's version of a text that waits.
    fn the_macs(&self, path: &str) -> Result<String, Box<dyn Error>> {
        let root = self.world.phone.root.path();
        let held = store::held(root)?;
        let held = held.iter().find(|held| held.path == path);
        let hash = held.and_then(|held| held.mac_hash.as_deref());
        let mac = hash.and_then(|hash| store::kept_text(root, hash));
        Ok(String::from_utf8(mac.ok_or("no text of the Mac's")?)?)
    }

    /// Her choice kept a marker or did not: it may do that to what both sides have only when the sheet shows it.
    fn settles(&mut self, (mark, times): (String, usize), is_kept: bool, sheet: &str) -> Test {
        let both = times > 1;
        let was_gone = self.gone.contains(&mark) && !both;
        let free = !both && (sheet.contains(&mark) || self.may_return.contains(&mark));
        if is_kept == was_gone && !free {
            return Err(fail(
                "unseen",
                format!("her choice settles {mark}, which the sheet does not show: {sheet}"),
            ));
        }
        if !both && is_kept {
            self.gone.remove(&mark);
        } else if !both {
            self.gone.insert(mark);
        }
        Ok(())
    }

    pub(super) fn choose_note(&mut self, which: usize, mine: bool) -> Test {
        let engine = &self.world.phone.engine;
        let all: Vec<_> = engine
            .sync_state()?
            .conflicts
            .into_iter()
            .filter_map(|one| Some((one.path, one.stamp, one.note?)))
            .collect();
        if all.is_empty() {
            return Ok(());
        }
        let (path, stamp, note) = &all[which % all.len()];
        let choice = choice(mine);
        let kept = if mine { &note.mine } else { &note.mac };
        engine.resolve_note_conflict(path, &note.id, choice, stamp)?;
        if kept.is_none() {
            self.gone.insert(note.id.clone());
        } else {
            self.gone.remove(&note.id);
        }
        self.log.push(format!("    {path} {} {choice:?}", note.id));
        Ok(())
    }
}

fn choice(mine: bool) -> SyncChoice {
    if mine {
        SyncChoice::Mine
    } else {
        SyncChoice::Mac
    }
}

/// The first thing the two sides do not have the same, but for what waits for her.
fn differs<'a, T: PartialEq>(
    [phone, mac]: &'a [BTreeMap<String, T>; 2],
    waits: &BTreeSet<&String>,
) -> Option<&'a String> {
    let mut all = phone.keys().chain(mac.keys());
    all.find(|one| !waits.contains(one) && phone.get(*one) != mac.get(*one))
}

/// Nobody takes a recording out, so each that was there still is, and once.
fn check_takes(on: On, before: &Takes, now: &Takes) -> Test {
    let gone = before.keys().find(|take| !now.contains_key(*take));
    let twice = now.iter().find(|(_, times)| **times > 1);
    match gone.or(twice.map(|(take, _)| take)) {
        Some(take) => Err(fail(
            "take",
            format!("{take} is {:?} times on {on:?}", now.get(take)),
        )),
        None => Ok(()),
    }
}

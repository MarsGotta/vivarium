//! Joining what the copy holds with what this device holds, over the version both started from: texts by paragraph, the front
//! matter by key and its lists by property, comments, conversations and logs without asking. It only decides; nothing here writes.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use vivarium_core::{
    JoinSide, Joined, Past, compare_texts, join_by_property, later_base, normalize_name,
};

use super::both::{Both, records, said_by_both};
use super::free::{beside_free, free, holds, identity_at};
use super::history::{made_at, mark_of};
use super::questions::{self, Holding, Question, QuestionKind};
use super::{MAX_UPLOAD, contradicted, look, orphans, spellings, things, union, uploads};
use crate::roots;
use crate::store::Directory;
use crate::store::git::{Git, Writing};

/// Where a work keeps its conversations.
const CONVERSATIONS: &str = ".vivarium/conversations/";

/// What this device writes: the path, what it holds now and what it will hold.
#[derive(Debug, Default)]
pub(crate) struct Side {
    pub(crate) path: String,
    pub(crate) was: Option<Vec<u8>>,
    pub(crate) now: Option<Vec<u8>>,
    /// The disk cannot hold a file at `path`: the version says `now`, and the folder is left as it is.
    pub(crate) carried: bool,
}

/// What joining comes to.
#[derive(Debug, Default)]
pub(crate) struct Join {
    pub(crate) writes: Vec<Side>,
    pub(crate) questions: Vec<Question>,
    /// The files the other side took to another place, as `(from, to)`.
    pub(crate) moved: Vec<(String, String)>,
    /// The joined version holds something neither version does, so it is made anew and not taken as it is in the copy.
    pub(crate) anew: bool,
}

/// A content the versions name could not be read: nothing of the join lands, and it is tried again.
#[derive(Clone, Copy, Debug)]
pub(super) struct Unread;

pub(super) fn read_blob(git: &Git, id: &str) -> Result<Vec<u8>, Unread> {
    let found = git.blobs(vec![id.to_owned()]).pop();
    found.map(|(_, bytes)| bytes).ok_or(Unread)
}

/// What a file comes to in the joined version. Only a deletion the versions decided takes one away.
enum Held {
    /// As this device's version has it.
    Leave,
    Hold(Vec<u8>),
    Remove,
}

/// The files of a version, each with git's id of its bytes.
pub(super) type Tree = BTreeMap<String, String>;

fn tree(git: &Git, commit: &str) -> Option<Tree> {
    let listed = git.read(&["ls-tree", "-r", "-z", "--full-tree", commit], &[])?;
    Some(
        listed
            .split(|byte| *byte == 0)
            .filter_map(|line| {
                let (meta, path) = std::str::from_utf8(line).ok()?.split_once('\t')?;
                let (mode, id) = meta.split_once(" blob ")?;
                // What no copy of hers holds is nothing the join has to do with: whoever can write there may put it there.
                let held = mode != "120000" && uploads(path);
                held.then(|| (path.to_owned(), id.to_owned()))
            })
            .collect(),
    )
}

/// The files a side took to another place since `base`, as git tells them.
fn renames(git: &Git, base: &str, side: &str) -> Vec<(String, String)> {
    let args = [
        "diff-tree",
        "-r",
        "-z",
        "-M",
        "--diff-filter=R",
        "--name-status",
        base,
        side,
    ];
    let told = git.read(&args, &[]).unwrap_or_default();
    let told = String::from_utf8_lossy(&told);
    let mut fields = told.split_terminator('\0');
    let mut found = Vec::new();
    while let (Some(_), Some(from), Some(to)) = (fields.next(), fields.next(), fields.next()) {
        if uploads(from) && uploads(to) {
            found.push((from.to_owned(), to.to_owned()));
        }
    }
    found
}

/// Has what one side changed in a file the other moved follow it: the base and the side that did not move it name it as the mover.
fn follow(moved: &[(String, String)], base: &mut Tree, other: &mut Tree) {
    for (from, to) in moved {
        // What is in a file stays in it rather than go to a name no device writes.
        if !holds(to) || other.contains_key(to) || !other.contains_key(from) {
            continue;
        }
        if let Some(id) = other.remove(from) {
            other.insert(to.clone(), id);
        }
        if let Some(id) = base.remove(from) {
            base.insert(to.clone(), id);
        }
    }
}

/// The three versions of everything.
#[derive(Default)]
pub(super) struct Trees {
    pub(super) base: Tree,
    pub(super) ours: Tree,
    pub(super) theirs: Tree,
    /// This device's files under the names it has them by.
    here: Tree,
    /// The names one of the versions held twice, folded into one.
    folded: BTreeSet<String>,
    /// The files the other side took to another place, with what hangs from each.
    came: Vec<(String, String)>,
}

/// Has a file both sides made, each spelling its name its own way (its case, or how an accent is written), go by the name this
/// device has it by: where the volume takes the two for one file, so must the join. A name that changed since `base` is a
/// rename, and is left as one.
fn respell(root: &Path, base: &Tree, here: &Tree, theirs: &mut Tree) {
    let new_here: BTreeMap<(u64, u64), &String> = here
        .keys()
        .filter(|path| !base.contains_key(*path) && !theirs.contains_key(*path))
        .filter_map(|path| Some((identity_at(root, path)?, path)))
        .collect();
    if new_here.is_empty() {
        return;
    }
    let others: Vec<(String, &String)> = theirs
        .keys()
        .filter(|path| !base.contains_key(*path) && !here.contains_key(*path))
        .filter_map(|path| Some((path.clone(), *new_here.get(&identity_at(root, path)?)?)))
        .collect();
    for (from, to) in others {
        if let Some(id) = theirs.remove(&from) {
            theirs.insert(to.clone(), id);
        }
    }
}

fn trees(git: &Git, base: Option<&str>, ours: &str, theirs: &str) -> Option<Trees> {
    let mut all = Trees {
        base: base.map_or_else(|| Some(Tree::new()), |base| tree(git, base))?,
        ours: tree(git, ours)?,
        theirs: tree(git, theirs)?,
        here: tree(git, ours)?,
        folded: BTreeSet::new(),
        came: Vec::new(),
    };
    for side in [&mut all.ours, &mut all.theirs] {
        let folded = spellings::fold(git, side, &all.base, &all.here).ok()?;
        all.folded.extend(folded);
    }
    spellings::fold_base(&mut all.base, &all.here);
    respell(git.root(), &all.base, &all.here, &mut all.theirs);
    if let Some(base) = base {
        let paths: BTreeSet<String> = [&all.base, &all.ours, &all.theirs]
            .into_iter()
            .flat_map(|tree| tree.keys().cloned())
            .collect();
        // Both told before either is followed, which changes what the base holds.
        let moved = |commit: &str, side: &Tree| {
            things::with_what_hangs(renames(git, base, commit), (&all.base, side), &paths)
        };
        let (by_them, by_us) = (moved(theirs, &all.theirs), moved(ours, &all.ours));
        follow(&by_them, &mut all.base, &mut all.ours);
        follow(&by_us, &mut all.base, &mut all.theirs);
        all.came = by_them;
    }
    Some(all)
}

/// How far back a file's versions are looked at for one the other side holds.
const PASTS: usize = 30;

/// What the file at `path` said in the versions of `from` that `since` does not hold, newest first.
pub(crate) fn past_states(git: &Git, from: &str, since: &str, path: &str) -> Vec<Past> {
    let not = format!("^{since}");
    let args = [
        "log",
        "-m",
        "--full-history",
        "--raw",
        "-z",
        "--no-abbrev",
        "--no-renames",
        "--no-show-signature",
        "--format=",
        from,
        &not,
    ];
    let told = git.read(&args, &[path]).unwrap_or_default();
    let mut ids: Vec<String> = Vec::new();
    for field in told.split(|byte| *byte == 0) {
        let meta = String::from_utf8_lossy(field);
        let written = meta.trim_start().strip_prefix(':');
        let id = written.and_then(|meta| meta.split_whitespace().nth(3));
        if let Some(id) = id.filter(|id| id.bytes().any(|byte| byte != b'0'))
            && ids.len() < PASTS
            && !ids.iter().any(|known| known == id)
        {
            ids.push(id.to_owned());
        }
    }
    let blobs = git.blobs(ids).into_iter();
    blobs
        .filter_map(|(id, bytes)| Some((id, String::from_utf8(bytes).ok()?)))
        .collect()
}

/// The device that is joining, which asks whatever has to be asked.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Asker<'a> {
    pub(crate) name: &'a str,
    pub(crate) id: &'a str,
}

pub(super) struct Joining<'a> {
    pub(super) asker: Asker<'a>,
    pub(super) git: &'a Git,
    /// The version both started from, this side's and the other's.
    versions: [Option<&'a str>; 3],
    pub(super) device: Option<String>,
    /// The other device's own mark, and when this side's version was made.
    device_id: Option<String>,
    asker_at: u32,
    pub(super) at: u32,
    pub(super) join: Join,
    /// What comes of something of the copy that is no file both histories agree on: the paths that belong together.
    pub(super) extras: Vec<Vec<String>>,
}

/// Whether `below` is a file inside the folder `file` would have to be.
fn inside(below: &str, file: &str) -> bool {
    below
        .strip_prefix(file)
        .is_some_and(|rest| rest.starts_with('/'))
}

impl Joining<'_> {
    /// What a version holds under `id`: nothing when it names none, which is not the same as not being able to read it.
    pub(super) fn read(&self, id: Option<&String>) -> Result<Option<Vec<u8>>, Unread> {
        id.map(|id| read_blob(self.git, id)).transpose()
    }

    pub(super) fn need(&self, id: Option<&String>) -> Result<Vec<u8>, Unread> {
        id.ok_or(Unread).and_then(|id| read_blob(self.git, id))
    }

    pub(super) fn ask(&mut self, path: &str, kind: QuestionKind, ids: [Option<&String>; 3]) {
        let [base, ours, theirs] = ids.map(|id| id.cloned());
        // What may not be asked about keeps the version that changed, as the join left it.
        if !questions::askable(path, kind) {
            return;
        }
        let id = Question::id_of(path, kind, [&base, &ours, &theirs]);
        self.join.questions.push(Question {
            id,
            path: path.to_owned(),
            kind,
            asker: Some(self.asker.name.to_owned()),
            asker_id: Some(self.asker.id.to_owned()),
            device: self.device.clone(),
            device_id: self.device_id.clone(),
            asker_at: self.asker_at,
            at: self.at,
            base,
            ours,
            theirs,
        });
    }

    /// What the file at `path` comes to.
    fn file(&mut self, path: &str, trees: &Trees) -> Result<Held, Unread> {
        let ids = [&trees.base, &trees.ours, &trees.theirs].map(|tree| tree.get(path));
        let [base, ours, theirs] = ids;
        // What was folded is a text no version holds yet, which no question could name: both are kept.
        if trees.folded.contains(path) && ours != theirs {
            return self.folded_both(path, trees, [ours, theirs]);
        }
        if ours == theirs || theirs == base {
            return Ok(Held::Leave);
        }
        if ours == base {
            return Ok(self.read(theirs)?.map_or(Held::Remove, Held::Hold));
        }
        match (ours, theirs) {
            (Some(_), Some(_)) => self.both(trees, path, ids).map(Held::Hold),
            // She deleted it here and changed it there, or the other way: it stays until she says.
            (None, Some(_)) => {
                self.ask(path, QuestionKind::Deleted, ids);
                self.need(theirs).map(Held::Hold)
            }
            (Some(_), None) => {
                self.ask(path, QuestionKind::Deleted, ids);
                Ok(Held::Leave)
            }
            (None, None) => Ok(Held::Leave),
        }
    }

    /// A later version both hold than the one they started from, when one side already took in part of the other's.
    fn shared_later(
        &self,
        path: &str,
        base: Option<&[u8]>,
        [ours, theirs]: [&[u8]; 2],
    ) -> Option<Past> {
        let [Some(since), Some(here), Some(there)] = self.versions else {
            return None;
        };
        let text = |bytes| std::str::from_utf8(bytes).ok();
        let here = past_states(self.git, here, since, path);
        let there = past_states(self.git, there, since, path);
        let sides = [
            (text(ours)?, here.as_slice()),
            (text(theirs)?, there.as_slice()),
        ];
        later_base(text(base?)?, sides).cloned()
    }

    fn folded_both(
        &mut self,
        path: &str,
        trees: &Trees,
        [ours, theirs]: [Option<&String>; 2],
    ) -> Result<Held, Unread> {
        let (ours, theirs) = (self.read(ours)?, self.read(theirs)?);
        let (Some(ours), Some(theirs)) = (ours.as_ref(), theirs.as_ref()) else {
            return Ok(ours.or(theirs).map_or(Held::Leave, Held::Hold));
        };
        Ok(match said_by_both(path, [ours, theirs], self.at) {
            Both::One(bytes) => Held::Hold(bytes),
            Both::Apart => {
                self.set_beside(trees, path, theirs)?;
                Held::Hold(ours.clone())
            }
        })
    }

    /// Keeps a second file beside the one at `path`, under the first free name, unless one already holds it.
    pub(super) fn set_beside(
        &mut self,
        trees: &Trees,
        path: &str,
        bytes: &[u8],
    ) -> Result<(), Unread> {
        let above = self.file_above(trees, path);
        for name in beside_free(self.git.root(), path, above) {
            let written = self.join.writes.iter().find(|side| side.path == name);
            let held = match written {
                Some(side) => side.now.clone(),
                None => {
                    let versions = [&trees.here, &trees.ours, &trees.theirs];
                    self.read(versions.iter().find_map(|tree| tree.get(&name)))?
                }
            };
            match held {
                Some(held) if held == bytes => return Ok(()),
                Some(_) => {}
                None if self.may_make(trees, &name) => {
                    // Neither version has it: the joined one is made anew.
                    self.join.anew = true;
                    return self.set_file(trees, name, Some(bytes.to_vec()));
                }
                None => {}
            }
        }
        Err(Unread)
    }

    /// A conversation renamed two ways is kept under both names.
    fn keep_other_name(
        &mut self,
        trees: &Trees,
        path: &str,
        base: Option<&[u8]>,
        [ours, theirs]: [&[u8]; 2],
    ) -> Result<(), Unread> {
        let Some((folder, _)) = path.split_once(CONVERSATIONS) else {
            return Ok(());
        };
        let Some((id, told)) = union::other_name(base, ours, theirs) else {
            return Ok(());
        };
        let beside = format!("{folder}{CONVERSATIONS}{id}.json");
        // One that is there is the one already kept, and may have gone on since: it is joined like any other.
        if self.holds_anywhere(trees, &beside) {
            return Ok(());
        }
        if self.may_make(trees, &beside) {
            return self.set_file(trees, beside, Some(told));
        }
        self.set_beside(trees, &beside, &told)
    }

    /// Whether any version, or what the join writes, has a file at `path`.
    fn holds_anywhere(&self, trees: &Trees, path: &str) -> bool {
        let versions = [&trees.here, &trees.ours, &trees.theirs];
        versions.iter().any(|tree| tree.contains_key(path))
            || self.join.writes.iter().any(|side| side.path == path)
    }

    /// Whether the file at `path` can be written: this device's versions hold one there under that very name, or the disk has
    /// room. Nothing else counts for a path that does not come from the versions both histories hold. Where the disk cannot
    /// hold a file at all there is nothing to be in the way of: the version alone keeps it.
    pub(super) fn may_make(&self, trees: &Trees, path: &str) -> bool {
        let root = self.git.root();
        trees.here.contains_key(path)
            || !holds(path)
            || (free(root, path) && !self.holds_in_the_way(trees, path))
    }

    /// Whether what the join leaves already holds what would be in the way, even when it has not been written yet: this name
    /// spelled another way, in its case or its accents, one file to the disk; a file above it; or one below it that is there
    /// already. A file never gives way to one the copy would put below it: that one goes elsewhere.
    fn holds_in_the_way(&self, trees: &Trees, path: &str) -> bool {
        let name = normalize_name(path);
        self.named(trees).any(|other| {
            let held = normalize_name(other);
            let same = other != path && held == name;
            same || inside(&name, &held)
                || inside(&held, &name) && self.is_there_already(trees, other)
        })
    }

    /// The names the joined space may hold.
    fn named<'b>(&'b self, trees: &'b Trees) -> impl Iterator<Item = &'b String> {
        let written = self.join.writes.iter().map(|side| &side.path);
        let held = trees.ours.keys().chain(trees.theirs.keys()).chain(written);
        held.filter(|path| self.will_hold_of(trees, path))
    }

    /// Whether this device's version holds `path`, or the join writes it.
    fn is_there_already(&self, trees: &Trees, path: &str) -> bool {
        let written = |side: &Side| side.path == path && side.now.is_some();
        trees.ours.contains_key(path) || self.join.writes.iter().any(written)
    }

    /// The part of `path` that the join holds as a file, when it holds one above it.
    fn file_above<'p>(&self, trees: &Trees, path: &'p str) -> Option<&'p str> {
        let held: BTreeSet<String> = self.named(trees).map(|held| normalize_name(held)).collect();
        let mut above = path.match_indices('/').map(|(end, _)| &path[..end]);
        above.find(|way| held.contains(&normalize_name(way)))
    }

    /// Whether the joined space may hold `path`: what the join writes says so, and else either version.
    fn will_hold_of(&self, trees: &Trees, path: &str) -> bool {
        let written = self.join.writes.iter().find(|side| side.path == path);
        written.map_or_else(
            || trees.ours.contains_key(path) || trees.theirs.contains_key(path),
            |side| side.now.is_some(),
        )
    }

    /// Both changed it, each in its own way.
    fn both(
        &mut self,
        trees: &Trees,
        path: &str,
        ids: [Option<&String>; 3],
    ) -> Result<Vec<u8>, Unread> {
        let [base, ours, theirs] = ids;
        let base = self.read(base)?;
        let (ours, theirs) = (self.need(ours)?, self.need(theirs)?);
        let base = base.as_deref();
        if let Some(joined) = records(path, [base, Some(&ours), Some(&theirs)], self.at) {
            self.keep_other_name(trees, path, base, [&ours, &theirs])?;
            return Ok(joined.unwrap_or(ours));
        }
        let Some(mut joined) = texts(path, base, &ours, &theirs) else {
            self.ask(path, QuestionKind::Whole, ids);
            return Ok(ours);
        };
        let mut ids = ids;
        let later = joined
            .whole()
            .is_none()
            .then(|| self.shared_later(path, base, [&ours, &theirs]))
            .flatten();
        if let Some((id, text)) = &later
            && let Some(again) = texts(path, Some(text.as_bytes()), &ours, &theirs)
        {
            joined = again;
            ids[0] = Some(id);
        }
        if let Some(whole) = joined.whole() {
            return Ok(whole.into_bytes());
        }
        self.ask(path, QuestionKind::Passages, ids);
        Ok(joined.settled(JoinSide::Ours).into_bytes())
    }
}

/// Two texts joined; none when one of them is no text.
pub(crate) fn texts(path: &str, base: Option<&[u8]>, ours: &[u8], theirs: &[u8]) -> Option<Joined> {
    let text = |bytes: &[u8]| {
        std::str::from_utf8(bytes)
            .ok()
            .filter(|text| !text.contains('\0'))
            .map(str::to_owned)
    };
    let (ours, theirs) = (text(ours)?, text(theirs)?);
    let base = base.and_then(text);
    let [base, mine, other] = roots::alike(path, [base.as_deref(), Some(&ours), Some(&theirs)]);
    let (ours, theirs) = (mine.as_deref()?, other.as_deref()?);
    Some(match base {
        Some(base) => join_by_property(&base, ours, theirs),
        None => compare_texts(ours, theirs),
    })
}

impl Joining<'_> {
    /// What no file alone tells: what was answered two ways, what goes together, and what is asked.
    fn after_the_files(&mut self, trees: &Trees) -> Result<(), Unread> {
        self.join.anew |= !trees.folded.is_empty();
        contradicted::reopen(self, trees)?;
        things::keep_whole(self, trees)?;
        self.file_questions(trees)?;
        orphans::keep(self, trees)?;
        look::last(self)
    }

    /// Whether the joined version holds a file at `path`.
    pub(super) fn will_hold(&self, trees: &Trees, path: &str) -> bool {
        let written = self.join.writes.iter().find(|side| side.path == path);
        written.map_or_else(|| trees.ours.contains_key(path), |side| side.now.is_some())
    }

    /// Notes paths that are written together and can be left out together.
    pub(super) fn apart(&mut self, paths: Vec<String>) {
        self.extras.push(paths);
    }

    pub(super) fn versions(&self) -> [Option<&str>; 3] {
        self.versions
    }

    pub(super) fn git(&self) -> &Git {
        self.git
    }

    /// The version of the copy being joined.
    pub(super) fn tip(&self) -> Option<&str> {
        self.versions[2]
    }

    /// The questions the folder holds once this join lands.
    pub(super) fn in_folder(&self, trees: &Trees) -> Vec<Question> {
        let in_folder = |path: &&String| path.starts_with(questions::FOLDER);
        let written = self.join.writes.iter().map(|side| &side.path);
        let paths: BTreeSet<&String> = trees.ours.keys().chain(written).filter(in_folder).collect();
        paths
            .into_iter()
            .filter_map(|path| {
                let side = self.join.writes.iter().find(|side| side.path == *path);
                let bytes = match side {
                    Some(side) => side.now.clone(),
                    None => self.read(trees.ours.get(path)).ok().flatten(),
                };
                let question = Question::read(&bytes?)?;
                (question.file() == *path).then_some(question)
            })
            .collect()
    }

    /// The questions she is shown once this join lands: read from the folder as the join leaves it, never from what only the
    /// copy held before it.
    fn asked_after(&self, trees: &Trees) -> Vec<Question> {
        let read = self.in_folder(trees);
        let holds = |path: &str| self.will_hold(trees, path);
        let holding = Holding {
            tip: self.versions[2],
            holds: &holds,
        };
        let shown = questions::showable(self.git, read, &holding);
        shown.into_iter().map(|(question, _)| question).collect()
    }

    /// Has the file at `path` hold `now` once the join lands, whatever the join had for it.
    pub(super) fn set_file(
        &mut self,
        trees: &Trees,
        path: String,
        now: Option<Vec<u8>>,
    ) -> Result<(), Unread> {
        // The last door of a join: whatever asked for it, nothing is written where no copy of hers writes.
        if !uploads(&path) {
            return Ok(());
        }
        if let Some(side) = self.join.writes.iter_mut().find(|side| side.path == path) {
            side.now = now;
            return Ok(());
        }
        let was = self.read(trees.here.get(&path))?;
        // One no device writes is left to the version, unless it is here: then it is a file like any other.
        let here =
            || Directory::open(self.git.root()).and_then(|space| space.read(Path::new(&path)));
        let carried = !holds(&path) && here().is_err();
        let side = Side {
            path,
            was,
            now,
            carried,
        };
        self.join.writes.push(side);
        Ok(())
    }

    /// Whether the folder's file is too big for any version to hold, so that no version says what she has there.
    fn outgrown(&self, path: &str) -> bool {
        let found = std::fs::symlink_metadata(self.git.root().join(path));
        found.is_ok_and(|found| found.is_file() && found.len() > MAX_UPLOAD)
    }

    /// Leaves such a file as it is, whatever the versions decided: what the other device made of it goes beside it.
    fn leave_outgrown(&mut self, path: &str, trees: &Trees) -> Result<(), Unread> {
        let theirs = trees.theirs.get(path);
        if theirs == trees.base.get(path) {
            return Ok(());
        }
        match self.read(theirs)? {
            Some(theirs) => self.set_beside(trees, path, &theirs),
            None => Ok(()),
        }
    }

    /// Notes what the folder has to change at `path`.
    fn land(&mut self, path: &str, trees: &Trees) -> Result<(), Unread> {
        if self.outgrown(path) {
            return self.leave_outgrown(path, trees);
        }
        let decided = self.file(path, trees)?;
        let ours = trees.ours.get(path);
        // A file no version changes is not read at all.
        if matches!(decided, Held::Leave) && ours == trees.here.get(path) {
            return Ok(());
        }
        let now = match decided {
            Held::Leave => self.read(ours)?,
            Held::Hold(bytes) => Some(bytes),
            Held::Remove => None,
        };
        self.note(path, trees, now)
    }

    fn note(&mut self, path: &str, trees: &Trees, now: Option<Vec<u8>>) -> Result<(), Unread> {
        // A name `set_beside` already wrote keeps what it was given.
        let was = self.read(trees.here.get(path))?;
        if was == now || self.join.writes.iter().any(|side| side.path == path) {
            return Ok(());
        }
        match now {
            Some(bytes) if self.in_the_way(trees, path, &bytes) => {
                self.set_beside(trees, path, &bytes)
            }
            now => self.set_file(trees, path.to_owned(), now),
        }
    }

    /// Whether something that no version holds is where `bytes` would go, and says something else.
    fn in_the_way(&self, trees: &Trees, path: &str, bytes: &[u8]) -> bool {
        !self.may_make(trees, path)
            && !self.renamed_to(trees, path)
            && std::fs::read(self.git.root().join(path)).ok().as_deref() != Some(bytes)
    }

    /// Whether what is there is a file the join takes away, which `path` is the other side's new spelling of.
    fn renamed_to(&self, trees: &Trees, path: &str) -> bool {
        let root = self.git.root();
        let there = identity_at(root, path);
        let goes = |held: &&String| {
            !trees.theirs.contains_key(*held) && trees.base.get(*held) == trees.ours.get(*held)
        };
        let mut gone = trees.here.keys().filter(goes);
        there.is_some() && gone.any(|held| identity_at(root, held) == there)
    }

    /// Writes each new question as a file of the space, unless one she is shown asks the same. One about a later wording takes
    /// the older one's place.
    ///
    /// The join ends by looking: whatever it did not take from both sides has, in the space it leaves, a question she is shown.
    /// Where one cannot be shown, the other version is kept beside this device's, and the rest of the join lands.
    fn file_questions(&mut self, trees: &Trees) -> Result<(), Unread> {
        let clashes = std::mem::take(&mut self.join.questions);
        if clashes.is_empty() {
            return Ok(());
        }
        let mut known = self.asked_after(trees);
        for question in &clashes {
            // One whose file cannot be written is shown to nobody, and `keep_the_unasked` sees to what it was about.
            let told = self.may_make(trees, &question.file());
            if !told || known.iter().any(|known| known.repeats(question)) {
                continue;
            }
            let bytes = serde_json::to_vec_pretty(question).map_err(|_| Unread)?;
            let (older, kept): (Vec<Question>, Vec<Question>) = known
                .into_iter()
                .partition(|known| question.replaces(known));
            known = kept;
            for older in older {
                self.set_file(trees, older.file(), None)?;
            }
            // Over whatever is under its name and is no question she is shown.
            self.set_file(trees, question.file(), Some(bytes))?;
            known.push(question.clone());
            self.join.questions.push(question.clone());
        }
        self.keep_the_unasked(trees, &clashes)
    }

    /// A clash that no question she is shown covers, as of a file too big for the copy: a deletion left the file there, and of two
    /// versions the other one is kept beside this device's.
    fn keep_the_unasked(&mut self, trees: &Trees, clashes: &[Question]) -> Result<(), Unread> {
        let shown = self.asked_after(trees);
        let unasked = |clash: &&Question| !shown.iter().any(|shown| shown.repeats(clash));
        for clash in clashes.iter().filter(unasked) {
            self.join
                .questions
                .retain(|question| question.id != clash.id);
            self.set_file(trees, clash.file(), None)?;
            if clash.kind != QuestionKind::Deleted {
                let theirs = self.need(clash.theirs.as_ref())?;
                self.set_beside(trees, &clash.path, &theirs)?;
            }
        }
        self.join.writes.retain(|side| side.was != side.now);
        Ok(())
    }
}

/// A file that is there with other words than the ones the copy brings, with no version both started from: what it holds then,
/// and the question to ask about it.
pub(crate) fn meet(
    git: &Git,
    path: &str,
    [ours, theirs]: [&[u8]; 2],
    who: (Option<String>, u32),
    asker: Asker<'_>,
) -> Option<(Vec<u8>, Option<Question>)> {
    let mut joining = loose(git, who, asker);
    let (ours, theirs) = (keep_blob(git, ours)?, keep_blob(git, theirs)?);
    // A file the download finds has no versions beside it.
    let trees = Trees::default();
    let ids = [None, Some(&ours), Some(&theirs)];
    let held = joining.both(&trees, path, ids).ok()?;
    Some((held, joining.join.questions.pop()))
}

/// What a file comes to when she changed it while the version held something else for it: joined over what the disk had before,
/// or asked about. `versions` are that, hers and the version's; none where a side has no file.
pub(crate) fn contest(
    git: &Git,
    path: &str,
    versions: [Option<&[u8]>; 3],
    who: (Option<String>, u32),
    asker: Asker<'_>,
) -> Option<(Vec<u8>, Option<Question>)> {
    let mut joining = loose(git, who, asker);
    let kept = |bytes: Option<&[u8]>| match bytes {
        Some(bytes) => keep_blob(git, bytes).map(Some),
        None => Some(None),
    };
    let [base, ours, theirs] = versions;
    let ids = [kept(base)?, kept(ours)?, kept(theirs)?];
    let ids = [ids[0].as_ref(), ids[1].as_ref(), ids[2].as_ref()];
    let held = match (ours, theirs) {
        (Some(_), Some(_)) => joining.both(&Trees::default(), path, ids).ok()?,
        // One of them took it away: what is left stays until she says.
        (left, other) => {
            joining.ask(path, QuestionKind::Deleted, ids);
            left.or(other)?.to_vec()
        }
    };
    Some((held, joining.join.questions.pop()))
}

/// Git's id of these bytes, which it keeps.
fn keep_blob(git: &Git, bytes: &[u8]) -> Option<String> {
    let writing = Writing {
        input: Some(bytes),
        ..Writing::default()
    };
    let args = ["hash-object", "-w", "--no-filters", "--stdin"];
    let id = git.write(&args, &[], writing)?;
    Some(String::from_utf8_lossy(&id).trim().to_owned())
}

/// A join of files that no version of the copy is being joined for.
fn loose<'a>(git: &'a Git, (device, at): (Option<String>, u32), asker: Asker<'a>) -> Joining<'a> {
    Joining {
        asker,
        git,
        versions: [None; 3],
        device_id: None,
        asker_at: 0,
        device,
        at,
        join: Join::default(),
        extras: Vec::new(),
    }
}

/// Joins the version `theirs` of the copy with `ours`, both from `base`. `who` is the other side's device and when it wrote.
pub(crate) fn join(
    git: &Git,
    [base, ours, theirs]: [Option<&str>; 3],
    (device, at): (Option<String>, u32),
    asker: Asker<'_>,
) -> Option<Join> {
    let trees = trees(git, base, ours?, theirs?)?;
    let paths: BTreeSet<&String> = [&trees.base, &trees.ours, &trees.theirs, &trees.here]
        .into_iter()
        .flat_map(|tree| tree.keys())
        .filter(|path| uploads(path))
        .collect();
    let mut joining = Joining {
        asker,
        git,
        versions: [base, ours, theirs],
        device_id: theirs.and_then(|theirs| mark_of(git, theirs)),
        asker_at: ours.map_or(0, |ours| made_at(git, ours)),
        device,
        at,
        join: Join::default(),
        extras: Vec::new(),
    };
    for path in paths {
        joining.land(path, &trees).ok()?;
    }
    joining.after_the_files(&trees).ok()?;
    joining.join.moved = trees.came;
    Some(joining.join)
}

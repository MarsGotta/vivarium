//! What another program did to the texts of the open work. A look at the folder is compared with what each text held; what Vivarium
//! did itself is taken in first, so what differs is somebody else's. Several changes in a row are told once, when they stop.

use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use serde::Serialize;
use ts_rs::TS;
use vivarium_core::{ChangedPassage, HeaderFault, PieceKind, RootHeader, changed_passages, split};

use crate::kit::templates::root_types_of;
use crate::store::layout::{self, PlaceKind};
use crate::store::{self, Directory, LastVersion, Own, TextStamp, Texts, text_stamp, texts_now};
use crate::text::titles;
use crate::tree;
use crate::writing::payload::{OutsidePassage, OutsidePiece, OutsidePieceKind};

/// How long the folder must have been quiet before its changes are told.
const QUIET: Duration = Duration::from_secs(2);

/// What became of a text of the work.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum OutsideKind {
    /// It says something else.
    Changed,
    /// It was not there.
    New,
    /// It is not in its folder any more.
    Missing,
    /// It is the same one, with another file name or in another folder.
    Renamed,
    /// What it holds now cannot be read: the last good text is shown meanwhile.
    Unreadable,
}

/// A text of the work that another program changed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OutsideFile {
    /// Where it is in the work now, or where it was when it is missing.
    pub id: String,
    /// Where it was before, when it has another place.
    pub was: Option<String>,
    /// What it is in the work.
    pub place: PlaceKind,
    /// What it is called: its title, or its place in the tree.
    pub name: String,
    /// The type its header says, for its icon.
    pub type_id: Option<String>,
    /// What became of it.
    pub change: OutsideKind,
}

/// What other programs changed in the open work since it was last told.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OutsideNotice {
    /// The work.
    pub work_id: String,
    /// When the last of them changed, in seconds since 1970.
    pub at: u32,
    /// Whether a version holds what they said before.
    pub kept: bool,
    /// The texts, in the order of their places.
    pub files: Vec<OutsideFile>,
}

/// What a text held at the last look, and what tells whether it may have changed since.
struct Held {
    stamp: Option<TextStamp>,
    bytes: Vec<u8>,
}

/// What a text held before the changes that are still to be told, and what they left.
struct Waiting {
    before: Option<Vec<u8>>,
    after: Option<Vec<u8>>,
    /// Whether Vivarium wrote or removed the text since: what it did is what the last version must have.
    overtaken: bool,
}

/// One text whose change is ready to be told.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Turned {
    pub(crate) path: PathBuf,
    pub(crate) was: Option<PathBuf>,
    pub(crate) before: Option<Vec<u8>>,
    pub(crate) after: Option<Vec<u8>>,
    pub(crate) kind: OutsideKind,
    /// Whether Vivarium wrote, removed or moved it after the other program did.
    pub(crate) overtaken: bool,
    /// The places Vivarium took it from after it was ready.
    pub(crate) left: Vec<PathBuf>,
}

/// The texts of the open work as the watcher knows them.
pub(crate) struct Watched {
    pub(crate) work_id: String,
    pub(crate) work: Directory,
    /// When Vivarium was last in the work before this opening: what changed later, it did not write.
    since: Option<SystemTime>,
    /// Whether what changed while the work was closed is still to be looked at.
    new: bool,
    known: BTreeMap<PathBuf, Held>,
    /// The last text that could be read of each one that cannot be read now.
    good: BTreeMap<PathBuf, Vec<u8>>,
    waiting: BTreeMap<PathBuf, Waiting>,
    moved_at: Option<Instant>,
    /// What each text said before the changes the author was told and has not looked at.
    told: BTreeMap<PathBuf, Option<Vec<u8>>>,
}

impl Watched {
    /// Reads what every text says as the work opens, before the app shows any of it: whatever changes from then on is told, however
    /// long the first look takes to come.
    pub(crate) fn new(work_id: &str, work: Directory, since: Option<SystemTime>) -> Self {
        let mut known = BTreeMap::new();
        for (path, stamp) in texts_now(&work) {
            if let Ok(bytes) = work.read(&path) {
                let stamp = Some(stamp);
                known.insert(path, Held { stamp, bytes });
            }
        }
        Self {
            work_id: work_id.to_owned(),
            work,
            since,
            new: true,
            known,
            good: BTreeMap::new(),
            waiting: BTreeMap::new(),
            moved_at: None,
            told: BTreeMap::new(),
        }
    }

    pub(crate) fn is_new(&self) -> bool {
        self.new
    }

    /// Whether a change of `path` was seen and is still to be told: a test waits for that instead of for a time.
    #[cfg(test)]
    pub(crate) fn has_seen(&self, path: &Path) -> bool {
        self.waiting.contains_key(path)
    }

    /// Takes in what Vivarium did to the texts, in order.
    pub(crate) fn did(&mut self, done: Vec<Own>) {
        for own in done {
            match own {
                Own::Wrote(path, bytes) => self.wrote(&path, bytes),
                Own::Gone(path) => self.gone(&path),
                Own::Moved(from, to) => self.moved(&from, &to),
            }
        }
    }

    fn wrote(&mut self, path: &Path, bytes: Vec<u8>) {
        let Some(path) = written(&self.work, path) else {
            return;
        };
        self.good.remove(&path);
        self.overtake(&path);
        self.known.insert(path, Held { stamp: None, bytes });
    }

    fn gone(&mut self, path: &Path) {
        let Some(path) = inside(&self.work, path) else {
            return;
        };
        self.good.retain(|held, _| !held.starts_with(&path));
        self.known.retain(|held, _| !held.starts_with(&path));
        self.overtake(&path);
    }

    /// Vivarium did something to `path`, itself or a folder, after what waits to be told of it.
    fn overtake(&mut self, path: &Path) {
        for (held, waiting) in &mut self.waiting {
            waiting.overtaken |= held.starts_with(path);
        }
    }

    fn moved(&mut self, from: &Path, to: &Path) {
        let Some((was, now)) = places(&self.work, from, to) else {
            return;
        };
        carry(&mut self.good, &was, now.as_deref());
        carry(&mut self.waiting, &was, now.as_deref());
        carry(&mut self.told, &was, now.as_deref());
        carry(&mut self.known, &was, now.as_deref());
        // And what comes out of one is a text Vivarium put there, not one another program made.
        if let Some(now) = now.filter(|_| !listed(&was))
            && let Ok(bytes) = self.work.read(&now)
        {
            self.wrote(to, bytes);
        }
    }

    /// The first look at a work, whose texts the last version has as `kept`: one that is not as that version has it changed outside
    /// when that was after Vivarium was last here. `ours` tells the ones Vivarium wrote since the app started and no version has yet.
    /// The others are returned: what she saved, and the app stopped before a version had it.
    pub(crate) fn begin(
        &mut self,
        kept: Option<LastVersion>,
        ours: impl Fn(&Path, &[u8]) -> bool,
    ) -> Vec<(PathBuf, Vec<u8>)> {
        self.new = false;
        let (Some(kept), Some(since)) = (kept, self.since) else {
            return Vec::new();
        };
        let known = std::mem::take(&mut self.known);
        let unrecorded = self.begin_from(kept, &known, since, ours);
        self.known = known;
        unrecorded
    }

    fn begin_from(
        &mut self,
        kept: LastVersion,
        known: &BTreeMap<PathBuf, Held>,
        since: SystemTime,
        ours: impl Fn(&Path, &[u8]) -> bool,
    ) -> Vec<(PathBuf, Vec<u8>)> {
        let mut unrecorded = Vec::new();
        for (path, held) in known {
            let last = kept.get(path);
            let before = last.and_then(Option::as_ref);
            if before == Some(&held.bytes) || ours(&self.work.path().join(path), &held.bytes) {
                continue;
            }
            if let Some(good) = before.filter(|good| !readable(&held.bytes, Some(good))) {
                self.good.insert(path.clone(), good.clone());
            }
            if held.stamp.is_some_and(|stamp| stamp.changed_after(since)) {
                self.wait(path, before.cloned(), Some(held.bytes.clone()));
            } else if last.is_some() {
                unrecorded.push((path.clone(), held.bytes.clone()));
            }
        }
        for (path, bytes) in kept {
            let gone = bytes.filter(|_| !known.contains_key(&path));
            if gone.is_some() && folder_changed_after(&self.work, &path, since) {
                self.wait(&path, gone, None);
            }
        }
        unrecorded
    }

    fn wait(&mut self, path: &Path, before: Option<Vec<u8>>, after: Option<Vec<u8>>) {
        self.moved_at = Some(Instant::now());
        match self.waiting.get_mut(path) {
            Some(waiting) => waiting.after = after,
            None => {
                let overtaken = false;
                self.waiting.insert(
                    path.to_owned(),
                    Waiting {
                        before,
                        after,
                        overtaken,
                    },
                );
            }
        }
    }

    /// Compares what `now` says of the folder with what is known. Only a text whose stamp differs is read.
    pub(crate) fn compare(&mut self, now: &Texts) {
        let known = &self.known;
        // What Vivarium wrote has no stamp yet: it is read whatever the folder says of it, gone included.
        let differing: BTreeSet<PathBuf> = known
            .iter()
            .filter(|(path, held)| held.stamp.is_none() || held.stamp.as_ref() != now.get(*path))
            .map(|(path, _)| path.clone())
            .chain(
                now.keys()
                    .filter(|path| !known.contains_key(*path))
                    .cloned(),
            )
            .collect();
        for path in differing {
            self.look_at(&path);
        }
    }

    /// Reads one text again. Its stamp is taken before its bytes, so a change made meanwhile is seen at the next look.
    fn look_at(&mut self, path: &Path) {
        let stamp = text_stamp(&self.work.path().join(path));
        let after = match (stamp.is_some(), self.work.read(path)) {
            (true, Ok(bytes)) => Some(bytes),
            // It is there and cannot be read now: nothing says it changed.
            (true, Err(_)) => return,
            (false, _) => None,
        };
        let before = self.known.remove(path).map(|held| held.bytes);
        if let Some(bytes) = &after {
            let bytes = bytes.clone();
            self.known.insert(path.to_owned(), Held { stamp, bytes });
        }
        if before != after {
            self.keep_good(path, before.as_deref(), after.as_deref());
            self.wait(path, before, after);
        }
    }

    fn keep_good(&mut self, path: &Path, before: Option<&[u8]>, after: Option<&[u8]>) {
        let last = self.good.get(path).map(Vec::as_slice).or(before);
        match (last, after) {
            (Some(good), Some(now)) if !readable(now, Some(good)) => {
                let good = good.to_owned();
                self.good.entry(path.to_owned()).or_insert(good);
            }
            _ => {
                self.good.remove(path);
            }
        }
    }

    /// The last text that could be read of `path`, when `now` cannot.
    pub(crate) fn good_text(&self, path: &Path, now: &[u8]) -> Option<&[u8]> {
        let known = || Some(self.known.get(path)?.bytes.as_slice());
        let good = self.good.get(path).map(Vec::as_slice).or_else(known)?;
        (good != now && !readable(now, Some(good))).then_some(good)
    }

    /// The texts that cannot be read now, each with its last good one. Each file is asked again: the folder may not have been looked
    /// at since Vivarium or another program put it right, or took it away.
    pub(crate) fn unreadable(&self) -> Vec<(&Path, &[u8])> {
        self.good
            .iter()
            .filter(|(path, _)| match self.work.read(path) {
                Ok(now) => self.good_text(path, &now).is_some(),
                // One that is there and cannot be opened is still not read.
                Err(_) => text_stamp(&self.work.path().join(path)).is_some(),
            })
            .map(|(path, good)| (path.as_path(), good.as_slice()))
            .collect()
    }

    /// What is ready to be told: the changes that stopped, once the author is not writing.
    pub(crate) fn settled(&mut self, writing: bool) -> Vec<Turned> {
        let quiet = self.moved_at.is_some_and(|at| at.elapsed() >= QUIET);
        if writing || !quiet {
            return Vec::new();
        }
        self.moved_at = None;
        let waiting = std::mem::take(&mut self.waiting);
        turned(waiting)
    }

    /// Keeps what a text said before the change being told. Of several the author has not looked at, the first counts.
    pub(crate) fn tell(&mut self, turned: &Turned) {
        let first = turned.was.as_ref().and_then(|was| self.told.remove(was));
        let before = first.unwrap_or_else(|| turned.before.clone());
        self.told.entry(turned.path.clone()).or_insert(before);
    }

    /// What a text said before the changes the author was told; none when she was told nothing of it.
    pub(crate) fn before(&self, path: &Path) -> Option<&Option<Vec<u8>>> {
        self.told.get(path)
    }

    /// The author looked at what she was told.
    pub(crate) fn seen(&mut self) {
        self.told.clear();
    }

    /// Whether any other text of the work names this file, so that something would lead nowhere without it.
    pub(crate) fn names(&self, path: &Path) -> bool {
        let Some(name) = path.file_name().map(|name| name.as_encoded_bytes()) else {
            return false;
        };
        let holds = |held: &Held| held.bytes.windows(name.len()).any(|part| part == name);
        self.known.values().any(holds)
    }
}

fn inside(work: &Directory, path: &Path) -> Option<PathBuf> {
    Some(path.strip_prefix(work.path()).ok()?.to_owned())
}

/// The text of `work` that writing `path` makes: none in a hidden folder, which no look at the folder lists.
fn written(work: &Directory, path: &Path) -> Option<PathBuf> {
    inside(work, path).filter(|path| store::is_markdown(path))
}

/// Where a move inside `work` took something from, and where to: nowhere when that is a hidden folder, as what goes there is no
/// longer a text of the work.
fn places(work: &Directory, from: &Path, to: &Path) -> Option<(PathBuf, Option<PathBuf>)> {
    let was = inside(work, from)?;
    Some((was, inside(work, to).filter(|now| listed(now))))
}

/// Takes into `turned` what Vivarium did to the texts of `work` since they were ready, as `Watched::did` takes it into what still
/// waits.
pub(crate) fn did_since(work: &Directory, turned: &mut [Turned], done: &[Own]) {
    for own in done {
        match own {
            Own::Wrote(path, _) => overtake(turned, written(work, path).as_deref()),
            Own::Gone(path) => overtake(turned, inside(work, path).as_deref()),
            Own::Moved(from, to) => take_along(work, turned, from, to),
        }
    }
}

fn overtake(turned: &mut [Turned], path: Option<&Path>) {
    let Some(path) = path else {
        return;
    };
    for one in turned {
        one.overtaken |= one.path.starts_with(path);
    }
}

fn take_along(work: &Directory, turned: &mut [Turned], from: &Path, to: &Path) {
    let Some((was, now)) = places(work, from, to) else {
        return;
    };
    let Some(now) = now else {
        // Out of the texts of the work, it is as gone as one that was removed.
        return overtake(turned, Some(&was));
    };
    for one in turned.iter_mut() {
        if let Some(place) = taken_to(&one.path, &was, &now) {
            one.left.push(std::mem::replace(&mut one.path, place));
            one.overtaken = true;
        }
    }
    // What comes out of a hidden folder was written there.
    if !listed(&was) {
        overtake(turned, Some(&now));
    }
}

/// Where `path` is once `from`, itself or a folder of it, is at `to`; none when it is not under `from`.
fn taken_to(path: &Path, from: &Path, to: &Path) -> Option<PathBuf> {
    let rest = path.strip_prefix(from).ok()?;
    Some(if rest.as_os_str().is_empty() {
        to.to_owned()
    } else {
        to.join(rest)
    })
}

/// Whether a look at the folder lists what is at `path`: nothing in a hidden folder.
fn listed(path: &Path) -> bool {
    path.components().all(layout::visible_component)
}

/// Takes what is kept under `from`, itself or a folder of it, to `to`, or drops it when it leaves the work.
fn carry<T>(kept: &mut BTreeMap<PathBuf, T>, from: &Path, to: Option<&Path>) {
    let going: Vec<PathBuf> = kept
        .keys()
        .filter(|path| path.starts_with(from))
        .cloned()
        .collect();
    for path in going {
        let Some(value) = kept.remove(&path) else {
            continue;
        };
        if let Some(place) = to.and_then(|to| taken_to(&path, from, to)) {
            kept.insert(place, value);
        }
    }
}

/// Whether the folder a text was in, or the nearest one left of it, changed after `since`: something went from it then.
fn folder_changed_after(work: &Directory, path: &Path, since: SystemTime) -> bool {
    path.ancestors()
        .skip(1)
        .find_map(|folder| std::fs::symlink_metadata(work.path().join(folder)).ok())
        .and_then(|meta| meta.modified().ok())
        .is_some_and(|at| at > since)
}

/// Whether a text can be used: it is text, its header reads, and it is not a file somebody left half written. `good` is the last one
/// that could: one that had a header, or words, and has none now is not whole.
pub(crate) fn readable(bytes: &[u8], good: Option<&[u8]>) -> bool {
    let Ok(text) = std::str::from_utf8(bytes) else {
        return false;
    };
    let front = split(text).front;
    if !front.is_empty() {
        return RootHeader::fault(front) != Some(HeaderFault::Unreadable);
    }
    let good = good.and_then(|good| std::str::from_utf8(good).ok());
    let had_header = good.is_some_and(|good| !split(good).front.is_empty());
    let had_words = good.is_some_and(|good| !good.trim().is_empty());
    let cut = had_header && text.trim_start_matches('\u{feff}').starts_with("---");
    let emptied = had_words && text.trim().is_empty();
    !cut && !emptied
}

fn turned(waiting: BTreeMap<PathBuf, Waiting>) -> Vec<Turned> {
    let mut all: Vec<Turned> = waiting
        .into_iter()
        .filter(|(_, waiting)| waiting.before != waiting.after)
        .map(|(path, waiting)| {
            let Waiting {
                before,
                after,
                overtaken,
            } = waiting;
            let kind = match (&before, &after) {
                (None, _) => OutsideKind::New,
                (_, None) => OutsideKind::Missing,
                (Some(before), Some(after)) if !readable(after, Some(before)) => {
                    OutsideKind::Unreadable
                }
                _ => OutsideKind::Changed,
            };
            Turned {
                path,
                was: None,
                before,
                after,
                kind,
                overtaken,
                left: Vec::new(),
            }
        })
        .collect();
    pair_renamed(&mut all);
    all
}

/// Makes one of each text that went from a place and came to another.
fn pair_renamed(all: &mut Vec<Turned>) {
    let missing: Vec<usize> = kinds(all, OutsideKind::Missing);
    let mut paired = BTreeSet::new();
    for alike in [same_file, same_bytes, same_name] {
        let new = kinds(all, OutsideKind::New);
        let could_be: Vec<(usize, usize)> = missing
            .iter()
            .filter(|from| !paired.contains(*from))
            .flat_map(|&from| new.iter().map(move |&to| (from, to)))
            .filter(|&(from, to)| alike(&all[from], &all[to]))
            .collect();
        for &(from, to) in &could_be {
            // Two that could be the same one say nothing, whether they went or came.
            let rivals = could_be
                .iter()
                .filter(|(gone, come)| *gone == from || *come == to)
                .count();
            if rivals > 1 {
                continue;
            }
            let gone = all[from].clone();
            let come = &mut all[to];
            come.was = Some(gone.path);
            come.before = gone.before;
            come.kind = OutsideKind::Renamed;
            come.overtaken |= gone.overtaken;
            paired.insert(from);
        }
    }
    let mut at = 0;
    all.retain(|_| {
        at += 1;
        !paired.contains(&(at - 1))
    });
}

fn kinds(all: &[Turned], kind: OutsideKind) -> Vec<usize> {
    (0..all.len()).filter(|&at| all[at].kind == kind).collect()
}

fn same_file(from: &Turned, to: &Turned) -> bool {
    same_bytes(from, to) && from.path.file_name() == to.path.file_name()
}

fn same_bytes(from: &Turned, to: &Turned) -> bool {
    from.before == to.after
}

/// Whether two texts say they are the same thing: the same kind of file, with the same type and the same title in their header.
fn same_name(from: &Turned, to: &Turned) -> bool {
    let named = |bytes: &Option<Vec<u8>>| {
        let text = std::str::from_utf8(bytes.as_deref()?).ok()?;
        let header = RootHeader::read(split(text).front)?;
        let title = header.text("title")?.trim().to_owned();
        Some((header.text("type")?.to_owned(), title))
    };
    let title = named(&from.before);
    title.as_ref().is_some_and(|(_, title)| !title.is_empty())
        && title == named(&to.after)
        && from.path.components().next() == to.path.components().next()
}

/// What changed between two states of a text of the work in `work`: its fields, by the name its kit gives them, then its
/// paragraphs.
pub(crate) fn passages_between(work: &Path, [before, now]: [&str; 2]) -> Vec<OutsidePassage> {
    let header = RootHeader::read(split(now).front);
    let type_id = header.as_ref().and_then(|header| header.text("type"));
    let kinds = &root_types_of(work);
    let kind = kinds.iter().find(|kind| Some(kind.id.as_str()) == type_id);
    let label = |key: &str| {
        kind.and_then(|kind| kind.fields.iter().find(|field| field.key == key))
            .map_or_else(|| key.to_owned(), |field| field.label.clone())
    };
    changed_passages(before, now)
        .into_iter()
        .map(|passage| shown(passage, label))
        .collect()
}

#[cfg(test)]
mod tests;

/// How often the folder is looked at.
pub(crate) const LOOK: Duration = Duration::from_secs(1);

/// How long after the author last typed her changes are told: never while she writes.
pub(crate) const WRITING: Duration = Duration::from_secs(3);

/// What a file that only says where another one is has in its header.
pub(crate) const POINTS_ELSEWHERE: &str = "superseded_by";

/// The work somebody watches, with what stands in its place in the space.
pub(crate) struct Work {
    pub(crate) space: Directory,
    pub(crate) work: Directory,
    pub(crate) work_id: String,
    pub(crate) fresh: bool,
}

/// Whether what another program left in a text that Vivarium changed since is in a version already, or was nothing to keep.
pub(crate) fn has_its_version(work: &Work, one: &Turned) -> bool {
    let Some(theirs) = &one.after else {
        return one.overtaken;
    };
    let place = format!("{}/{}", work.work_id, one.path.display());
    one.overtaken
        && store::text_known(work.space.path(), "HEAD", &[&place], &store::hash(theirs)).is_some()
}

/// What the texts that Vivarium changed since hold now, or none for the ones it removed.
pub(crate) fn as_they_are(work: &Directory, turned: &[Turned]) -> Vec<(PathBuf, Option<Vec<u8>>)> {
    turned
        .iter()
        .filter(|one| one.overtaken)
        .flat_map(|one| one.was.iter().chain(&one.left).chain([&one.path]))
        .filter_map(|path| {
            let there = store::text_stamp(&work.path().join(path)).is_some();
            let bytes = work.read(path).ok();
            // One that is there and cannot be read now says nothing.
            (bytes.is_some() == there).then(|| (path.clone(), bytes))
        })
        .collect()
}

/// When the last of the texts changed, in seconds since 1970.
pub(crate) fn last_change(work: &Directory, files: &[OutsideFile]) -> u32 {
    let changed = files
        .iter()
        .filter_map(|file| store::text_stamp(&work.path().join(&file.id)))
        .map(store::TextStamp::seconds)
        .max();
    let now = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    changed
        .and_then(|seconds| u32::try_from(seconds).ok())
        .unwrap_or_else(|| u32::try_from(now).unwrap_or(u32::MAX))
}

/// What the file `id` is called: a branch of the tree by its number, any other by its title. `tree` keeps the
/// branches of `work`, read for the first file that may be one of them, for the files named after it.
pub(crate) fn name_of(
    work: &Directory,
    tree: &OnceCell<Vec<tree::Node>>,
    id: &str,
    source: &str,
) -> String {
    let branch = id.starts_with("branches/").then(|| {
        let nodes = tree.get_or_init(|| tree::scan_package(work, None));
        let at = nodes.iter().position(|node| node.id == id)?;
        Some(tree::code_label(nodes, at))
    });
    branch
        .flatten()
        .unwrap_or_else(|| titles::title_of(source, split(source).body, Path::new(id)))
}

pub(crate) fn shown(passage: ChangedPassage, label: impl Fn(&str) -> String) -> OutsidePassage {
    OutsidePassage {
        label: passage.key.as_deref().map(label),
        pieces: passage
            .pieces
            .into_iter()
            .map(|piece| OutsidePiece {
                kind: match piece.kind {
                    PieceKind::Same => OutsidePieceKind::Same,
                    PieceKind::Removed => OutsidePieceKind::Removed,
                    PieceKind::Added => OutsidePieceKind::Added,
                },
                text: piece.text,
            })
            .collect(),
    }
}

//! The only thing the copy asks her: two versions of one passage, or something deleted on one device and changed on another. Whatever
//! she answers, both versions stay in the versions.

use std::path::Path;

use vivarium_core::JoinSide;

use super::answered::answered_before;
use super::naming::{Names, branch_of};
use super::places;
use crate::base::error::EngineError;
use crate::base::trouble_log::Heeded;
use crate::cloud::payload::{
    CloudAnswer, CloudPassage, CloudQuestion, CloudQuestionKind, CloudStatus,
};
use crate::cloud::{self, Holding, Question, QuestionKind};
use crate::engine::Engine;
use crate::store::{self, Directory, Moment, hash};

pub(super) fn blob(root: &Path, id: Option<&String>) -> Option<Vec<u8>> {
    let id = id?.clone();
    store::cloud_git(root)
        .blobs(vec![id])
        .pop()
        .map(|(_, bytes)| bytes)
}

/// A question as this device reads it: the first version is the one of the device in her hands when it is one of the two, else
/// the one of the device that asked.
pub(super) struct Seen {
    pub(super) question: Question,
    /// Whether this device's is the other version, not the asker's.
    pub(super) turned: bool,
    /// The name of the first version's device, when that is not this one.
    mine_device: Option<String>,
    pub(super) path: String,
}

impl Seen {
    fn of(question: Question, here: Option<&cloud::Settings>, path: String) -> Self {
        let asked_here =
            here.is_none_or(|here| question.asker_id.as_deref() == Some(here.device_id.as_str()));
        let turned = !asked_here
            && here
                .is_some_and(|here| question.device_id.as_deref() == Some(here.device_id.as_str()));
        let mine_device = (!asked_here && !turned)
            .then(|| question.asker.clone())
            .flatten();
        Seen {
            question,
            turned,
            mine_device,
            path,
        }
    }

    /// The ids of the first version and of the second.
    pub(super) fn versions(&self) -> [Option<&String>; 2] {
        let mut both = [self.question.ours.as_ref(), self.question.theirs.as_ref()];
        if self.turned {
            both.reverse();
        }
        both
    }

    /// The device of the second version.
    fn other(&self) -> Option<String> {
        match self.turned {
            true => self.question.asker.clone(),
            false => self.question.device.clone(),
        }
    }

    /// The two versions joined, for a question about their passages.
    fn joined(&self, root: &Path) -> Option<vivarium_core::Joined> {
        if self.question.kind != QuestionKind::Passages {
            return None;
        }
        let [first, second] = self.versions().map(|id| blob(root, id));
        let base = blob(root, self.question.base.as_ref());
        cloud::texts(&self.question.path, base.as_deref(), &first?, &second?)
    }

    fn passages(&self, root: &Path) -> Vec<CloudPassage> {
        self.joined(root).map_or_else(Vec::new, |joined| {
            joined
                .passages()
                .into_iter()
                .map(|passage| CloudPassage {
                    here: passage.ours.clone(),
                    there: passage.theirs.clone(),
                })
                .collect()
        })
    }
}

/// Every question that can be answered, two that are about one thing included.
pub(super) fn all_waiting(root: &Path, here: Option<&cloud::Settings>) -> Vec<Seen> {
    let Ok(space) = Directory::open(root) else {
        return Vec::new();
    };
    let holds = |path: &str| space.read(Path::new(path)).is_ok();
    let holding = Holding {
        tip: None,
        holds: &holds,
    };
    cloud::showable(&store::cloud_git(root), cloud::questions(root), &holding)
        .into_iter()
        .map(|(question, path)| Seen::of(question, here, path))
        .collect()
}

/// The questions she is asked: one for each thing.
pub(super) fn waiting(root: &Path, here: Option<&cloud::Settings>) -> Vec<Seen> {
    let mut asked: Vec<Seen> = Vec::new();
    for seen in all_waiting(root, here) {
        let same = |other: &Seen| other.question.same_matter(&seen.question);
        match asked.iter().position(same) {
            None => asked.push(seen),
            // The one about the later wording is the one to ask.
            Some(at) if seen.question.replaces(&asked[at].question) => asked[at] = seen,
            Some(_) => {}
        }
    }
    asked
}

/// What a file of the space is called now, when it is there.
fn name_of(names: &mut Names<'_>, space: Option<&Directory>, path: &str) -> Option<String> {
    let bytes = space?.read(Path::new(path)).ok()?;
    names.of(path, std::str::from_utf8(&bytes).ok())
}

fn asked(
    root: &Path,
    names: &mut Names<'_>,
    space: Option<&Directory>,
    seen: Seen,
) -> CloudQuestion {
    let tree = seen
        .path
        .split_once('/')
        .map(|(folder, _)| format!("{folder}/index.md"));
    let branch = branch_of(&seen.path);
    // When each version was made, the first one first; 0 is a time nobody wrote down.
    let [mine_at, at] = match seen.turned {
        true => [seen.question.at, seen.question.asker_at],
        false => [seen.question.asker_at, seen.question.at],
    };
    CloudQuestion {
        passages: seen.passages(root),
        places: places::of(root, &seen),
        file_holds_second: seen.turned,
        here_at: places::made_at(root, &seen),
        kind: match seen.question.kind {
            QuestionKind::Passages => CloudQuestionKind::Passages,
            QuestionKind::Whole => CloudQuestionKind::Whole,
            QuestionKind::Deleted => CloudQuestionKind::Deleted,
        },
        both: seen.joined(root).is_some_and(|joined| joined.keeps_both()),
        deleted_here: seen.versions()[0].is_none(),
        title: name_of(names, space, &seen.path),
        tree: tree.and_then(|mark| name_of(names, space, &mark)),
        work_id: branch.map(|(work, _)| work.to_owned()),
        branch_id: branch.map(|(_, branch)| branch.to_owned()),
        device: seen.other(),
        mine_device: seen.mine_device.clone(),
        mine_at: (mine_at > 0).then_some(mine_at),
        id: seen.question.id,
        path: seen.path,
        at,
    }
}

/// The questions that wait, as the screens draw them.
pub(super) fn shown(engine: &Engine, root: &Path) -> Vec<CloudQuestion> {
    let space = Directory::open(root).ok();
    let mut names = Names::new(engine, root);
    waiting(root, engine.connected(root).as_ref())
        .into_iter()
        .map(|seen| asked(root, &mut names, space.as_ref(), seen))
        .collect()
}

/// Files an answer took away, each as it was.
type Removed = Vec<(String, Vec<u8>)>;

/// Removes what goes with a thing she said no to, and says what it took. One that says something else than the last version
/// is left where it is.
fn remove_what_goes_with(
    held: &mut store::Store,
    space: &Directory,
    thing: &str,
) -> Result<Removed, EngineError> {
    let mut removed = Removed::new();
    let git = store::cloud_git(space.path());
    let Some((work, _)) = thing.split_once('/') else {
        return Ok(removed);
    };
    for (path, bytes) in cloud::taken_with(&git, thing) {
        let disk = cloud::Disk::of(space, &path);
        // One she changed since stays; one that is not taken away is noted, to be tried again.
        if disk.says(Some(&bytes))
            && held
                .remove(&space.path().join(&path), &hash(&bytes))
                .is_ok()
        {
            store::clear_emptied(space, &path, work);
            removed.push((path, bytes));
        } else if disk == cloud::Disk::Other {
            note(space.path(), &path, &disk)?;
        }
    }
    Ok(removed)
}

fn note(root: &Path, path: &str, disk: &cloud::Disk) -> Result<(), EngineError> {
    let mut waiting = cloud::unwritten(root)?;
    let waits = cloud::Unwritten::noting(&store::cloud_git(root), disk, None)
        .ok_or_else(|| EngineError::Io("what the folder has could not be kept".to_owned()))?;
    waiting.insert(path.to_owned(), waits);
    Ok(cloud::save_unwritten(root, &waiting)?)
}

/// Which versions of a question she takes.
#[derive(Clone, Copy)]
enum Take<'a> {
    One(Option<&'a String>),
    Both,
}

/// What the file holds once it has what she takes, keeping what was written since elsewhere in it: none when it stays as it is.
fn chosen(root: &Path, seen: &Seen, current: &[u8], take: Take<'_>) -> Option<Vec<u8>> {
    if seen.question.kind == QuestionKind::Passages {
        passages_chosen(root, &seen.question, current, take)
    } else {
        whole_chosen(root, &seen.question, current, take)
    }
}

/// The file holds this device's version, or what was written over it since: taking that one leaves it as it is.
fn whole_chosen(
    root: &Path,
    question: &Question,
    current: &[u8],
    take: Take<'_>,
) -> Option<Vec<u8>> {
    let Take::One(id) = take else {
        return None;
    };
    let keeps = question.kind == QuestionKind::Deleted || id == question.ours.as_ref();
    match id {
        Some(_) if keeps => Some(current.to_vec()),
        id => blob(root, id),
    }
}

fn passages_chosen(
    root: &Path,
    question: &Question,
    current: &[u8],
    take: Take<'_>,
) -> Option<Vec<u8>> {
    let ours = blob(root, question.ours.as_ref())?;
    let theirs = blob(root, question.theirs.as_ref())?;
    let base = blob(root, question.base.as_ref());
    let joined = cloud::texts(&question.path, base.as_deref(), &ours, &theirs)?;
    let published = joined.settled(JoinSide::Ours);
    let wanted = match take {
        Take::Both if !joined.keeps_both() => return None,
        Take::Both => joined.settled_both(),
        Take::One(id) if id == question.theirs.as_ref() => joined.settled(JoinSide::Theirs),
        Take::One(_) => published.clone(),
    };
    let again = cloud::texts(
        &question.path,
        Some(published.as_bytes()),
        current,
        wanted.as_bytes(),
    )?;
    // A passage written again since the question holds what she was never asked about: both are kept.
    Some(again.settled_both().into_bytes())
}

impl Engine {
    /// Answers one of the questions of the copy. The answer goes to the other devices, and the question with it.
    ///
    /// # Errors
    /// When the question does not wait any more, the answer is not one of its own, or the file cannot be written.
    pub fn answer_cloud_question(
        &self,
        id: &str,
        answer: CloudAnswer,
    ) -> Result<CloudStatus, EngineError> {
        let root = self.root()?;
        let _stays_open = self.keep_space_open();
        let connected = self.connected(&root);
        let seen = waiting(&root, connected.as_ref())
            .into_iter()
            .find(|seen| seen.question.id == id)
            .ok_or_else(|| EngineError::NotFound(id.to_owned()))?;
        let before = answered_before(&root, connected.as_ref(), &seen);
        let went_with = self.answer_with(&root, &seen, answer)?;
        self.drop_matter(&root, connected.as_ref(), &seen.question)?;
        self.keep_answer(&root, before, went_with);
        if connected.is_some() {
            self.record_for_the_copy(&root)
                .noted("cloud", "version-not-recorded");
        }
        self.cloud_changed();
        Ok(self.cloud_status())
    }

    fn answer_with(
        &self,
        root: &Path,
        seen: &Seen,
        answer: CloudAnswer,
    ) -> Result<Removed, EngineError> {
        let [first, second] = seen.versions();
        let take = match answer {
            CloudAnswer::Keep => return Ok(Removed::new()),
            CloudAnswer::Mine => Some(Take::One(first)),
            CloudAnswer::Theirs => Some(Take::One(second)),
            CloudAnswer::Both => Some(Take::Both),
            CloudAnswer::Remove => None,
        };
        self.put_answer(root, seen, take)
    }

    /// Drops every question about the one that was answered.
    fn drop_matter(
        &self,
        root: &Path,
        connected: Option<&cloud::Settings>,
        answered: &Question,
    ) -> Result<(), EngineError> {
        for other in all_waiting(root, connected) {
            if other.question.same_matter(answered) {
                self.drop_question(root, &other.question)?;
            }
        }
        Ok(())
    }

    fn drop_question(&self, root: &Path, question: &Question) -> Result<(), EngineError> {
        let space = Directory::open(root)?;
        let file = question.file();
        let current = space.read(Path::new(&file))?;
        self.state()
            .store
            .remove(&space.path().join(file), &hash(&current))
            .map_err(EngineError::from)
    }

    /// Before a whole file takes another's place: what it holds, when that is more than the version asked about, goes beside it.
    fn keep_aside(
        &self,
        space: &Directory,
        seen: &Seen,
        current: &[u8],
    ) -> Result<(), EngineError> {
        if blob(space.path(), seen.question.ours.as_ref()).as_deref() == Some(current) {
            return Ok(());
        }
        let name = cloud::beside_free(space.path(), &seen.path, None)
            .next()
            .ok_or_else(|| EngineError::Invalid("no name beside it".to_owned()))?;
        let relative = Path::new(&name);
        space.parent_of(relative, true)?;
        let (mut state, _files) = self.to_write(space, &[&name])?;
        state.store.write_proposal(space, relative, current, None)?;
        Ok(())
    }

    /// Writes her answer over the file, once what it holds is in a version: none removes it.
    fn put_answer(
        &self,
        root: &Path,
        seen: &Seen,
        take: Option<Take<'_>>,
    ) -> Result<Removed, EngineError> {
        // Looked at once more where it is about to be written.
        if !cloud::askable(&seen.path, seen.question.kind) {
            return Err(EngineError::Invalid(
                "not a file to answer about".to_owned(),
            ));
        }
        self.version(Moment::Now);
        let space = Directory::open(root)?;
        let relative = Path::new(&seen.path);
        let current = space.read(relative)?;
        let answered = take
            .map(|take| {
                chosen(root, seen, &current, take)
                    .ok_or_else(|| EngineError::Invalid("not an answer to it".to_owned()))
            })
            .transpose()?;
        if answered.as_ref() == Some(&current) {
            return Ok(Removed::new());
        }
        self.make_room(&space, seen, &current, answered.as_deref())?;
        let went_with = self.write_answer(&space, seen, &current, answered)?;
        self.version(Moment::Now);
        if let Some(tree) = seen.path.strip_suffix("/index.md") {
            self.forget_missing_work(tree);
        }
        Ok(went_with)
    }

    /// Before the answer takes the file's place: what it converts is versioned, and what it holds that was never asked about is
    /// kept beside.
    fn make_room(
        &self,
        space: &Directory,
        seen: &Seen,
        current: &[u8],
        answered: Option<&[u8]>,
    ) -> Result<(), EngineError> {
        let Some(bytes) = answered else {
            return Ok(());
        };
        let incoming = std::iter::once((seen.path.as_str(), bytes));
        self.keep_before_arrival(space.path(), incoming);
        if seen.question.kind == QuestionKind::Whole {
            self.keep_aside(space, seen, current)?;
        }
        Ok(())
    }

    fn write_answer(
        &self,
        space: &Directory,
        seen: &Seen,
        current: &[u8],
        answered: Option<Vec<u8>>,
    ) -> Result<Removed, EngineError> {
        let mut went_with = Removed::new();
        let relative = Path::new(&seen.path);
        let whole = space.path().join(relative);
        let (mut state, _files) = self.to_write(space, &[&seen.path])?;
        match answered {
            Some(bytes) => {
                state
                    .store
                    .write_in(space, relative, &bytes, &hash(current))?;
                self.tell_the_editor(&mut state, &whole, &bytes);
            }
            None if seen.question.kind == QuestionKind::Deleted => {
                went_with = remove_what_goes_with(&mut state.store, space, &seen.path)?;
                state.store.remove(&whole, &hash(current))?;
            }
            None => return Err(EngineError::Invalid("not an answer to it".to_owned())),
        }
        Ok(went_with)
    }
}

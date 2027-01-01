//! The questions that wait for the author, one small file each inside the space's own `.vivarium/`, so that they travel with the
//! copy and are asked on every device. A file names the two versions by git's id of them and says which device each came from; it
//! holds none of her words.

use std::path::Path;

use serde::{Deserialize, Serialize};

use super::files::{SPACE_MARK, uploads};
use super::image::published;
use super::join::texts;
use crate::store::git::{Git, is_object_id};
use crate::store::{Directory, hash};

/// Where they are kept, inside the space.
pub(crate) const FOLDER: &str = ".vivarium/questions";

/// What a question is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum QuestionKind {
    /// Two versions of a passage, a property or a field of a text.
    Passages,
    /// Two versions of a file that is no text: one of them stays.
    Whole,
    /// Deleted on one device and changed on another.
    Deleted,
}

/// A question that waits for the author. Each version is kept by git's id of it: `ours` is the one of the device that asked, which
/// is the one in the file, and `theirs` the other.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Question {
    pub(crate) id: String,
    pub(crate) path: String,
    pub(crate) kind: QuestionKind,
    /// The device that asked, and the id it goes by.
    #[serde(default)]
    pub(crate) asker: Option<String>,
    #[serde(default)]
    pub(crate) asker_id: Option<String>,
    /// The other device, when its version says, and its own mark.
    #[serde(default)]
    pub(crate) device: Option<String>,
    #[serde(default)]
    pub(crate) device_id: Option<String>,
    /// When the version of the device that asked was made.
    #[serde(default)]
    pub(crate) asker_at: u32,
    /// When the other version was made.
    pub(crate) at: u32,
    #[serde(default)]
    pub(crate) base: Option<String>,
    #[serde(default)]
    pub(crate) ours: Option<String>,
    #[serde(default)]
    pub(crate) theirs: Option<String>,
}

impl Question {
    /// Where its file is, inside the space.
    pub(crate) fn file(&self) -> String {
        format!("{FOLDER}/{}.json", self.id)
    }

    /// The id of a question of this kind about these versions of the file at `path`: no other one may go by it.
    pub(crate) fn id_of(
        path: &str,
        kind: QuestionKind,
        [base, ours, theirs]: [&Option<String>; 3],
    ) -> String {
        hash(format!("{path}\n{kind:?}\n{base:?}\n{ours:?}\n{theirs:?}").as_bytes())
    }

    /// What is left of the file after a deletion, and on which device it was left.
    fn survivor(&self) -> (Option<&String>, Option<&String>) {
        match &self.ours {
            Some(ours) => (Some(ours), self.asker.as_ref()),
            None => (self.theirs.as_ref(), self.device.as_ref()),
        }
    }

    fn about_the_same(&self, other: &Question) -> bool {
        self.path == other.path && self.kind == other.kind
    }

    /// Whether the other one asks the same thing: of two that noticed one clash at once, each names the versions the other way.
    pub(crate) fn repeats(&self, other: &Question) -> bool {
        let crossed = self.ours == other.theirs && self.theirs == other.ours;
        let straight = self.ours == other.ours && self.theirs == other.theirs;
        self.about_the_same(other)
            && match self.kind {
                QuestionKind::Deleted => self.survivor().0 == other.survivor().0,
                _ => self.id == other.id || (self.base == other.base && (straight || crossed)),
            }
    }

    /// Whether this deletion is about a later wording, on the same device, of what the other one was about.
    pub(crate) fn replaces(&self, older: &Question) -> bool {
        let (left, device) = self.survivor();
        let (was, by) = older.survivor();
        self.kind == QuestionKind::Deleted
            && self.about_the_same(older)
            && left != was
            && device == by
    }

    /// Whether the two are about one thing, so that answering one answers the other.
    pub(crate) fn same_matter(&self, other: &Question) -> bool {
        let followed = |later: &Question, older: &Question| {
            later.replaces(older) && later.base.as_ref() == older.survivor().0
        };
        self.repeats(other) || followed(self, other) || followed(other, self)
    }

    /// A question as its file says it, when it is one: it travels with the copy, so whoever can write there wrote it.
    pub(crate) fn read(bytes: &[u8]) -> Option<Question> {
        let mut question: Question = serde_json::from_slice(bytes).ok()?;
        for text in [
            &mut question.asker,
            &mut question.asker_id,
            &mut question.device,
        ] {
            *text = text.take().map(|text| shown(&text));
        }
        question.is_sound().then_some(question)
    }

    fn is_sound(&self) -> bool {
        let versions = [&self.base, &self.ours, &self.theirs];
        let ids = versions.into_iter().flatten();
        let sides = usize::from(self.ours.is_some()) + usize::from(self.theirs.is_some());
        let expected = if self.kind == QuestionKind::Deleted {
            1
        } else {
            2
        };
        let versions = [&self.base, &self.ours, &self.theirs];
        sides == expected
            && self.id == Question::id_of(&self.path, self.kind, versions)
            && ids.into_iter().all(|id| is_object_id(id))
            && askable(&self.path, self.kind)
    }
}

/// The most of a device's name that is shown.
const LONGEST_NAME: usize = 80;

/// A name that came with the copy, as it can be shown.
pub(crate) fn shown(name: &str) -> String {
    name.chars()
        .filter(|ch| !ch.is_control())
        .take(LONGEST_NAME)
        .collect()
}

/// Whether a question may be about the file at `path`, and so whether an answer may write or remove it. It has to be a file of hers
/// that goes to the copy. Of what Vivarium keeps under `.vivarium/`, only her own texts (`.md`): never its records, its settings,
/// what was published or the questions themselves. The space's own file is never removed.
pub(crate) fn askable(path: &str, kind: QuestionKind) -> bool {
    if !uploads(path) || path.chars().any(char::is_control) {
        return false;
    }
    let path = path.to_lowercase();
    if path == SPACE_MARK && kind == QuestionKind::Deleted {
        return false;
    }
    let mut parts = path.split('/');
    match parts.find(|part| *part == ".vivarium") {
        Some(_) => parts.next() != Some("questions") && path.ends_with(".md"),
        None => true,
    }
}

/// The questions the folder holds, in the order of their files.
pub(crate) fn questions(root: &Path) -> Vec<Question> {
    let Ok(space) = Directory::open(root) else {
        return Vec::new();
    };
    let folder = Path::new(FOLDER);
    let mut names: Vec<_> = space
        .entries(folder)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|(name, is_dir)| (!is_dir).then_some(name))
        .collect();
    names.sort();
    names
        .into_iter()
        .filter_map(|name| {
            let question = Question::read(&space.read(&folder.join(&name)).ok()?)?;
            // One under another name is no question, and is left where it is.
            let named = Path::new(&question.file()) == folder.join(&name);
            named.then_some(question)
        })
        .collect()
}

/// What the space will hold where a question is looked at: now, or once the join that is being made has landed.
pub(crate) struct Holding<'a> {
    /// The version of the copy being joined, which counts as published.
    pub(crate) tip: Option<&'a str>,
    pub(crate) holds: &'a dyn Fn(&str) -> bool,
}

/// Where the file a question is about is now: it may have been moved since it was asked.
fn found_at(git: &Git, holding: &Holding<'_>, path: &str) -> Option<String> {
    if (holding.holds)(path) {
        return Some(path.to_owned());
    }
    let mut args = vec![
        "log",
        "--reverse",
        "-z",
        "-M",
        "--diff-filter=R",
        "--name-status",
        "--no-show-signature",
        "--format=",
        "HEAD",
    ];
    args.extend(holding.tip);
    let told = git.read(&args, &[])?;
    let told = String::from_utf8_lossy(&told);
    let mut fields = told.split('\0').map(|field| field.trim_start_matches('\n'));
    let mut now = path.to_owned();
    while let Some(status) = fields.next() {
        if status.starts_with('R') {
            let (from, to) = (fields.next()?, fields.next()?);
            if from == now {
                to.clone_into(&mut now);
            }
        }
    }
    (holding.holds)(&now).then_some(now)
}

/// Those of these questions that can be shown and answered, each with where its file is. This one test says both what she is
/// asked and what counts as already asked, so that nothing she is not shown can stand for a question.
///
/// One about a text that is not anywhere any more waits unseen, except when what it asks is whether to keep it; and every version
/// one names must be one the copy holds or will be sent: one that cannot be known so is never answered.
pub(crate) fn showable(
    git: &Git,
    questions: Vec<Question>,
    holding: &Holding<'_>,
) -> Vec<(Question, String)> {
    let mut found: Vec<(Question, String)> = questions
        .into_iter()
        .filter_map(|question| {
            let now = found_at(git, holding, &question.path);
            let path = match question.kind {
                QuestionKind::Deleted => now.unwrap_or_else(|| question.path.clone()),
                _ => now?,
            };
            // Where the renames ended is looked at as the path the file said.
            askable(&path, question.kind).then_some((question, path))
        })
        .collect();
    if found.is_empty() {
        return found;
    }
    let named = |question: &Question| {
        [&question.base, &question.ours, &question.theirs]
            .into_iter()
            .flatten()
            .cloned()
            .collect::<Vec<_>>()
    };
    let asked = found.iter().flat_map(|(question, _)| named(question));
    let held = published(git, &asked.collect(), holding.tip).unwrap_or_default();
    found.retain(|(question, _)| {
        named(question).iter().all(|id| held.contains(id)) && would_be_asked(git, question)
    });
    found
}

/// Whether the join would ask this about these versions: two that are texts join by their passages, so «whole» is only for what is
/// no text, and «passages» only where one is left to choose.
fn would_be_asked(git: &Git, question: &Question) -> bool {
    let read = |id: &Option<String>| Some(git.blobs(vec![id.clone()?]).pop()?.1);
    if question.kind == QuestionKind::Deleted {
        return true;
    }
    let (Some(ours), Some(theirs)) = (read(&question.ours), read(&question.theirs)) else {
        return false;
    };
    let base = read(&question.base);
    let joined = texts(&question.path, base.as_deref(), &ours, &theirs);
    match question.kind {
        QuestionKind::Whole => joined.is_none(),
        _ => joined.is_some_and(|joined| joined.whole().is_none()),
    }
}

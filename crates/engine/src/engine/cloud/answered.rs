//! «Deshacer» on the notice of an answer: the text and the question come back. What she wrote since stays.

use crate::trouble_log::Heeded;
use std::path::{Path, PathBuf};

use super::super::{Engine, Moment, lock};
use super::CloudStatus;
use super::questions::{Seen, all_waiting};
use crate::error::EngineError;
use crate::store::cloud;
use crate::store::{Directory, hash};

/// What an answer changed: the file as it was and as it left it, and the questions it dropped.
pub(in crate::engine) struct Answered {
    id: String,
    root: PathBuf,
    path: String,
    before: Vec<u8>,
    /// None when the answer removed the file.
    after: Option<Vec<u8>>,
    /// What went with the file the answer removed, each as it was.
    went_with: Vec<(String, Vec<u8>)>,
    questions: Vec<(String, Vec<u8>)>,
    /// Every question waiting about the file when she answered.
    known: Vec<String>,
}

impl Engine {
    /// What there is before an answer is written; nothing when the file is not there, so that there is nothing to come back to.
    pub(super) fn answered_before(
        &self,
        root: &Path,
        connected: Option<&cloud::Settings>,
        seen: &Seen,
    ) -> Option<Answered> {
        let space = Directory::open(root).ok()?;
        let waiting = all_waiting(root, connected);
        let known = waiting
            .iter()
            .filter(|other| other.path == seen.path)
            .map(|other| other.question.id.clone())
            .collect();
        let questions = waiting
            .into_iter()
            .filter(|other| other.question.same_matter(&seen.question))
            .filter_map(|other| {
                let file = other.question.file();
                let bytes = space.read(Path::new(&file)).ok()?;
                Some((file, bytes))
            })
            .collect();
        Some(Answered {
            id: seen.question.id.clone(),
            root: root.to_path_buf(),
            path: seen.path.clone(),
            before: space.read(Path::new(&seen.path)).ok()?,
            after: None,
            went_with: Vec::new(),
            questions,
            known,
        })
    }

    /// Keeps the answer just written.
    pub(super) fn keep_answer(
        &self,
        root: &Path,
        before: Option<Answered>,
        went_with: Vec<(String, Vec<u8>)>,
    ) {
        let kept = before.and_then(|mut answered| {
            answered.went_with = went_with;
            let space = Directory::open(root).ok()?;
            answered.after = space.read(Path::new(&answered.path)).ok();
            Some(answered)
        });
        lock(&self.state).answered = kept;
    }

    /// Takes back her last answer, to the question `id`: what the file said and the question are back. What was written since
    /// stays; where it was written over what the answer changed, both are kept.
    ///
    /// # Errors
    /// When that was not the last answer, when the file has been asked about again since, or it cannot be written.
    pub fn undo_cloud_answer(&self, id: &str) -> Result<CloudStatus, EngineError> {
        let root = self.root()?;
        let _stays_open = self.keep_space_open();
        // Taken in its own statement: what is asked next takes the lock again.
        let last = lock(&self.state).answered.take();
        let answered = last
            .filter(|answered| answered.id == id && answered.root == root)
            .filter(|answered| !self.asked_again(&root, answered))
            .ok_or_else(|| EngineError::NotFound(id.to_owned()))?;
        self.version(Moment::Now);
        let back = Directory::open(&root)
            .map_err(EngineError::from)
            .and_then(|space| self.as_before(&space, &answered));
        if let Err(error) = back {
            // A file that could not be written may be free the next time she asks.
            lock(&self.state).answered.get_or_insert(answered);
            return Err(error);
        }
        self.version(Moment::Now);
        if self.connected(&root).is_some() {
            self.record_for_the_copy(&root)
                .noted("cloud", "version-not-recorded");
        }
        self.cloud_changed();
        Ok(self.cloud_status())
    }

    fn asked_again(&self, root: &Path, answered: &Answered) -> bool {
        all_waiting(root, self.connected(root).as_ref())
            .iter()
            .any(|one| one.path == answered.path && !answered.known.contains(&one.question.id))
    }

    fn as_before(&self, space: &Directory, answered: &Answered) -> Result<(), EngineError> {
        self.text_as_it_was(space, answered)?;
        self.ask_again(space, &answered.questions)
    }

    fn text_as_it_was(&self, space: &Directory, answered: &Answered) -> Result<(), EngineError> {
        let Some(after) = &answered.after else {
            return self.bring_back(space, answered);
        };
        let relative = Path::new(&answered.path);
        let current = space.read(relative)?;
        let back = cloud::texts(&answered.path, Some(after), &current, &answered.before)
            .ok_or_else(|| EngineError::Invalid("not a text".to_owned()))?
            .settled_both()
            .into_bytes();
        if back == current {
            return Ok(());
        }
        let mut state = lock(&self.state);
        state
            .store
            .write_in(space, relative, &back, &hash(&current))
            .map_err(super::super::refused)?;
        self.tell_the_editor(&mut state, &space.path().join(relative), &back);
        Ok(())
    }

    /// The file the answer removed, as it was. It is made as a new one: what has taken its place since is not written over.
    fn bring_back(&self, space: &Directory, answered: &Answered) -> Result<(), EngineError> {
        let relative = Path::new(&answered.path);
        space.parent_of(relative, true)?;
        // Already there when the undo stopped half way and is asked for again.
        if space.read(relative).ok().as_ref() != Some(&answered.before) {
            lock(&self.state)
                .store
                .write_proposal(space, relative, &answered.before, None)
                .map_err(super::super::refused)?;
        }
        for (path, bytes) in &answered.went_with {
            self.put_back(space, Path::new(path), bytes)?;
        }
        if let Some(tree) = answered.path.strip_suffix("/index.md") {
            self.adopt_tree(tree);
        }
        Ok(())
    }

    fn ask_again(
        &self,
        space: &Directory,
        questions: &[(String, Vec<u8>)],
    ) -> Result<(), EngineError> {
        for (file, bytes) in questions {
            let relative = Path::new(file);
            if space.read(relative).is_ok() {
                continue;
            }
            space.parent_of(relative, true)?;
            lock(&self.state)
                .store
                .write_proposal(space, relative, bytes, None)
                .map_err(super::super::refused)?;
        }
        Ok(())
    }
}

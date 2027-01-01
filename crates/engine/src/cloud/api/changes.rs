//! «Últimos cambios», «Tus dispositivos» and recovering a deleted tree. They are read from the versions, so they are there with the
//! copy connected or not.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use vivarium_core::change_summary;

use super::joined;
use super::naming::Names;
use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::base::trouble_log::Heeded;
use crate::cloud::payload::{
    CloudChange, CloudChangeDetail, CloudDay, CloudDeletedTree, CloudDevice, CloudFile,
};
use crate::cloud::{self, FileChangeKind};
use crate::engine::Engine;
use crate::store::device::Settings;
use crate::store::{self, Directory, Moment};
use crate::writing::outside_files::passages_between;

pub(super) fn devices(git: &store::Git, settings: Option<&Settings>) -> Vec<CloudDevice> {
    let here = settings.map(|settings| settings.device_id.as_str());
    cloud::devices(git)
        .into_iter()
        .map(|(id, name, at)| CloudDevice {
            here: here == Some(id.as_str()),
            id,
            name,
            at,
        })
        .collect()
}

/// The versions made on this device before it was connected, which say no device.
fn made_here_before(git: &store::Git, since: Option<&str>) -> BTreeSet<String> {
    // What a file says is given to git only when it is the whole id of a version this one comes after.
    let since = since.filter(|since| {
        let id = (40..=64).contains(&since.len()) && since.chars().all(|c| c.is_ascii_hexdigit());
        id && git
            .read(&["merge-base", "--is-ancestor", since, "HEAD"], &[])
            .is_some()
    });
    let told = since.and_then(|since| git.read(&["rev-list", since], &[]));
    String::from_utf8_lossy(&told.unwrap_or_default())
        .lines()
        .map(str::to_owned)
        .collect()
}

/// The tree a version deleted, when it did.
fn removed_tree(files: &[cloud::FileChange]) -> Option<String> {
    files.iter().find_map(|file| {
        let folder = file.path.strip_suffix("/index.md")?;
        (file.kind == FileChangeKind::Removed && !folder.contains('/')).then(|| folder.to_owned())
    })
}

/// The mark of the tree a file is in.
pub(super) fn mark_of(path: &str) -> Option<String> {
    let (folder, _) = path.split_once('/')?;
    Some(format!("{folder}/index.md"))
}

/// The blob that says each tree's title: the one there is now, or the one a deletion took.
fn tree_marks(git: &store::Git, commits: &[cloud::Commit]) -> BTreeMap<String, String> {
    let files = || commits.iter().flat_map(|commit| &commit.files);
    let marks: BTreeSet<String> = files().filter_map(|file| mark_of(&file.path)).collect();
    let marks: Vec<String> = marks.into_iter().collect();
    let mut found = cloud::ids_at(git, "HEAD", &marks);
    for file in files().filter(|file| file.kind == FileChangeKind::Removed) {
        if marks.binary_search(&file.path).is_ok() {
            found
                .entry(file.path.clone())
                .or_insert_with(|| file.blob.clone());
        }
    }
    found
}

fn title_in(text: Option<&String>) -> Option<String> {
    vivarium_core::front_field(text?, "title")
}

/// Says the name of every text and of its tree, reading each blob once and no picture or recording.
fn entitle(git: &store::Git, names: &mut Names<'_>, commits: &mut [cloud::Commit]) {
    let marks = tree_marks(git, commits);
    let ids = commits
        .iter()
        .flat_map(|commit| &commit.files)
        .filter(|file| file.path.ends_with(".md"))
        .flat_map(|file| [Some(file.blob.clone()), file.before.clone()])
        .flatten()
        .chain(marks.values().cloned())
        .collect();
    let texts = cloud::readable(git, ids);
    for file in commits.iter_mut().flat_map(|commit| &mut commit.files) {
        let now = texts.get(&file.blob);
        file.title = names.in_a_row(&file.path, now.map(String::as_str));
        file.level = names.level(&file.path);
        let was = file.before.as_ref().and_then(|id| texts.get(id));
        file.summary = was
            .zip(now)
            .and_then(|(was, now)| change_summary(was, now))
            .map(Into::into);
        let tree = mark_of(&file.path).and_then(|mark| marks.get(&mark));
        file.tree = title_in(tree.and_then(|id| texts.get(id)));
    }
}

/// Puts each join among the changes of its day, by its time.
fn with_joins(mut days: Vec<CloudDay>, joins: Vec<(String, CloudChange)>) -> Vec<CloudDay> {
    for (day, change) in joins {
        let at = days.iter().position(|one| one.day <= day);
        let at = at.unwrap_or(days.len());
        if days.get(at).is_none_or(|one| one.day != day) {
            days.insert(
                at,
                CloudDay {
                    day,
                    changes: Vec::new(),
                },
            );
        }
        let changes = &mut days[at].changes;
        let place = changes.iter().position(|other| other.at <= change.at);
        changes.insert(place.unwrap_or(changes.len()), change);
    }
    days
}

fn by_day(
    commits: Vec<cloud::Commit>,
    here: impl Fn(&cloud::Commit) -> bool,
    waiting: &BTreeSet<String>,
) -> Vec<CloudDay> {
    let mut days: Vec<CloudDay> = Vec::new();
    for commit in commits {
        let change = CloudChange {
            here: here(&commit),
            waiting: waiting.contains(&commit.id),
            removed_tree: removed_tree(&commit.files),
            id: commit.id,
            at: commit.at,
            device: commit.device,
            files: commit.files,
        };
        match days.iter_mut().find(|day| day.day == commit.day) {
            Some(day) => day.changes.push(change),
            None => days.push(CloudDay {
                day: commit.day,
                changes: vec![change],
            }),
        }
    }
    days
}

impl Engine {
    /// The last changes by day, with the device of each.
    ///
    /// # Errors
    /// When no space is open.
    pub fn cloud_changes(&self) -> Result<Vec<CloudDay>, EngineError> {
        let root = self.root()?;
        let git = store::cloud_git(&root);
        let settings = self.connected(&root);
        let before = made_here_before(&git, settings.as_ref().and_then(|s| s.since.as_deref()));
        let mut commits = cloud::commits(&git);
        let mut names = Names::new(self, &root);
        entitle(&git, &mut names, &mut commits);
        let this = settings
            .as_ref()
            .map(|settings| settings.device_name.clone());
        let joins = this.map_or_else(Vec::new, |this| joined::changes(&git, &mut names, &this));
        let waiting = settings.as_ref().map_or_else(BTreeSet::new, |settings| {
            cloud::waiting(&git, settings.pushed.as_deref())
        });
        let here = |commit: &cloud::Commit| match (&commit.device, &settings) {
            (Some(device), Some(settings)) => *device == settings.device_name,
            (None, Some(_)) => before.contains(&commit.id),
            (device, None) => device.is_none(),
        };
        Ok(with_joins(by_day(commits, here, &waiting), joins))
    }

    /// What a file said before a change and after it.
    ///
    /// # Errors
    /// When no space is open or there is no such change.
    pub fn cloud_change(&self, id: &str, path: &str) -> Result<CloudChangeDetail, EngineError> {
        let root = self.root()?;
        if !id.bytes().all(|byte| byte.is_ascii_hexdigit()) || !cloud::uploads(path) {
            return Err(EngineError::NotFound(id.to_owned()));
        }
        let git = store::cloud_git(&root);
        let [before, after] = cloud::file_at(&git, id, path)
            .map(|bytes| bytes.and_then(|bytes| String::from_utf8(bytes).ok()));
        let joining = cloud::joinings(&git).into_iter().find(|one| one.id == id);
        let this = self.connected(&root).map(|settings| settings.device_name);
        let joined = joining.zip(this).map_or_else(Vec::new, |(joining, this)| {
            joined::paragraphs(&git, &joining, &this, path)
        });
        let work = root.join(path.split('/').next().unwrap_or_default());
        let texts = [&before, &after].map(|text| text.as_deref().unwrap_or_default());
        let data = passages_between(&work, texts)
            .into_iter()
            .filter(|passage| passage.label.is_some())
            .collect();
        Ok(CloudChangeDetail {
            before,
            after,
            data,
            joined,
        })
    }

    /// The trees that were deleted and can be recovered.
    ///
    /// # Errors
    /// When no space is open.
    pub fn cloud_deleted_trees(&self) -> Result<Vec<CloudDeletedTree>, EngineError> {
        let root = self.root()?;
        let git = store::cloud_git(&root);
        let removed = cloud::removed_trees(&git);
        let marks: Vec<Option<String>> = removed
            .iter()
            .map(|(folder, commit, _)| {
                let mark = format!("{folder}/index.md");
                cloud::ids_at(&git, commit, std::slice::from_ref(&mark)).remove(&mark)
            })
            .collect();
        let texts = cloud::readable(&git, marks.iter().flatten().cloned().collect());
        Ok(removed
            .into_iter()
            .zip(marks)
            .map(|((folder, _, at), mark)| CloudDeletedTree {
                title: title_in(mark.and_then(|id| texts.get(&id))),
                folder,
                at,
            })
            .collect())
    }

    /// «Recuperar el árbol»: its folder comes back as it was. Nothing that is there is written over.
    ///
    /// # Errors
    /// When it was not deleted, or its files cannot be written.
    pub fn recover_tree(&self, folder: &str) -> Result<(), EngineError> {
        let root = self.root()?;
        let _stays_open = self.keep_space_open();
        let git = store::cloud_git(&root);
        let (_, commit, _) = cloud::removed_trees(&git)
            .into_iter()
            .find(|(removed, _, _)| removed == folder)
            .ok_or_else(|| EngineError::NotFound(folder.to_owned()))?;
        let space = Directory::open(&root)?;
        for (path, bytes) in cloud::tree_files(&git, &commit, folder) {
            self.put_back(&space, &path, &bytes)?;
        }
        self.adopt_tree(folder);
        self.version(Moment::Now);
        self.cloud_changed();
        Ok(())
    }

    pub(super) fn put_back(
        &self,
        space: &Directory,
        path: &str,
        bytes: &[u8],
    ) -> Result<(), EngineError> {
        let relative = Path::new(path);
        if space.read(relative).is_ok() {
            return Ok(());
        }
        space.parent_of(relative, true)?;
        let (mut state, _files) = self.to_write(space, &[path])?;
        state
            .store
            .write_proposal(space, relative, bytes, None)
            .map_err(EngineError::from)
    }

    /// What deleting this tree would lose for good: its files that are not in the copy. None while there is no copy.
    ///
    /// # Errors
    /// When no space is open.
    pub fn cloud_would_lose(&self, work_id: &str) -> Result<Vec<CloudFile>, EngineError> {
        let root = self.root()?;
        if self.connected(&root).is_none() {
            return Ok(Vec::new());
        }
        self.record_for_the_copy(&root)
            .noted("cloud", "version-not-recorded");
        let prefix = format!("{work_id}/");
        Ok(lock(&self.cloud.inner)
            .sweep
            .left_out
            .iter()
            .filter(|file| file.path.starts_with(&prefix))
            .map(CloudFile::of)
            .collect())
    }
}

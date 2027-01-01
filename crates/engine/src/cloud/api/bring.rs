//! «Traer mi espacio»: the space comes whole into an empty folder of a new device. Its own files come first, then the voice and the
//! practice, then one tree after another, so that the library opens before it ends. A cut goes on from where it was.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

use super::arriving::{Group, Said};
use super::connect::{found_in, too_deep};
use super::icloud;
use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::cloud::payload::{CloudConnect, CloudOutcome, CloudProgress, CloudRefusal};
use crate::cloud::{self, land};
use crate::engine::Engine;
use crate::library::api::space::KeptOutside;
use crate::library::event::LibraryEvent;
use crate::store::device::Pending;
use crate::store::remote::RemoteError;
use crate::store::{self, Directory};

/// The folders of the space that are no tree, in the order they come.
const FIRST: [&str; 5] = ["", ".vivarium", "voice", "practice", "skills"];
const TREE_MARK: &str = "/index.md";

fn grouped(files: Vec<(String, String)>) -> Vec<Group> {
    let mut groups: BTreeMap<(usize, String), Vec<(String, String)>> = BTreeMap::new();
    for (path, id) in files {
        let folder = path.split_once('/').map_or("", |(folder, _)| folder);
        let rank = FIRST
            .iter()
            .position(|first| *first == folder)
            .unwrap_or(FIRST.len());
        groups
            .entry((rank, folder.to_owned()))
            .or_default()
            .push((path, id));
    }
    groups
        .into_values()
        .map(|mut files| {
            files.sort_by_key(|(path, _)| (path.ends_with(TREE_MARK), path.clone()));
            let folder = files.first().and_then(|(path, _)| path.split_once('/'));
            let folder = folder.map_or_else(String::new, |(folder, _)| folder.to_owned());
            let own = FIRST.contains(&folder.as_str());
            Group { folder, files, own }
        })
        .collect()
}

/// What the files of a download are written with.
struct Arriving<'a> {
    engine: &'a Engine,
    space: Directory,
    download: &'a cloud::Download,
    device: &'a str,
    /// The files written so far, by this attempt or an earlier one.
    arrived: BTreeSet<String>,
}

impl Arriving<'_> {
    /// Writes the files that are not there yet. Nothing that is there is written over.
    fn write_missing(
        &mut self,
        files: &[(String, String)],
        go_on: &dyn Fn() -> bool,
    ) -> Option<()> {
        for (path, id) in files {
            if !go_on() {
                break;
            }
            if cloud::uploads(path) && cloud::holds(path) {
                self.write_one(path, &self.download.content(id)?)?;
                self.arrived.insert(path.clone());
            }
        }
        self.download.note_arrived(&self.arrived).ok()
    }

    /// Writes one of them. Where something is already, the mark of an empty phone's space gives way; other words than the
    /// copy's, that no earlier attempt brought, are hers, and are kept with the copy's and asked about.
    fn write_one(&self, path: &str, content: &[u8]) -> Option<()> {
        if !cloud::uploads(path) {
            return Some(());
        }
        let relative = Path::new(path);
        self.space.parent_of(relative, true).ok()?;
        if self.space.read(relative).is_err() {
            store::create_in(&self.space, relative, content).ok()?;
        }
        // What she saved there meanwhile was not written over, and is asked about like any other.
        let there = self.space.read(relative).ok()?;
        if path == "vivarium.yml" {
            cloud::replace_the_mark(&self.space, content).ok()?;
        }
        let there = self.space.read(relative).unwrap_or(there);
        if there == content || self.arrived.contains(path) {
            return Some(());
        }
        self.ask_about(path, &there, content)
    }

    fn ask_about(&self, path: &str, there: &[u8], brought: &[u8]) -> Option<()> {
        let git = self.download.tip();
        let id = super::connect::device_id(self.device);
        let asker = cloud::Asker {
            name: self.device,
            id: &id,
        };
        let who = land::made_by(&git, "HEAD");
        let (held, mut question) = cloud::meet(&git, path, [there, brought], who, asker)?;
        if let Some(question) = &mut question {
            question.device_id = cloud::mark_of(&git, "HEAD");
        }
        // The question first: a cut after it leaves her words and the question, never the words alone.
        if let Some(question) = question {
            let told = serde_json::to_vec_pretty(&question).ok()?;
            store::create_in(&self.space, Path::new(&question.file()), &told).ok()?;
        }
        if held != there {
            let relative = Path::new(path);
            // As every join writes: under the locks a save of hers takes, and the screens are told of the page she has open.
            let (mut state, _files) = self.engine.to_write(&self.space, &[path]).ok()?;
            let written = state
                .store
                .write_in(&self.space, relative, &held, &store::hash(there));
            written.ok()?;
            let whole = self.space.path().join(relative);
            self.engine.tell_the_editor(&mut state, &whole, &held);
        }
        Some(())
    }
}

/// What this device remembers of the copy it just came from.
fn settings_of_a_new_device(
    folder: &Path,
    request: &CloudConnect,
    copy: crate::store::remote::Copy,
) -> cloud::Settings {
    let tracked = cloud::commit_at(&store::cloud_git(folder), cloud::TRACKED);
    cloud::Settings {
        user: copy.user(),
        github: copy.github.is_some(),
        address: copy.address,
        device_id: super::connect::device_id(&request.device),
        device_name: request.device.clone(),
        pushed: tracked,
        ..cloud::Settings::default()
    }
}

/// How a download that ended half way is told.
fn cut(done: u32, total: u32) -> impl Fn(RemoteError) -> CloudRefusal {
    move |error| match error {
        RemoteError::Offline | RemoteError::Failed => CloudRefusal::Cut {
            progress: CloudProgress {
                done,
                total,
                ..CloudProgress::default()
            },
        },
        error => CloudRefusal::from(error),
    }
}

/// How far a download that was cut got.
fn reached(root: &Path) -> CloudProgress {
    let (done, total) = cloud::download_reach(root);
    CloudProgress {
        done: u32::try_from(done).unwrap_or(u32::MAX),
        total: u32::try_from(total).unwrap_or(u32::MAX),
        ..CloudProgress::default()
    }
}

/// Where she asked for the space to go.
fn destination(request: &CloudConnect) -> Result<PathBuf, CloudRefusal> {
    let folder = request.folder.as_deref().map(PathBuf::from);
    let folder = folder
        .filter(|folder| folder.is_absolute())
        .ok_or(CloudRefusal::FolderTaken)?;
    if icloud::holds(&folder) {
        return Err(CloudRefusal::InICloud);
    }
    if too_deep(&folder) {
        return Err(CloudRefusal::TooDeep);
    }
    Ok(folder)
}

impl Engine {
    /// How far the download into `root` got, when it was cut and is this installation's.
    pub(super) fn cut_at(&self, root: &Path) -> Option<CloudProgress> {
        self.unfinished(root).map(|_| CloudProgress {
            stopped: cloud::is_stopped(root),
            ..reached(root)
        })
    }

    /// Goes on with a download that was cut, when the folder that is open is one that was being filled. It waits its turn like
    /// the others, and says whether there was one.
    pub(super) fn go_on_bringing(&self, root: &Path, asked: bool) -> bool {
        // A folder that only says so, and that this installation did not start, is left alone.
        let Some(pending) = self.unfinished(root) else {
            return false;
        };
        // One she stopped waits for her.
        if cloud::is_stopped(root) {
            return true;
        }
        let due = {
            let inner = lock(&self.cloud.inner);
            let last = inner.last_of(root);
            inner.bringing.is_none() && (asked || last.first() || last.retries())
        };
        if due {
            let _ = self.take_up(root, pending);
        }
        true
    }

    /// Takes a download up where it was, with the key that is kept.
    pub(super) fn take_up(&self, root: &Path, pending: Pending) -> CloudOutcome {
        let request = CloudConnect {
            address: pending.address,
            user: pending.user,
            key: None,
            github: pending.github,
            device: pending.device,
            join: false,
            folder: Some(root.to_string_lossy().into_owned()),
        };
        let outcome = self.bring_cloud_space(&request);
        self.download_came_to(root, &outcome);
        outcome
    }

    /// Looks for a copy of a space at an address, for her to say it is hers.
    #[must_use]
    pub fn find_cloud_copy(&self, request: &CloudConnect) -> CloudOutcome {
        let found = self.copy_for(request).and_then(|copy| {
            let (_, tip) = cloud::probe(&copy, self.phone)?;
            tip.as_ref().and_then(found_in).ok_or(CloudRefusal::NoCopy)
        });
        match found {
            Ok(found) => CloudOutcome::Found { found },
            Err(why) => CloudOutcome::Refused { why },
        }
    }

    /// Brings the space of the copy into `request.folder`, and opens it as soon as its own files are there. Asked again after a
    /// cut, it goes on.
    #[must_use]
    pub fn bring_cloud_space(&self, request: &CloudConnect) -> CloudOutcome {
        let ticket = self.cloud.asked.fetch_add(1, Ordering::SeqCst) + 1;
        let brought = {
            let _one = lock(&self.cloud.one);
            let brought = self.bring(request, ticket);
            lock(&self.cloud.inner).bringing = None;
            brought
        };
        self.cloud_changed();
        match brought {
            Ok(()) => CloudOutcome::Done {
                status: Box::new(self.cloud_status()),
            },
            Err(why) => CloudOutcome::Refused { why },
        }
    }

    fn bring(&self, request: &CloudConnect, ticket: u32) -> Result<(), CloudRefusal> {
        let folder = destination(request)?;
        let mut copy = self.copy_for(request)?;
        if copy.auth.is_none() {
            // Going on by itself: the key she typed is in the Keychain.
            copy = self.copy_with_kept_key(&copy.address, request.user.as_deref());
        }
        // Looked at every time, also when a download is taken up again.
        let (_, tip) = cloud::probe(&copy, self.phone)?;
        tip.as_ref()
            .and_then(found_in)
            .ok_or(CloudRefusal::NoCopy)?;
        self.keep_key(&copy)?;
        let download = self.begin_in(&folder, &copy, &request.device)?;
        // Noted in the app's own data: only this lets it go on by itself after a restart.
        self.note_copy(&folder, &copy);
        lock(&self.cloud.inner).filling = Some(folder.clone());
        let go_on = || self.still_wanted(ticket);
        let brought = self
            .fill(&folder, &download, &request.device, &go_on)
            .and_then(|()| self.settle_download(&folder, request, copy, &download, &go_on));
        // Pressed before the folder said it was being filled, too.
        if brought.is_err() && !go_on() {
            cloud::set_stopped(&folder, true);
        }
        brought
    }

    /// Starts the download into `folder`, which on the phone is a phone's space from its first file.
    fn begin_in(
        &self,
        folder: &Path,
        copy: &crate::store::remote::Copy,
        device: &str,
    ) -> Result<cloud::Download, CloudRefusal> {
        if self.phone {
            store::use_phone_side(folder);
        }
        cloud::begin_download(folder, copy.clone(), device).map_err(|error| match error.kind() {
            io::ErrorKind::DirectoryNotEmpty => CloudRefusal::FolderTaken,
            _ => CloudRefusal::Failed,
        })
    }

    fn progress(&self, progress: CloudProgress) {
        #[cfg(test)]
        super::arriving::SAID.with_borrow_mut(|said| said.push(progress.clone()));
        lock(&self.cloud.inner).bringing = Some(progress);
        self.cloud_changed();
    }

    /// Brings the files, a folder of the space at a time.
    fn fill(
        &self,
        folder: &Path,
        download: &cloud::Download,
        device: &str,
        go_on: &dyn Fn() -> bool,
    ) -> Result<(), CloudRefusal> {
        self.progress(CloudProgress::default());
        let files = download.list().map_err(cut(0, 0))?;
        let total = u32::try_from(files.len()).unwrap_or(u32::MAX);
        let groups = grouped(files);
        let said = Said::read(download, &groups, go_on).map_err(cut(0, total))?;
        let mut arriving = Arriving {
            engine: self,
            space: Directory::open(folder).map_err(|_| CloudRefusal::Failed)?,
            download,
            device,
            arrived: download.arrived(),
        };
        let mut before = 0_u32;
        for (at, group) in groups.iter().enumerate() {
            let reached = bring_group(&arriving, group, &|here| {
                self.progress(said.at(at, before + here, total));
                go_on()
            });
            reached.map_err(|(here, error)| cut(before + here, total)(error))?;
            arriving
                .write_missing(&group.files, go_on)
                .ok_or(CloudRefusal::Failed)?;
            before += u32::try_from(group.files.len()).unwrap_or(0);
            if !go_on() {
                return Err(cut(before, total)(RemoteError::Failed));
            }
            if at == 0 {
                self.enter(folder).map_err(|_| CloudRefusal::Failed)?;
            }
            self.has_come(folder, group);
        }
        self.progress(said.at(groups.len(), before, total));
        Ok(())
    }

    /// A tree is in the library once it has come whole.
    fn has_come(&self, folder: &Path, group: &Group) {
        if group.index().is_some() {
            self.adopt_tree_of(folder, &group.folder);
        }
    }

    /// Opens the space that is arriving and tells the screens: she can go in while the rest comes. One that is open already, because
    /// it goes on after a cut, stays as it is, with what she has open in it.
    fn enter(&self, folder: &Path) -> Result<(), EngineError> {
        if self.is_in(folder) {
            return Ok(());
        }
        self.adopt_space(folder, KeptOutside::default())?;
        self.tell(LibraryEvent::Space);
        Ok(())
    }

    /// Brings the older versions and has the space connected to the copy it came from.
    fn settle_download(
        &self,
        folder: &Path,
        request: &CloudConnect,
        copy: crate::store::remote::Copy,
        download: &cloud::Download,
        go_on: &dyn Fn() -> bool,
    ) -> Result<(), CloudRefusal> {
        let total = lock(&self.cloud.inner).bringing.clone().unwrap_or_default();
        download
            .history(go_on)
            .map_err(|_| CloudRefusal::Cut { progress: total })?;
        let settings = settings_of_a_new_device(folder, request, copy);
        cloud::save(folder, &settings).map_err(|_| CloudRefusal::Failed)?;
        download.finish().map_err(|_| CloudRefusal::Failed)?;
        // What is here has just come from the copy: it has answered.
        lock(&self.cloud.inner).answered = self.root().ok();
        Ok(())
    }
}

/// Brings the contents of one group, telling how many of its files are here; when cut, how many had come.
fn bring_group(
    arriving: &Arriving<'_>,
    group: &Group,
    tell: &dyn Fn(u32) -> bool,
) -> Result<(), (u32, RemoteError)> {
    let ids: BTreeSet<&String> = group.files.iter().map(|(_, id)| id).collect();
    let ids: Vec<String> = ids.into_iter().cloned().collect();
    let count = u32::try_from(group.files.len()).unwrap_or(0);
    let mut reached = 0;
    let got = arriving.download.contents(&ids, &mut |here| {
        reached = u32::try_from(here).unwrap_or(0).min(count);
        tell(reached)
    });
    got.map_err(|error| (reached, error))
}

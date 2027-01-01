//! What a download says it has brought: the voice and the guide, then each tree by its title, read from the copy.

use std::sync::atomic::Ordering;

use crate::base::locks;
use crate::cloud;
use crate::cloud::payload::{CloudArriving, CloudArrivingTree, CloudProgress};
use crate::engine::Engine;
use crate::library::space;
use crate::store::remote::RemoteError;

/// The files that come together: those of one folder of the space, the one that makes a folder a tree last.
pub(super) struct Group {
    pub(super) folder: String,
    pub(super) files: Vec<(String, String)>,
    /// Whether it is one of the space's own folders, which come before any tree.
    pub(super) own: bool,
}

impl Group {
    /// The id of the file that would make this folder a tree.
    pub(super) fn index(&self) -> Option<&String> {
        let index = format!("{}/index.md", self.folder);
        let found = self.files.iter().find(|(path, _)| *path == index);
        found.filter(|_| !self.own).map(|(_, id)| id)
    }
}

/// What is said while the groups arrive.
#[derive(Default)]
pub(super) struct Said {
    own: usize,
    /// The title of each group that is a tree, by its place.
    trees: Vec<(usize, String)>,
}

impl Said {
    /// Reads the titles before anything of the trees arrives. None when the download is to end here.
    pub(super) fn read(
        download: &cloud::Download,
        groups: &[Group],
        go_on: &dyn Fn() -> bool,
    ) -> Result<Self, RemoteError> {
        let ids: Vec<String> = groups.iter().filter_map(Group::index).cloned().collect();
        download.contents(&ids, &mut |_| go_on())?;
        let title = |(at, group): (usize, &Group)| {
            let held = download.content(group.index()?)?;
            let title = space::tree_title(&String::from_utf8_lossy(&held))?;
            Some((at, title))
        };
        Ok(Self {
            own: groups.iter().filter(|group| group.own).count(),
            trees: groups.iter().enumerate().filter_map(title).collect(),
        })
    }

    /// The progress while the group at `now` arrives.
    pub(super) fn at(&self, now: usize, done: u32, total: u32) -> CloudProgress {
        let state = |from: usize, to: usize| match () {
            () if now > to => CloudArriving::Here,
            () if now >= from => CloudArriving::Coming,
            () => CloudArriving::Waiting,
        };
        let voice = self.own.checked_sub(1).map(|last| state(0, last));
        let trees = self.trees.iter().map(|(at, name)| CloudArrivingTree {
            name: name.clone(),
            state: state(*at, *at),
        });
        CloudProgress {
            done,
            total,
            voice,
            trees: trees.collect(),
            ..CloudProgress::default()
        }
    }
}

#[cfg(test)]
thread_local! {
    /// In a test, «Parar» is pressed after this many looks.
    pub(crate) static LOOKS_LEFT: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
    /// In a test, what was said of the download, in order.
    pub(crate) static SAID: std::cell::RefCell<Vec<CloudProgress>> = const { std::cell::RefCell::new(Vec::new()) };
}

impl Engine {
    /// «Parar»: the download ends between one piece and the next, what is here stays, and it goes on when she asks again.
    pub fn stop_bringing(&self) {
        let asked = self.cloud.asked.load(Ordering::SeqCst);
        self.cloud.stopped.store(asked, Ordering::SeqCst);
        let filling = locks::lock(&self.cloud.inner).filling.clone();
        if let Some(folder) = filling {
            cloud::set_stopped(&folder, true);
        }
    }

    /// Her own press on «Reintentar»: a download she stopped may go on again.
    pub fn resume_bringing(&self) {
        if let Ok(root) = self.root() {
            cloud::set_stopped(&root, false);
        }
    }

    /// «Poner al día», her own press: a download she stopped goes on, and the copy catches up in the background.
    pub fn catch_up_cloud(&self) {
        self.resume_bringing();
        self.cloud_come_back();
    }

    /// Whether the download asked for as number `ticket` is still wanted.
    pub(super) fn still_wanted(&self, ticket: u32) -> bool {
        #[cfg(test)]
        if let Some(left) = LOOKS_LEFT.get() {
            LOOKS_LEFT.set(left.checked_sub(1));
            if left == 0 {
                self.stop_bringing();
            }
        }
        self.cloud.stopped.load(Ordering::SeqCst) < ticket
    }
}

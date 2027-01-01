//! «Copia en la nube»: a private remote of the space's own repository. Every version is uploaded as it is made, what is new is brought
//! when the app opens or comes back and on «Poner al día», and nothing waits for it: writing goes on whatever the copy does. A push
//! is never forced and nothing in the copy is rewritten.

mod answered;
pub(crate) mod arriving;
mod bring;
mod changes;
mod connect;
mod github;
mod github_copies;
mod held_back;
mod icloud;
mod joined;
pub(crate) mod land;
mod naming;
mod places;
mod questions;
mod record;
mod round;
#[cfg(test)]
mod tests;
mod worker;

pub(crate) use answered::Answered;
pub use github::{GithubCopies, GithubCopy};

use std::io;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::base::trouble_log::Heeded;
use crate::cloud;
use crate::cloud::event::CloudEvent;
use crate::cloud::payload::{
    self, CloudFile, CloudIncoming, CloudProgress, CloudState, CloudStatus,
};
use crate::cloud::sign_in::Github;
use crate::engine::Engine;
use crate::store::remote::Auth;
use crate::store::{self, Directory, Moment};

pub(crate) fn declarations(cfg: &ts_rs::Config) -> Vec<String> {
    let mut all = payload::declarations(cfg);
    all.extend(github::declarations(cfg));
    all
}

/// Where the app keeps the key of a copy: the Keychain. The engine never writes one down.
pub trait CloudKeys: Send + Sync {
    /// The key she gave for `user` at `address`, when it is kept.
    fn key(&self, address: &str, user: &str) -> Option<String>;
    /// Keeps it.
    ///
    /// # Errors
    /// When the Keychain does not take it.
    fn keep(&self, address: &str, user: &str, key: &str) -> io::Result<()>;
    /// Lets go of it.
    fn forget(&self, address: &str, user: &str);
}

/// What the engine keeps of the copy while it runs.
#[derive(Default)]
pub(crate) struct Runtime {
    /// Held while something talks to the copy, so that two never meet.
    one: Mutex<()>,
    github: Github,
    inner: Mutex<Inner>,
    /// How many downloads she has asked for, and up to which of them she pressed «Parar».
    asked: AtomicU32,
    stopped: AtomicU32,
    /// She pressed «Desconectar» and waits for what is being sent to end where it is.
    leaving: AtomicBool,
}

#[derive(Default)]
struct Inner {
    sweep: cloud::Sweep,
    last: round::Last,
    /// The space `last` is about.
    last_of: Option<std::path::PathBuf>,
    /// The space whose copy has been asked, and has answered or could not be reached, since the app started.
    answered: Option<std::path::PathBuf>,
    bringing: Option<CloudProgress>,
    /// The folder the last download she asked for is filling.
    filling: Option<std::path::PathBuf>,
    /// What another device made and is coming now.
    incoming: Option<CloudIncoming>,
    /// The title of the tree whose files go now, in the first upload.
    sending: Option<String>,
    keys: Option<Arc<dyn CloudKeys>>,
    notes: record::Notes,
    notes_in: Option<std::path::PathBuf>,
    worker: worker::Handle,
}

impl Inner {
    /// How the last turn of the space at `root` ended: what became of another space says nothing of this one.
    fn last_of(&self, root: &Path) -> round::Last {
        if self.last_of.as_deref() == Some(root) {
            self.last
        } else {
            round::Last::default()
        }
    }
}

impl Engine {
    /// Keeps where the keys of a copy are, as [`Engine::hand_services`] hands it.
    pub(crate) fn keep_keys_in(&self, keys: Arc<dyn CloudKeys>) {
        lock(&self.cloud.inner).keys = Some(keys);
    }

    /// The copy as the screens draw it.
    #[must_use]
    pub fn cloud_status(&self) -> CloudStatus {
        let Ok(root) = self.root() else {
            return CloudStatus::default();
        };
        let (last, asked, bringing, left_out, (incoming, sending)) = {
            let inner = lock(&self.cloud.inner);
            let left_out: Vec<_> = inner.sweep.left_out.iter().map(CloudFile::of).collect();
            let asked = inner.answered.as_ref() == Some(&root);
            (
                inner.last_of(&root).state,
                asked,
                inner.bringing.clone(),
                left_out,
                (inner.incoming.clone(), inner.sending.clone()),
            )
        };
        let questions = questions::shown(self, &root);
        let git = store::cloud_git(&root);
        let settings = self.connected(&root);
        let pending = waiting_to_go(&git, settings.as_ref());
        let cut = bringing.is_none().then(|| self.cut_at(&root)).flatten();
        let state = match bringing {
            Some(progress) => CloudState::CatchingUp {
                progress: Some(progress),
                incoming: None,
            },
            None => self.state_at_rest(&root, settings.is_some(), (last, asked), pending),
        };
        let state = state.carrying(incoming, sending);
        let state = state.told_of_what_waits(&left_out);
        let (address, user, github) = self.copy_of_the_folder(&root, settings.as_ref());
        CloudStatus {
            state,
            cut,
            address,
            user,
            github,
            caught_up_at: settings.as_ref().and_then(|settings| settings.caught_up_at),
            pending,
            left_out,
            questions,
            devices: changes::devices(&git, settings.as_ref()),
        }
    }

    /// The address, the account and whether it is at GitHub: of the copy the space has, or of the one it is still coming from.
    fn copy_of_the_folder(
        &self,
        root: &Path,
        settings: Option<&cloud::Settings>,
    ) -> (Option<String>, Option<String>, bool) {
        if let Some(settings) = settings {
            let user = settings.user.clone();
            return (Some(settings.address.clone()), user, settings.github);
        }
        match self.unfinished(root) {
            Some(pending) => (Some(pending.address), pending.user, pending.github),
            None => (None, None, false),
        }
    }

    /// What the copy is at when nothing is being brought.
    fn state_at_rest(
        &self,
        root: &Path,
        connected: bool,
        (last, asked): (round::Turn, bool),
        pending: u32,
    ) -> CloudState {
        if self.unfinished(root).is_some() {
            return last.shown(1);
        }
        // The folder is not there to say it has a copy, but this installation connected it.
        if self.was_connected_and_is_gone(root) {
            return round::Turn::Failed.shown(pending);
        }
        if !connected {
            return CloudState::NotConnected;
        }
        // Until the copy has answered once, nothing says this device holds what the copy does: only how far the first upload is.
        let turn = if asked || matches!(last, round::Turn::Running(_)) {
            last
        } else {
            round::Turn::Running(None)
        };
        turn.shown(pending)
    }

    /// «Desconectar»: this device stops uploading and bringing. Nothing is deleted, here or in the copy.
    ///
    /// # Errors
    /// When no space is open or what the device remembers of the copy cannot be forgotten.
    pub fn disconnect_cloud(&self) -> Result<CloudStatus, EngineError> {
        let root = self.root()?;
        self.cloud.leaving.store(true, Ordering::SeqCst);
        let _one = lock(&self.cloud.one);
        self.cloud.leaving.store(false, Ordering::SeqCst);
        if let Some(settings) = cloud::settings(&root) {
            self.let_go_of_key(&root, &settings);
            cloud::forget(&root)?;
            self.forget_note(&root);
        }
        lock(&self.cloud.inner).last = round::Last::default();
        self.cloud_changed();
        Ok(self.cloud_status())
    }

    /// Whether what is being sent is to end, because she is disconnecting.
    pub(crate) fn is_leaving(&self) -> bool {
        self.cloud.leaving.load(Ordering::SeqCst)
    }

    /// Whether a folder this installation connected is not a space any more: emptied, taken away or unreadable.
    fn was_connected_and_is_gone(&self, root: &Path) -> bool {
        !cloud::is_space(root) && self.was_noted(root)
    }

    fn cloud_changed(&self) {
        self.tell(CloudEvent::Changed);
    }

    /// A key is let go of only for a copy this installation connected: a folder's word erases nothing.
    fn let_go_of_key(&self, root: &Path, settings: &cloud::Settings) {
        let Some(user) = settings.user.as_deref() else {
            return;
        };
        if self.connected(root).is_none() {
            return;
        }
        if settings.github {
            if !self.account_used_beside(root, user) {
                self.forget_github(user);
            }
        } else if let Some(keys) = self.keys() {
            keys.forget(&settings.address, user);
        }
    }

    fn keys(&self) -> Option<Arc<dyn CloudKeys>> {
        lock(&self.cloud.inner).keys.clone()
    }

    /// The copy of a space with the key she typed, as the app keeps it.
    fn copy_with_kept_key(&self, address: &str, user: Option<&str>) -> crate::store::remote::Copy {
        let keys = self.keys();
        let auth = user.and_then(|user| {
            let key = keys?.key(address, user)?;
            Some(Auth {
                user: user.to_owned(),
                key,
            })
        });
        crate::store::remote::Copy {
            address: address.to_owned(),
            auth,
            github: None,
        }
    }

    /// Puts in a version whatever goes to the copy and no version holds yet.
    pub(crate) fn record_for_the_copy(&self, root: &Path) -> Option<()> {
        if !cloud::is_space(root) {
            return None;
        }
        self.version(Moment::Now);
        let _one_at_a_time = lock(&self.recording);
        // A file that a save moved aside and did not put back is not one she deleted.
        self.settle_files(&Directory::open(root).ok()?);
        self.write_what_waits(root);
        let theirs = held_back::Theirs::of(root);
        let mut sweep = std::mem::take(&mut lock(&self.cloud.inner).sweep);
        let mut done = cloud::sweep(root, &mut sweep);
        if done.is_some() && self.ask_about_what_waits(root, &theirs) {
            done = cloud::sweep(root, &mut sweep);
        }
        lock(&self.cloud.inner).sweep = sweep;
        done
    }

    /// Before and after a tree leaves the space: what it holds, pictures too, is in a version, and then that it went.
    pub(crate) fn keep_for_the_copy(&self) {
        if let Ok(root) = self.root()
            && self.connected(&root).is_some()
        {
            self.record_for_the_copy(&root)
                .noted("cloud", "version-not-recorded");
        }
    }
}

/// How many versions wait to go up.
fn waiting_to_go(git: &store::Git, settings: Option<&cloud::Settings>) -> u32 {
    settings.map_or(0, |settings| {
        let waiting = cloud::waiting(git, settings.pushed.as_deref()).len();
        u32::try_from(waiting).unwrap_or(u32::MAX)
    })
}

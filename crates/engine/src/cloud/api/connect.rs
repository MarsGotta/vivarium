//! «Conectar»: the address is looked at without writing to it, and only an empty one, or this work's own copy, is taken.

use std::path::Path;

use vivarium_core::slug;

use super::{icloud, round};
use crate::base::error::EngineError;
use crate::base::locks::lock;
use crate::cloud;
use crate::cloud::payload::{CloudConnect, CloudFound, CloudOutcome, CloudRefusal};
use crate::engine::Engine;
use crate::library::event::LibraryEvent;
use crate::store::remote::{Auth, RemoteError};
use crate::store::{self, Moment, device};

impl From<RemoteError> for CloudRefusal {
    fn from(error: RemoteError) -> Self {
        match error {
            RemoteError::Offline => CloudRefusal::Offline,
            RemoteError::SignIn => CloudRefusal::SignIn,
            RemoteError::Gone => CloudRefusal::BadAddress,
            RemoteError::NoRoom => CloudRefusal::NoRoom,
            RemoteError::Behind | RemoteError::Failed => CloudRefusal::Failed,
        }
    }
}

/// An address of the web without a user or key in it, or a folder of this computer.
fn is_address(address: &str) -> bool {
    if address.chars().any(char::is_control) || address.starts_with('-') {
        return false;
    }
    let web = address.strip_prefix("https://").map(|rest| {
        let host = rest.split('/').next().unwrap_or_default();
        !host.is_empty() && !host.contains(['@', '*'])
    });
    web.unwrap_or_else(|| Path::new(address).is_absolute())
}

/// The copy a request names, with the key as she typed it.
pub(super) fn requested(
    request: &CloudConnect,
) -> Result<crate::store::remote::Copy, CloudRefusal> {
    let address = request.address.trim();
    if !is_address(address) {
        return Err(CloudRefusal::BadAddress);
    }
    let auth = request
        .user
        .as_ref()
        .zip(request.key.as_ref())
        .map(|(user, key)| Auth {
            user: user.clone(),
            key: key.clone(),
        });
    Ok(crate::store::remote::Copy {
        address: address.to_owned(),
        auth,
        github: None,
    })
}

/// What a copy of a space holds, when what is there is one.
pub(super) fn found_in(tip: &cloud::Tip) -> Option<CloudFound> {
    tip.paths
        .iter()
        .any(|path| path == cloud::SPACE_MARK)
        .then(|| {
            let trees = tip
                .paths
                .iter()
                .filter(|path| {
                    path.strip_suffix("/index.md")
                        .is_some_and(|folder| !folder.contains('/') && folder != "voice")
                })
                .count();
            CloudFound {
                trees: u32::try_from(trees).unwrap_or(u32::MAX),
                at: tip.at,
                device: tip.device.clone(),
            }
        })
}

/// A name no other device of the copy has as its id.
pub(super) fn device_id(name: &str) -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_nanos());
    let of = format!("{name} {now} {}", std::process::id());
    let id: String = slug(name).chars().take(24).collect();
    format!("{id}-{}", &store::hash(of.as_bytes())[..12])
}

impl Engine {
    /// Connects the space to the copy at an address. The first upload goes on by itself: nothing waits for it.
    ///
    /// # Errors
    /// When no space is open.
    pub fn connect_cloud(&self, request: &CloudConnect) -> Result<CloudOutcome, EngineError> {
        let root = self.root()?;
        if let Some(entered) = self.enter_a_cut_download(&root, request) {
            return Ok(entered);
        }
        let outcome = {
            let _one = lock(&self.cloud.one);
            self.try_connect(&root, request)
        };
        Ok(match outcome {
            Ok(()) => {
                self.cloud_come_back();
                CloudOutcome::Done {
                    status: Box::new(self.cloud_status()),
                }
            }
            Err(why) => CloudOutcome::Refused { why },
        })
    }

    /// The way into the copy asked again while its download is unfinished, as when its key is no longer taken: what she gives is
    /// kept, and the download goes on from where it was. None when the folder is not one being filled from that address.
    fn enter_a_cut_download(&self, root: &Path, request: &CloudConnect) -> Option<CloudOutcome> {
        let pending = self.unfinished(root)?;
        // Only with something new to get in by, for the copy and the account the download already has.
        let same = pending.address == request.address.trim() && pending.github == request.github;
        let brings = request.github || (request.key.is_some() && request.user == pending.user);
        if !same || !brings {
            return None;
        }
        let entered = {
            let _one = lock(&self.cloud.one);
            let copy = self.copy_for(request);
            copy.and_then(|copy| {
                cloud::probe(&copy, self.phone)?;
                self.keep_key(&copy)
            })
        };
        if let Err(why) = entered {
            return Some(CloudOutcome::Refused { why });
        }
        cloud::set_stopped(root, false);
        Some(match self.take_up(root, pending) {
            // It did not move: the copy is not being reached.
            CloudOutcome::Refused {
                why: CloudRefusal::Cut { .. },
            } => CloudOutcome::Refused {
                why: CloudRefusal::Offline,
            },
            outcome => outcome,
        })
    }

    fn try_connect(&self, root: &Path, request: &CloudConnect) -> Result<(), CloudRefusal> {
        if let Some(progress) = self.cut_at(root) {
            return Err(CloudRefusal::Cut { progress });
        }
        may_hold_a_copy(root)?;
        if !cloud::is_space(root) {
            return Err(CloudRefusal::Failed);
        }
        let copy = self.copy_for(request)?;
        let (found, tip) = cloud::probe(&copy, self.phone)?;
        may_connect(root, request.join, &found, tip.as_ref())?;
        self.keep_key(&copy)?;
        self.note_copy(root, &copy);
        self.version(Moment::Now);
        let git = store::cloud_git(root);
        cloud::untrack(&git);
        let settings = cloud::Settings {
            user: copy.user(),
            github: copy.github.is_some(),
            address: copy.address,
            device_id: device_id(&request.device),
            device_name: request.device.clone(),
            since: cloud::commit_at(&git, "HEAD"),
            ..cloud::Settings::default()
        };
        cloud::save(root, &settings).map_err(|_| CloudRefusal::Failed)?;
        lock(&self.cloud.inner).last = round::Last::default();
        Ok(())
    }

    pub(super) fn keep_key(&self, copy: &crate::store::remote::Copy) -> Result<(), CloudRefusal> {
        // A token of GitHub is kept by its sign-in, under the account and not under the address.
        let Some(auth) = copy.auth.as_ref().filter(|_| copy.github.is_none()) else {
            return Ok(());
        };
        let keys = lock(&self.cloud.inner).keys.clone();
        keys.ok_or(CloudRefusal::Failed)?
            .keep(&copy.address, &auth.user, &auth.key)
            .map_err(|_| CloudRefusal::Failed)
    }
}

/// Whether the space can have a copy at all.
pub(super) fn may_hold_a_copy(root: &Path) -> Result<(), CloudRefusal> {
    if !store::keeps(root) {
        return Err(CloudRefusal::NoVersions);
    }
    if icloud::holds(root) {
        return Err(CloudRefusal::InICloud);
    }
    if too_deep(root) {
        return Err(CloudRefusal::TooDeep);
    }
    // Half filled by a download this installation did not begin.
    if device::half_filled(root) {
        return Err(CloudRefusal::FolderTaken);
    }
    Ok(())
}

/// Whether the way to a space's folder leaves no room for the paths inside it.
pub(super) fn too_deep(root: &Path) -> bool {
    root.as_os_str().len() > cloud::ROOT_MOST
}

/// Whether what is at the address may become this space's copy: nothing, or a copy of a space that she says is hers, or one this
/// space's history already holds.
fn may_connect(
    root: &Path,
    join: bool,
    found: &cloud::Found,
    tip: Option<&cloud::Tip>,
) -> Result<(), CloudRefusal> {
    if found.others {
        return Err(CloudRefusal::NotEmpty);
    }
    let Some(tip) = tip else { return Ok(()) };
    let copy = found_in(tip).ok_or(CloudRefusal::NotEmpty)?;
    let known = cloud::commit_at(&store::cloud_git(root), &tip.commit).is_some();
    if join || known {
        Ok(())
    } else {
        Err(CloudRefusal::AlreadyACopy { found: copy })
    }
}

impl Engine {
    /// «Moverla»: takes the space out of iCloud to `destination`, a folder that does not exist yet, and opens it there. Every
    /// window is told: what was open belongs to the folder that is gone.
    ///
    /// # Errors
    /// When the destination is taken or inside iCloud too, or the folder cannot be moved whole.
    pub fn move_space_out_of_icloud(&self, destination: &str) -> Result<(), EngineError> {
        let root = self.root()?;
        let destination = Path::new(destination);
        if !destination.is_absolute() || icloud::holds(destination) {
            return Err(EngineError::Invalid(
                "the folder cannot go there".to_owned(),
            ));
        }
        if destination.symlink_metadata().is_ok() {
            return Err(EngineError::FolderTaken);
        }
        let kept = self.kept_outside(&root)?;
        self.close_work();
        {
            let _stays_still = lock(&self.recording);
            store::move_space(&root, destination)?;
        }
        self.adopt_space(destination, kept)?;
        if let Ok(moved) = self.root() {
            self.move_note(&root, &moved);
        }
        self.tell(LibraryEvent::Space);
        Ok(())
    }
}

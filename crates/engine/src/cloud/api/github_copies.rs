//! The repositories at GitHub: the one of the first copy, made private or taken when it is hers already, and the ones that hold a
//! space, to bring it from.

use std::path::Path;

use super::connect::{found_in, may_hold_a_copy};
use super::github::{GithubCopies, GithubCopy};
use crate::base::error::EngineError;
use crate::cloud::github::{Created, GithubError, Repo};
use crate::cloud::payload::{CloudConnect, CloudOutcome, CloudRefusal};
use crate::cloud::sign_in::GithubCreate;
use crate::cloud::{self, github as api};
use crate::engine::Engine;
use crate::library::space;

/// How many names are tried for «No, crear otra copia».
const NAMES: u32 = 9;

impl Engine {
    fn no_access(&self, taken: Option<&str>) -> CloudRefusal {
        CloudRefusal::NoAccess {
            page: self.sites().access_page(),
            taken: taken.map(str::to_owned),
        }
    }

    /// Makes the private repository of the space, or takes the one of hers that is already there, and connects to it. What is in
    /// one that was there is looked at as at any other address.
    ///
    /// # Errors
    /// When no space is open.
    pub fn create_github_copy(&self, request: &GithubCreate) -> Result<CloudOutcome, EngineError> {
        let root = self.root()?;
        // Getting in again while the download is unfinished is for the copy it already has.
        let address = match self.unfinished(&root) {
            Some(pending) if pending.github => Ok(pending.address),
            Some(_) => self
                .cut_at(&root)
                .map_or(Err(CloudRefusal::Failed), |progress| {
                    Err(CloudRefusal::Cut { progress })
                }),
            None => may_hold_a_copy(&root).and_then(|()| self.own_repo(&root, request.another)),
        };
        let address = match address {
            Ok(address) => address,
            Err(why) => return Ok(CloudOutcome::Refused { why }),
        };
        let connected = self.connect_cloud(&CloudConnect {
            address: address.clone(),
            user: None,
            key: None,
            github: true,
            device: request.device.clone(),
            join: request.join,
            folder: None,
        })?;
        Ok(match connected {
            // A repository GitHub has and git does not find is one the App may not reach.
            CloudOutcome::Refused {
                why: CloudRefusal::BadAddress,
            } => CloudOutcome::Refused {
                why: self.no_access(self.sites().repo_of(&address).map(|(_, name)| name)),
            },
            outcome => outcome,
        })
    }

    /// The address of the repository the copy goes to.
    fn own_repo(&self, root: &Path, another: bool) -> Result<String, CloudRefusal> {
        let login = self.github_login().ok_or(CloudRefusal::SignIn)?;
        let folder = root.file_name().map(|name| name.to_string_lossy());
        let title = space::display_name(root).or_else(|| folder.map(|name| name.into_owned()));
        let base = api::repo_name(&title.unwrap_or_default());
        for attempt in 1..=NAMES {
            let name = match attempt {
                1 => base.clone(),
                _ => format!("{base}-{attempt}"),
            };
            match self.repo_named(&login, &name, another)? {
                Some(repo) if repo.private => return Ok(repo.address),
                // Only a private one is ever written to.
                Some(_) => return Err(CloudRefusal::NotEmpty),
                None => {}
            }
        }
        Err(CloudRefusal::NotEmpty)
    }

    /// The repository of that name, made now or already there. None when it is there and another one was asked for.
    fn repo_named(
        &self,
        login: &str,
        name: &str,
        another: bool,
    ) -> Result<Option<Repo>, CloudRefusal> {
        let made = self.with_github(login, |sites, token| api::create_repo(sites, token, name));
        match made {
            Ok(Created::Made(repo)) => Ok(Some(repo)),
            Ok(Created::Refused) if another => Ok(None),
            Ok(Created::Refused) => self
                .with_github(login, |sites, token| api::repo(sites, token, login, name))
                .map(Some)
                .map_err(|error| self.refused(error, Some(name))),
            Err(error) => Err(self.refused(error, None)),
        }
    }

    fn refused(&self, error: GithubError, taken: Option<&str>) -> CloudRefusal {
        match error {
            GithubError::Forbidden | GithubError::Missing => self.no_access(taken),
            error => error.into(),
        }
    }

    /// The repositories the App can reach that hold a space, for «Traer mi espacio».
    #[must_use]
    pub fn github_copies(&self) -> GithubCopies {
        match self.copies_there() {
            Ok(copies) => GithubCopies::Found { copies },
            Err(why) => GithubCopies::Refused { why },
        }
    }

    fn copies_there(&self) -> Result<Vec<GithubCopy>, CloudRefusal> {
        let login = self.github_login().ok_or(CloudRefusal::SignIn)?;
        let repos = self
            .with_github(&login, api::repos)
            .map_err(|error| self.refused(error, None))?;
        let mut copies = Vec::new();
        for repo in repos {
            let holds = self
                .with_github(&login, |sites, token| {
                    api::holds_a_space(sites, token, &repo)
                })
                .map_err(|error| self.refused(error, None))?;
            if !holds {
                continue;
            }
            let (_, tip) = cloud::probe(
                &self.copy_of(&repo.address, Some(&login), true)?,
                self.phone,
            )?;
            copies.extend(tip.as_ref().and_then(found_in).map(|found| GithubCopy {
                name: repo.name,
                address: repo.address,
                found,
            }));
        }
        Ok(copies)
    }
}

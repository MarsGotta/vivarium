//! The questions of the REST API a copy needs: who she is, making its repository and finding one. Only the fields used are read.

use serde::Deserialize;

use super::http::{self, parsed, refusal};
use super::{GithubError, Sites};

/// The most pages of a hundred that are read of a list.
const PAGES: u32 = 3;

/// A repository the App can reach, with an address that was checked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Repo {
    pub(crate) name: String,
    pub(crate) owner: String,
    pub(crate) address: String,
    pub(crate) private: bool,
}

#[derive(Deserialize)]
struct Owner {
    login: String,
}

#[derive(Deserialize)]
struct RepoAnswer {
    name: String,
    owner: Owner,
    private: bool,
    html_url: String,
}

impl RepoAnswer {
    /// The repository, when the address GitHub gives is the one its owner and name make.
    fn checked(self, sites: &Sites) -> Result<Repo, GithubError> {
        let address = sites
            .address(&self.owner.login, &self.name)
            .filter(|address| *address == self.html_url)
            .ok_or(GithubError::Unexpected)?;
        Ok(Repo {
            name: self.name,
            owner: self.owner.login,
            address,
            private: self.private,
        })
    }
}

/// The body of a success, or what the refusal means.
fn answer((status, body): (ureq::http::StatusCode, Vec<u8>)) -> Result<Vec<u8>, GithubError> {
    if status.is_success() {
        Ok(body)
    } else {
        Err(refusal(status))
    }
}

/// Who the token is of.
pub(crate) fn login(sites: &Sites, token: &str) -> Result<String, GithubError> {
    let owner: Owner = parsed(&answer(http::get(sites, token, "/user")?)?)?;
    Some(owner.login)
        .filter(|login| Sites::is_login(login))
        .ok_or(GithubError::Unexpected)
}

/// What asking for a new repository came to.
pub(crate) enum Created {
    Made(Repo),
    /// It was refused as asked: most likely the name is taken.
    Refused,
}

/// Makes a repository of her own, private.
pub(crate) fn create_repo(sites: &Sites, token: &str, name: &str) -> Result<Created, GithubError> {
    let wanted = serde_json::json!({
        "name": name,
        "private": true,
        "auto_init": false,
        "has_issues": false,
        "has_projects": false,
        "has_wiki": false,
    });
    let (status, body) = http::post(sites, token, "/user/repos", &wanted)?;
    if status.as_u16() == 422 {
        return Ok(Created::Refused);
    }
    let made: RepoAnswer = parsed(&answer((status, body))?)?;
    made.checked(sites).map(Created::Made)
}

/// The repository `name` of `owner`, when the App can see it.
pub(crate) fn repo(
    sites: &Sites,
    token: &str,
    owner: &str,
    name: &str,
) -> Result<Repo, GithubError> {
    sites.address(owner, name).ok_or(GithubError::Unexpected)?;
    let path = format!("/repos/{owner}/{name}");
    let found: RepoAnswer = parsed(&answer(http::get(sites, token, &path)?)?)?;
    found.checked(sites)
}

/// Whether the repository holds the file every space has at its root.
pub(crate) fn holds_a_space(sites: &Sites, token: &str, repo: &Repo) -> Result<bool, GithubError> {
    let path = format!("/repos/{}/{}/contents/vivarium.yml", repo.owner, repo.name);
    match answer(http::get(sites, token, &path)?) {
        Ok(_) => Ok(true),
        Err(GithubError::Missing) => Ok(false),
        Err(error) => Err(error),
    }
}

#[derive(Deserialize)]
struct Installation {
    id: u64,
}

#[derive(Deserialize)]
struct Installations {
    installations: Vec<Installation>,
}

#[derive(Deserialize)]
struct Repositories {
    repositories: Vec<serde_json::Value>,
}

/// Each page of a list, until one is not full or there are too many.
fn pages(
    sites: &Sites,
    token: &str,
    path: &str,
    take: &mut dyn FnMut(&[u8]) -> Result<usize, GithubError>,
) -> Result<(), GithubError> {
    for page in 1..=PAGES {
        let asked = format!("{path}?per_page=100&page={page}");
        if take(&answer(http::get(sites, token, &asked)?)?)? < 100 {
            break;
        }
    }
    Ok(())
}

/// The private repositories the App was given. One whose names or address are not as they should be is left out.
pub(crate) fn repos(sites: &Sites, token: &str) -> Result<Vec<Repo>, GithubError> {
    let mut installations = Vec::new();
    pages(sites, token, "/user/installations", &mut |body| {
        let page: Installations = parsed(body)?;
        let count = page.installations.len();
        installations.extend(page.installations.into_iter().map(|one| one.id));
        Ok(count)
    })?;
    let mut found = Vec::new();
    for id in installations {
        let path = format!("/user/installations/{id}/repositories");
        pages(sites, token, &path, &mut |body| {
            let page: Repositories = parsed(body)?;
            let count = page.repositories.len();
            found.extend(page.repositories.into_iter().filter_map(|one| {
                let one: RepoAnswer = serde_json::from_value(one).ok()?;
                one.checked(sites).ok().filter(|repo| repo.private)
            }));
            Ok(count)
        })?;
    }
    Ok(found)
}

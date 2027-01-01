//! Where GitHub is, who Vivarium is to it, and what is assumed of it and could not be verified. All of it is here, to be changed in
//! one place.
//!
//! Assumed of GitHub, to be tried with an account that can be thrown away (`docs.github.com` does not say):
//! - a personal account can install the App, and `POST /user/repos` works with a user token and «Repository creation» alone;
//! - until the App is installed, making a repository answers 403 or 404, and she is sent to [`Sites::access_page`];
//! - 422 to `POST /user/repos` is a name that is taken;
//! - the sign-in's endpoints take their fields as a form in the body, as OAuth has it (the pages call them query parameters);
//! - a git push or fetch with a user token takes [`GIT_USER`] as the user name (said for installation tokens).
//!
//! What the pages do say: the App is given by itself the repositories it creates.

use std::time::Duration;

use vivarium_core::slug;

/// The client id of Vivarium's GitHub App. It is public. With none, GitHub cannot be used.
pub(crate) const CLIENT_ID: &str = "Iv23livyAsb9JX1cMVf6";

/// The name of the App in its addresses, as in `github.com/apps/<slug>`.
const APP_SLUG: &str = "vivarium-app";

/// The version of the REST API the answers are read as.
pub(crate) const API_VERSION: &str = "2026-03-10";

/// Where the Keychain holds a sign-in. It is not GitHub's own address, so that git, which keeps what it holds for `github.com` in
/// the same place, never takes a token of Vivarium for one of hers nor erases it.
pub(crate) const KEPT_AT: &str = "https://sign-in.vivarium.invalid";

/// Assumed, not verified: a git push or fetch with a user token takes this as the user name.
pub(crate) const GIT_USER: &str = "x-access-token";

/// Assumed, not verified: a name longer than this is refused, so the space's name is cut to it.
const NAME_LENGTH: usize = 100;

/// The name of the repository of a copy: the space's own name, in the letters GitHub keeps in a name.
pub(crate) fn repo_name(space: &str) -> String {
    let mut name: String = slug(space)
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric() || *ch == '-')
        .take(NAME_LENGTH - 4)
        .collect();
    name = name.trim_matches('-').to_owned();
    if name.is_empty() {
        "vivarium".to_owned()
    } else {
        name
    }
}

/// The addresses the engine talks to. Outside the tests they are GitHub's and nothing can change them.
#[derive(Clone, Debug)]
pub(crate) struct Sites {
    pub(crate) client_id: String,
    pub(crate) app_slug: String,
    /// The sign-in's pages and endpoints.
    pub(crate) web: String,
    pub(crate) api: String,
    /// What the address of a repository starts with.
    pub(crate) repos: String,
    pub(crate) https_only: bool,
    /// What GitHub counts as a second, in its waits and lives. A test makes it short.
    pub(crate) second: Duration,
}

impl Default for Sites {
    fn default() -> Self {
        Sites {
            client_id: CLIENT_ID.to_owned(),
            app_slug: APP_SLUG.to_owned(),
            web: "https://github.com".to_owned(),
            api: "https://api.github.com".to_owned(),
            repos: "https://github.com".to_owned(),
            https_only: true,
            second: Duration::from_secs(1),
        }
    }
}

/// What the checks' own GitHub counts as a second.
#[cfg(debug_assertions)]
const CHECKS_SECOND: Duration = Duration::from_millis(100);

#[cfg(debug_assertions)]
impl Sites {
    /// A GitHub of the checks, for a debug build: a server on this computer alone, whose repositories are folders of it. None
    /// for any other address, so that nothing sent to it leaves the computer.
    pub(crate) fn of_checks(address: &str, repos: &str) -> Option<Sites> {
        let port = address.strip_prefix("http://127.0.0.1:")?;
        let local = port.parse::<u16>().is_ok() && std::path::Path::new(repos).is_absolute();
        local.then(|| Sites {
            client_id: "checks".to_owned(),
            app_slug: "vivarium-checks".to_owned(),
            web: address.to_owned(),
            api: address.to_owned(),
            repos: repos.to_owned(),
            https_only: false,
            second: CHECKS_SECOND,
        })
    }
}

fn is_login(login: &str) -> bool {
    (1..=39).contains(&login.len())
        && !login.starts_with('-')
        && login
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
}

fn is_name(name: &str) -> bool {
    (1..=NAME_LENGTH).contains(&name.len())
        && !name.starts_with(['.', '-'])
        && name
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.'))
}

impl Sites {
    /// The page where she types the code.
    pub(crate) fn code_page(&self) -> String {
        format!("{}/login/device", self.web)
    }

    /// The page where she gives the App a repository.
    pub(crate) fn access_page(&self) -> String {
        format!("{}/apps/{}/installations/new", self.web, self.app_slug)
    }

    /// The address of the repository `name` of `owner`, when both are names GitHub could have.
    pub(crate) fn address(&self, owner: &str, name: &str) -> Option<String> {
        (is_login(owner) && is_name(name)).then(|| format!("{}/{owner}/{name}", self.repos))
    }

    /// The owner and the name an address of a repository says; none for any other address.
    pub(crate) fn repo_of<'a>(&self, address: &'a str) -> Option<(&'a str, &'a str)> {
        let rest = address.strip_prefix(&self.repos)?.strip_prefix('/')?;
        let (owner, name) = rest.split_once('/')?;
        (is_login(owner) && is_name(name)).then_some((owner, name))
    }

    pub(crate) fn is_login(login: &str) -> bool {
        is_login(login)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e128_only_an_address_of_a_repository_of_github_is_taken() {
        let sites = Sites::default();
        assert_eq!(
            sites.repo_of("https://github.com/nora/mareas"),
            Some(("nora", "mareas"))
        );
        for address in [
            "http://github.com/nora/mareas",
            "https://github.com.example/nora/mareas",
            "https://elsewhere.example/nora/mareas",
            "https://nora@github.com/nora/mareas",
            "https://github.com/nora",
            "https://github.com/nora/mareas/more",
            "https://github.com/nora/..",
            "https://github.com/../mareas",
            "https://github.com/nora/mareas?x=1",
        ] {
            assert_eq!(sites.repo_of(address), None, "{address}");
        }
        assert!(sites.https_only && sites.api == "https://api.github.com");
    }

    #[test]
    fn e116_the_checks_github_is_only_ever_on_this_computer() {
        assert!(Sites::of_checks("http://127.0.0.1:4010", "/tmp/repos").is_some());
        for (address, repos) in [
            ("https://github.com", "/tmp/repos"),
            ("http://127.0.0.1.example:4010", "/tmp/repos"),
            ("http://127.0.0.1:4010@example.com", "/tmp/repos"),
            ("http://localhost:4010", "/tmp/repos"),
            ("http://127.0.0.1:4010", "https://github.com"),
        ] {
            assert!(Sites::of_checks(address, repos).is_none(), "{address}");
        }
    }

    #[test]
    fn e116_the_repository_takes_the_space_s_name() {
        assert_eq!(repo_name("Mareas de Nora"), "mareas-de-nora");
        assert_eq!(repo_name("Año — Ría!"), "ano-ria");
        assert_eq!(repo_name("…"), "vivarium");
    }
}

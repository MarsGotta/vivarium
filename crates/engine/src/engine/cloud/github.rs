//! GitHub as the engine uses it: the sign-in she watches, the token kept in the Keychain and renewed one at a time, the repository of
//! the first copy and the copies there are to bring. The token is asked of the Keychain when it is needed and is told to nobody.

use std::sync::Mutex;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use ts_rs::{Config, TS};

use super::super::{Engine, EngineEvent, lock};
use super::connect::requested;
use super::round::Turn;
use super::{CloudConnect, CloudFound, CloudRefusal};
use crate::github::{self as api, Code, GithubError, Poll, Sites, Tokens};
use crate::store::cloud;
use crate::trouble_log::{Level, Line, note};

/// How many questions in a row may go unanswered before the sign-in says there is no connection.
const UNANSWERED: u32 = 3;
/// The longest wait between two questions, however often GitHub asks to slow down.
const LONGEST_WAIT: u64 = 120;
/// The waits, in seconds, before asking again whose a token just given is: GitHub may not know it yet.
const NEW_TOKEN_WAITS: [u64; 3] = [1, 2, 4];
/// Where the sign-in of GitHub is.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum GithubSignIn {
    /// GitHub cannot be used in this version of the app.
    Unavailable,
    /// Not asked for, or cancelled.
    #[default]
    Idle,
    /// She types `code` at `page`. `expiresAt` is in seconds since 1970.
    #[serde(rename_all = "camelCase")]
    Waiting {
        code: String,
        page: String,
        #[ts(type = "number")]
        expires_at: u64,
    },
    SignedIn {
        login: String,
    },
    /// «El código ha caducado».
    CodeExpired,
    /// «No se dio permiso».
    NoPermission,
    /// There is no connection.
    Offline,
    /// Anything else.
    Failed,
}

/// The pages of GitHub the app opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum GithubPage {
    /// Where the code is typed.
    Code,
    /// Where she gives the App a repository.
    Access,
    /// The repository of her copy.
    Copy,
}

/// The first copy at GitHub.
#[derive(Clone, Debug, Default, Deserialize, TS)]
pub struct GithubCreate {
    /// This device's name, as the others show it.
    pub device: String,
    /// «Sí, juntarlas».
    #[serde(default)]
    pub join: bool,
    /// «No, crear otra copia»: a repository with another name.
    #[serde(default)]
    pub another: bool,
}

/// A copy that can be brought to this device.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
pub struct GithubCopy {
    pub name: String,
    pub address: String,
    pub found: CloudFound,
}

/// The copies there are, or why they could not be asked.
#[derive(Clone, Debug, Serialize, TS)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum GithubCopies {
    Found { copies: Vec<GithubCopy> },
    Refused { why: CloudRefusal },
}

/// What the engine keeps of GitHub while it runs.
#[derive(Default)]
pub(super) struct Github {
    /// Held while a token is read or renewed: a refresh token is good for one use.
    renewing: Mutex<()>,
    held: Mutex<Held>,
}

#[derive(Default)]
struct Held {
    sites: Sites,
    state: GithubSignIn,
    /// Which sign-in is going on: what an older one finds out is dropped.
    run: u64,
    /// Dropped to stop the wait of the one going on.
    stop: Option<Sender<()>>,
    login: Option<String>,
    /// The token last read or renewed, so that one the Keychain did not take is not lost while the app is open.
    tokens: Option<(String, Tokens)>,
}

impl From<GithubError> for CloudRefusal {
    fn from(error: GithubError) -> Self {
        match error {
            GithubError::Offline => CloudRefusal::Offline,
            GithubError::SignIn => CloudRefusal::SignIn,
            GithubError::Forbidden | GithubError::Missing | GithubError::Unexpected => {
                CloudRefusal::Failed
            }
        }
    }
}

impl From<GithubError> for Turn {
    fn from(error: GithubError) -> Self {
        match error {
            GithubError::Offline => Turn::Offline,
            GithubError::SignIn => Turn::SignIn,
            GithubError::Forbidden | GithubError::Missing | GithubError::Unexpected => Turn::Failed,
        }
    }
}

impl Engine {
    pub(super) fn sites(&self) -> Sites {
        lock(&self.cloud.github.held).sites.clone()
    }

    /// Only a test says where GitHub is.
    #[cfg(test)]
    pub(crate) fn point_github_at(&self, sites: Sites) {
        lock(&self.cloud.github.held).sites = sites;
    }

    /// Points a debug build at the GitHub of its checks, on this computer alone. False when the address is another one.
    #[cfg(debug_assertions)]
    #[must_use]
    pub fn use_github_of_checks(&self, address: &str, repos: &str) -> bool {
        let sites = Sites::of_checks(address, repos);
        let taken = sites.is_some();
        if let Some(sites) = sites {
            lock(&self.cloud.github.held).sites = sites;
        }
        taken
    }

    /// Where the sign-in is, or that GitHub cannot be used.
    #[must_use]
    pub fn github_sign_in(&self) -> GithubSignIn {
        let held = lock(&self.cloud.github.held);
        if held.sites.client_id.is_empty() {
            GithubSignIn::Unavailable
        } else {
            held.state.clone()
        }
    }

    /// The address of one of the pages of GitHub; none while it cannot be used.
    #[must_use]
    pub fn github_page(&self, page: GithubPage) -> Option<String> {
        let sites = self.sites();
        if sites.client_id.is_empty() {
            return None;
        }
        match page {
            GithubPage::Code => Some(sites.code_page()),
            GithubPage::Access => Some(sites.access_page()),
            GithubPage::Copy => self.copy_page(&sites),
        }
    }

    /// The page of the repository her copy is, made anew from the owner and the name its address says, never the address itself.
    fn copy_page(&self, sites: &Sites) -> Option<String> {
        let root = self.root().ok()?;
        let settings = self.connected(&root).filter(|settings| settings.github)?;
        let (owner, name) = sites.repo_of(&settings.address)?;
        Some(format!("{}/{owner}/{name}", sites.web))
    }

    /// Asks GitHub for a code and waits for her answer in the background. One that was going on is dropped.
    #[must_use]
    pub fn start_github_sign_in(&self) -> GithubSignIn {
        let sites = self.sites();
        if sites.client_id.is_empty() {
            return GithubSignIn::Unavailable;
        }
        let run = self.new_run(None);
        let code = match api::ask_code(&sites) {
            Ok(code) => code,
            Err(error) => return self.sign_in_is(run, ended("code", error)),
        };
        let (stop, stopped) = mpsc::channel();
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        let lasts = sites.second * u32::try_from(code.expires_in).unwrap_or(0);
        let waiting = GithubSignIn::Waiting {
            code: code.user.clone(),
            page: sites.code_page(),
            expires_at: now.map_or(0, |now| (now + lasts).as_secs()),
        };
        {
            let mut held = lock(&self.cloud.github.held);
            if held.run != run {
                return held.state.clone();
            }
            held.stop = Some(stop);
        }
        let state = self.sign_in_is(run, waiting);
        let engine = self.clone();
        let spawned = thread::Builder::new()
            .name("vivarium-github".to_owned())
            .spawn(move || engine.wait_for_her(run, &sites, &code, &stopped));
        match spawned {
            Ok(_) => state,
            Err(_) => self.sign_in_is(run, GithubSignIn::Failed),
        }
    }

    /// Stops waiting. A token that arrives afterwards is not kept.
    #[must_use]
    pub fn cancel_github_sign_in(&self) -> GithubSignIn {
        let run = self.new_run(Some(GithubSignIn::Idle));
        self.sign_in_is(run, GithubSignIn::Idle)
    }

    fn new_run(&self, state: Option<GithubSignIn>) -> u64 {
        let mut held = lock(&self.cloud.github.held);
        held.run += 1;
        held.stop = None;
        if let Some(state) = state {
            held.state = state;
        }
        held.run
    }

    /// Tells the state of a sign-in, unless another has begun since.
    fn sign_in_is(&self, run: u64, state: GithubSignIn) -> GithubSignIn {
        {
            let mut held = lock(&self.cloud.github.held);
            if held.run != run {
                return held.state.clone();
            }
            held.state = state.clone();
        }
        let _ = self.events.send(EngineEvent::GithubSignIn(state.clone()));
        state
    }

    fn wait_for_her(&self, run: u64, sites: &Sites, code: &Code, stopped: &Receiver<()>) {
        let after = |seconds: u64| sites.second * u32::try_from(seconds).unwrap_or(u32::MAX);
        let deadline = Instant::now() + after(code.expires_in);
        let mut interval = code.interval;
        let mut unanswered = 0;
        let end = loop {
            if stopped.recv_timeout(after(interval)) != Err(RecvTimeoutError::Timeout) {
                return;
            }
            if Instant::now() >= deadline {
                break GithubSignIn::CodeExpired;
            }
            let asked = api::poll(sites, &code.device);
            unanswered = if asked.is_err() { unanswered + 1 } else { 0 };
            match heard(asked, unanswered) {
                Heard::Wait(given) => interval = given.map_or(interval, |g| slower(interval, g)),
                Heard::Granted(tokens) => return self.signed_in(run, sites, &tokens),
                Heard::End(state) => break state,
            }
        };
        self.sign_in_is(run, end);
    }

    fn signed_in(&self, run: u64, sites: &Sites, tokens: &Tokens) {
        let login = match whose(sites, tokens) {
            Ok(login) => login,
            Err(error) => {
                self.sign_in_is(run, ended("account", error));
                return;
            }
        };
        {
            let _one = lock(&self.cloud.github.renewing);
            if lock(&self.cloud.github.held).run != run {
                return;
            }
            if !self.keep_tokens(&login, tokens) {
                note(Level::Error, Line::new("github", "keychain"));
                self.sign_in_is(run, GithubSignIn::Failed);
                return;
            }
            lock(&self.cloud.github.held).login = Some(login.clone());
        }
        self.sign_in_is(run, GithubSignIn::SignedIn { login });
        self.cloud_come_back();
    }

    /// Whether the Keychain took it. The app's memory holds it either way.
    fn keep_tokens(&self, login: &str, tokens: &Tokens) -> bool {
        lock(&self.cloud.github.held).tokens = Some((login.to_owned(), tokens.clone()));
        self.keys().is_some_and(|keys| {
            // Some Keychain helpers keep the old one when there is one already.
            keys.forget(api::KEPT_AT, login);
            keys.keep(api::KEPT_AT, login, &tokens.line()).is_ok()
        })
    }

    fn kept_tokens(&self, login: &str) -> Option<Tokens> {
        let held = lock(&self.cloud.github.held).tokens.clone();
        if let Some((_, tokens)) = held.filter(|(of, _)| of == login) {
            return Some(tokens);
        }
        Tokens::from_line(&self.keys()?.key(api::KEPT_AT, login)?)
    }

    pub(super) fn forget_github(&self, login: &str) {
        let _one = lock(&self.cloud.github.renewing);
        {
            let mut held = lock(&self.cloud.github.held);
            held.tokens = None;
            held.login = None;
            held.state = GithubSignIn::Idle;
        }
        if let Some(keys) = self.keys() {
            keys.forget(api::KEPT_AT, login);
        }
    }

    /// The token of `login`, renewed when it is about to run out or when it is the one that was `refused`. Who asks while it is
    /// being renewed waits, and takes the new one.
    fn github_token(&self, login: &str, refused: Option<&str>) -> Result<String, GithubError> {
        let sites = self.sites();
        if sites.client_id.is_empty() {
            return Err(GithubError::SignIn);
        }
        let _one = lock(&self.cloud.github.renewing);
        let tokens = self.kept_tokens(login).ok_or(GithubError::SignIn)?;
        if !tokens.stale() && refused != Some(tokens.access.as_str()) {
            return Ok(tokens.access);
        }
        let renewed = api::refresh(&sites, &tokens)?;
        self.keep_tokens(login, &renewed);
        Ok(renewed.access)
    }

    /// Asks GitHub with the token, and once more with a new one when it is refused.
    pub(super) fn with_github<T>(
        &self,
        login: &str,
        ask: impl Fn(&Sites, &str) -> Result<T, GithubError>,
    ) -> Result<T, GithubError> {
        let sites = self.sites();
        let token = self.github_token(login, None)?;
        match ask(&sites, &token) {
            Err(GithubError::SignIn) => ask(&sites, &self.github_token(login, Some(&token))?),
            answer => answer,
        }
    }

    /// The account signed in, or the one the open space's copy is in.
    pub(super) fn github_login(&self) -> Option<String> {
        let held = lock(&self.cloud.github.held).login.clone();
        held.or_else(|| {
            let settings = self.connected(&self.root().ok()?)?;
            settings.user.filter(|_| settings.github)
        })
    }

    /// The copy at `address` with what gets into it: the token of the account, or the key she typed.
    pub(in crate::engine) fn copy_of(
        &self,
        address: &str,
        user: Option<&str>,
        github: bool,
    ) -> Result<cloud::Copy, GithubError> {
        if !github {
            return Ok(self.copy_with_kept_key(address, user));
        }
        let login = user.ok_or(GithubError::SignIn)?;
        // The token goes to a repository of GitHub and nowhere else.
        if self.sites().repo_of(address).is_none() {
            return Err(GithubError::Unexpected);
        }
        let token = self.github_token(login, None)?;
        Ok(with_token(address, login, token))
    }

    /// The same copy with a new token, after GitHub refused the one it has; none for a copy that is not at GitHub.
    pub(super) fn renewed(&self, copy: &cloud::Copy) -> Option<Result<cloud::Copy, GithubError>> {
        let login = copy.github.as_deref()?;
        let refused = copy.auth.as_ref().map(|auth| auth.key.as_str());
        let token = self.github_token(login, refused);
        Some(token.map(|token| with_token(&copy.address, login, token)))
    }

    /// The copy a request names.
    pub(super) fn copy_for(&self, request: &CloudConnect) -> Result<cloud::Copy, CloudRefusal> {
        if !request.github {
            return requested(request);
        }
        let address = request.address.trim();
        if self.sites().repo_of(address).is_none() {
            return Err(CloudRefusal::BadAddress);
        }
        let login = request.user.clone().or_else(|| self.github_login());
        Ok(self.copy_of(address, login.as_deref(), true)?)
    }
}

fn with_token(address: &str, login: &str, token: String) -> cloud::Copy {
    cloud::Copy {
        address: address.to_owned(),
        auth: Some(cloud::Auth {
            user: api::GIT_USER.to_owned(),
            key: token,
        }),
        github: Some(login.to_owned()),
    }
}

/// What one question about the code leads to.
enum Heard {
    /// Ask again; with something when GitHub asked to slow down.
    Wait(Option<Option<u64>>),
    Granted(Tokens),
    End(GithubSignIn),
}

fn heard(asked: Result<Poll, GithubError>, unanswered: u32) -> Heard {
    match asked {
        Ok(Poll::Pending) => Heard::Wait(None),
        Ok(Poll::SlowDown(given)) => Heard::Wait(Some(given)),
        Ok(Poll::Expired) => Heard::End(GithubSignIn::CodeExpired),
        Ok(Poll::Denied) => Heard::End(GithubSignIn::NoPermission),
        Ok(Poll::Granted(tokens)) => Heard::Granted(tokens),
        Err(GithubError::Offline) if unanswered < UNANSWERED => Heard::Wait(None),
        Err(error) => Heard::End(ended("permission", error)),
    }
}

/// The wait after GitHub asks to slow down: the one it gives, and never less than five seconds more.
fn slower(interval: u64, given: Option<u64>) -> u64 {
    given.unwrap_or(0).max(interval + 5).min(LONGEST_WAIT)
}

/// Whose a token just given is. Each time GitHub cannot say is put in the record.
fn whose(sites: &Sites, tokens: &Tokens) -> Result<String, GithubError> {
    for wait in NEW_TOKEN_WAITS {
        match api::login(sites, &tokens.access) {
            Ok(login) => return Ok(login),
            Err(error) => {
                let line = Line::new("github", "account");
                note(Level::Warn, line.code(&format!("{error:?}")));
            }
        }
        thread::sleep(sites.second * u32::try_from(wait).unwrap_or(1));
    }
    api::login(sites, &tokens.access)
}

/// How a sign-in ends when GitHub does not answer as it should, with the step it was at in the record.
fn ended(step: &'static str, error: GithubError) -> GithubSignIn {
    let line = Line::new("github", step).code(&format!("{error:?}"));
    note(Level::Error, line);
    match error {
        GithubError::Offline => GithubSignIn::Offline,
        _ => GithubSignIn::Failed,
    }
}

pub(super) fn declarations(cfg: &Config) -> Vec<String> {
    vec![
        GithubSignIn::decl(cfg),
        GithubPage::decl(cfg),
        GithubCreate::decl(cfg),
        GithubCopy::decl(cfg),
        GithubCopies::decl(cfg),
    ]
}

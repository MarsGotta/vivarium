//! GitHub as the engine uses it: the sign-in she watches, the token kept in the Keychain and renewed one at a time, the repository of
//! the first copy and the copies there are to bring. The token is asked of the Keychain when it is needed and is told to nobody.

use std::sync::Mutex;
use std::sync::mpsc::Sender;
use std::thread;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::base::trouble_log::{Level, Line, note};
use crate::cloud::github as api;
use crate::cloud::github::{GithubError, Poll, Sites, Tokens};
use crate::store::remote::Auth;

/// How many questions in a row may go unanswered before the sign-in says there is no connection.
pub(crate) const UNANSWERED: u32 = 3;

/// The longest wait between two questions, however often GitHub asks to slow down.
pub(crate) const LONGEST_WAIT: u64 = 120;

/// The waits, in seconds, before asking again whose a token just given is: GitHub may not know it yet.
pub(crate) const NEW_TOKEN_WAITS: [u64; 3] = [1, 2, 4];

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

/// What the engine keeps of GitHub while it runs.
#[derive(Default)]
pub(crate) struct Github {
    /// Held while a token is read or renewed: a refresh token is good for one use.
    pub(crate) renewing: Mutex<()>,
    pub(crate) held: Mutex<Held>,
}

#[derive(Default)]
pub(crate) struct Held {
    pub(crate) sites: Sites,
    pub(crate) state: GithubSignIn,
    /// Which sign-in is going on: what an older one finds out is dropped.
    pub(crate) run: u64,
    /// Dropped to stop the wait of the one going on.
    pub(crate) stop: Option<Sender<()>>,
    pub(crate) login: Option<String>,
    /// The token last read or renewed, so that one the Keychain did not take is not lost while the app is open.
    pub(crate) tokens: Option<(String, Tokens)>,
}

pub(crate) fn with_token(address: &str, login: &str, token: String) -> crate::store::remote::Copy {
    crate::store::remote::Copy {
        address: address.to_owned(),
        auth: Some(Auth {
            user: api::GIT_USER.to_owned(),
            key: token,
        }),
        github: Some(login.to_owned()),
    }
}

/// What one question about the code leads to.
pub(crate) enum Heard {
    /// Ask again; with something when GitHub asked to slow down.
    Wait(Option<Option<u64>>),
    Granted(Tokens),
    End(GithubSignIn),
}

pub(crate) fn heard(asked: Result<Poll, GithubError>, unanswered: u32) -> Heard {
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
pub(crate) fn slower(interval: u64, given: Option<u64>) -> u64 {
    given.unwrap_or(0).max(interval + 5).min(LONGEST_WAIT)
}

/// Whose a token just given is. Each time GitHub cannot say is put in the record.
pub(crate) fn whose(sites: &Sites, tokens: &Tokens) -> Result<String, GithubError> {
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
pub(crate) fn ended(step: &'static str, error: GithubError) -> GithubSignIn {
    let line = Line::new("github", step).code(&format!("{error:?}"));
    note(Level::Error, line);
    match error {
        GithubError::Offline => GithubSignIn::Offline,
        _ => GithubSignIn::Failed,
    }
}

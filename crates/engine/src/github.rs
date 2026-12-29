//! Talking to GitHub: the sign-in with a code (the device flow) and the few questions a copy needs. This is the engine's edge to the
//! network and writes nothing. What GitHub answers is untrusted: only the fields that are needed are read, and names and addresses
//! are checked before they are used. No error of this module carries a word of what was sent or received.

mod api;
mod device;
mod http;
mod sites;

pub(crate) use api::{Created, Repo, create_repo, holds_a_space, login, repo, repos};
pub(crate) use device::{Code, Poll, Tokens, ask_code, poll, refresh};
pub(crate) use sites::{GIT_USER, KEPT_AT, Sites, repo_name};

/// Why GitHub did not answer what was asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GithubError {
    /// It cannot be reached: there is no connection, it does not answer, or it is failing on its side.
    Offline,
    /// It does not take the token, or the refresh token no longer renews.
    SignIn,
    /// The app is not allowed to do that.
    Forbidden,
    /// There is nothing there, or nothing the app may see.
    Missing,
    /// It answered something that is not what it should be.
    Unexpected,
}

//! Another git, as this one reaches it: where it is, how to get in and why it could not be asked.

use crate::base::trouble_log::{Line, Why, variant};

/// The user and the key the author gave for her copy. It lives in memory and in the environment of the one git that needs it.
#[derive(Clone, Default, PartialEq, Eq)]
pub(crate) struct Auth {
    pub(crate) user: String,
    pub(crate) key: String,
}

impl std::fmt::Debug for Auth {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("Auth")
    }
}

/// Where the copy is and how to get in.
#[derive(Clone, Debug)]
pub(crate) struct Copy {
    pub(crate) address: String,
    pub(crate) auth: Option<Auth>,
    /// The account signed in at GitHub whose token `auth` carries; none for a copy she gave a key for.
    pub(crate) github: Option<String>,
}

impl Copy {
    /// The user the copy is remembered by: the account at GitHub, or the one she typed.
    pub(crate) fn user(&self) -> Option<String> {
        let typed = || self.auth.as_ref().map(|auth| auth.user.clone());
        self.github.clone().or_else(typed)
    }
}

/// Why the copy could not be asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RemoteError {
    /// It cannot be reached: there is no internet, or the server does not answer.
    Offline,
    /// It does not let her in with what she gave.
    SignIn,
    /// There is nothing at the address.
    Gone,
    /// It holds something this side has not seen: it is brought first. Nothing is forced.
    Behind,
    /// There is no room left.
    NoRoom,
    /// Anything else.
    Failed,
}

impl Why for RemoteError {
    fn why(&self, line: Line) -> Option<Line> {
        Some(line.code(&variant(self)))
    }
}

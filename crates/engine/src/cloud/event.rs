//! What the copy in the cloud tells the windows.

use crate::cloud::sign_in::GithubSignIn;

#[derive(Debug, Clone)]
pub enum CloudEvent {
    /// The state of the copy in the cloud changed.
    Changed,
    /// Where the sign-in of GitHub is.
    GithubSignIn(GithubSignIn),
    /// Another device's changes came, from the copy or from a phone, and were written: whose they are, and where in the space. It is
    /// not a change of another program's.
    Arrived { device: String, paths: Vec<String> },
}

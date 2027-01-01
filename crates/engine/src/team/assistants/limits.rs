//! How long each thing asked of a program is waited for.

use std::time::Duration;

/// The author's shell saying its `PATH`.
pub(super) const SHELL_TIMEOUT: Duration = Duration::from_secs(3);
/// What a program answers from what it has: its version, the session, its features.
pub(super) const STATUS_TIMEOUT: Duration = Duration::from_secs(10);
/// A sign in or out, which the author does in the browser.
pub(super) const LOGIN_TIMEOUT: Duration = Duration::from_secs(300);
/// A turn with no tool: it prints nothing until it ends, so there is no sign to wait on.
pub(super) const TURN_TIMEOUT: Duration = Duration::from_secs(600);

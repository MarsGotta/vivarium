//! The key of a copy lives in the Keychain and nowhere else. It is asked of git's own Keychain helper, which reads it on its standard
//! input: the key is never on a command line, in a file of the space or in a log.

use std::io::{self, Write};
use std::process::{Command, Stdio};
use std::sync::Arc;

use vivarium_engine::{CloudKeys, Engine};

/// Where keys are kept: the Keychain. A debug build pointed at the GitHub of its checks, by `VIVARIUM_DEBUG_GITHUB` and
/// `VIVARIUM_DEBUG_GITHUB_REPOS`, keeps them in memory, so that a check writes none, and tells the engine where that GitHub is.
pub(crate) fn keys(engine: &Engine) -> Arc<dyn CloudKeys> {
    #[cfg(debug_assertions)]
    if checks::github(engine) {
        return Arc::new(checks::Memory::default());
    }
    #[cfg(not(debug_assertions))]
    let _ = engine;
    Arc::new(Keychain)
}

#[cfg(debug_assertions)]
mod checks {
    use std::collections::BTreeMap;
    use std::io;
    use std::sync::{Mutex, PoisonError};

    use vivarium_engine::{CloudKeys, Engine};

    pub(super) fn github(engine: &Engine) -> bool {
        let told = |name| std::env::var(name).unwrap_or_default();
        engine.use_github_of_checks(
            &told("VIVARIUM_DEBUG_GITHUB"),
            &told("VIVARIUM_DEBUG_GITHUB_REPOS"),
        )
    }

    #[derive(Default)]
    pub(super) struct Memory(Mutex<BTreeMap<(String, String), String>>);

    impl Memory {
        fn kept(&self) -> std::sync::MutexGuard<'_, BTreeMap<(String, String), String>> {
            self.0.lock().unwrap_or_else(PoisonError::into_inner)
        }
    }

    impl CloudKeys for Memory {
        fn key(&self, address: &str, user: &str) -> Option<String> {
            self.kept()
                .get(&(address.to_owned(), user.to_owned()))
                .cloned()
        }

        fn keep(&self, address: &str, user: &str, key: &str) -> io::Result<()> {
            self.kept()
                .insert((address.to_owned(), user.to_owned()), key.to_owned());
            Ok(())
        }

        fn forget(&self, address: &str, user: &str) {
            self.kept().remove(&(address.to_owned(), user.to_owned()));
        }
    }
}

/// The Keychain, through `git credential-osxkeychain`.
pub(crate) struct Keychain;

/// The fields the helper knows a key by: its own path keeps it apart from the keys git saved.
fn fields(address: &str, user: &str) -> String {
    let (protocol, rest) = address.split_once("://").unwrap_or(("https", address));
    let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
    format!("protocol={protocol}\nhost={host}\npath=vivarium/{path}\nusername={user}\n")
}

fn helper(action: &str, input: &str) -> io::Result<String> {
    let mut child = Command::new("git")
        .args(["credential-osxkeychain", action])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(format!("{input}\n").as_bytes())?;
    }
    let out = child.wait_with_output()?;
    if !out.status.success() {
        return Err(io::Error::other("the Keychain did not take it"));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

impl CloudKeys for Keychain {
    fn key(&self, address: &str, user: &str) -> Option<String> {
        helper("get", &fields(address, user))
            .ok()?
            .lines()
            .find_map(|line| line.strip_prefix("password="))
            .map(str::to_owned)
    }

    fn keep(&self, address: &str, user: &str, key: &str) -> io::Result<()> {
        if key.contains(['\n', '\0']) || user.contains(['\n', '\0']) {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let input = format!("{}password={key}\n", fields(address, user));
        helper("store", &input).map(drop)
    }

    fn forget(&self, address: &str, user: &str) {
        if helper("erase", &fields(address, user)).is_err() {
            crate::record::gave_up("cloud", "key-not-forgotten");
        }
    }
}

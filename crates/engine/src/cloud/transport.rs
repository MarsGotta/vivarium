//! Talking to the copy: asking what it holds, bringing it and sending to it. Git is given no configuration of the computer's and no
//! credential helper but the one that hands it what the author typed for this copy, so it never reads a key she did not give.

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::io::{Read, Write as _};
use std::os::unix::process::CommandExt as _;
use std::path::Path;
use std::process::{Child, Command, Stdio};

use rustix::process::{Pid, Signal, kill_process_group};

use crate::store;
use crate::store::git::{Git, Writing};
use crate::store::remote::{Copy, RemoteError};

/// The commit the copy's branch is at, and whether it holds any other branch or tag.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Found {
    pub(crate) main: Option<String>,
    pub(crate) others: bool,
}

/// What the copy holds at its tip, read without bringing the files.
#[derive(Debug)]
pub(crate) struct Tip {
    pub(crate) commit: String,
    pub(crate) paths: Vec<String>,
    /// When its last version was made, in seconds since 1970.
    pub(crate) at: u32,
    /// The device that made it, when it says.
    pub(crate) device: Option<String>,
}

const HELPER: &str = "helper=!f() { test \"$1\" = get && printf 'username=%s\\npassword=%s\\n' \
     \"$VIVARIUM_CLOUD_USER\" \"$VIVARIUM_CLOUD_KEY\"; }; f";

/// What a space's own `.git/config` may say while git talks to the copy. A folder brought from elsewhere can carry anything there:
/// what rewrites addresses, names a program to run or says how to get in refuses the whole of it.
const CORE: [&str; 13] = [
    "repositoryformatversion",
    "filemode",
    "bare",
    "logallrefupdates",
    "ignorecase",
    "precomposeunicode",
    "symlinks",
    "autocrlf",
    "eol",
    "safecrlf",
    "quotepath",
    "untrackedcache",
    "excludesfile",
];
const SECTIONS: [&str; 6] = ["user", "branch", "color", "gc", "pull", "init"];
const EXTENSIONS: [&str; 3] = ["refstorage", "objectformat", "partialclone"];
const REMOTE_KEYS: [&str; 5] = ["url", "fetch", "pushurl", "promisor", "partialclonefilter"];
/// The names Vivarium gives a remote of its own, whose address must be the copy's.
const OWN_REMOTES: [&str; 2] = ["vivarium-cloud", "copy"];

/// The origin a key may be given to: the copy's own, over https. None for a folder.
fn origin(address: &str) -> Option<String> {
    let host = address.strip_prefix("https://")?.split('/').next()?;
    (!host.is_empty()).then(|| format!("https://{host}"))
}

/// What git is told before the subcommand, over whatever the repository says.
fn options(copy: &Copy) -> Vec<String> {
    let mut all: Vec<String> = [
        "credential.helper=",
        "core.askPass=",
        "core.sshCommand=false",
        "http.followRedirects=false",
        "http.lowSpeedLimit=1",
        "http.lowSpeedTime=60",
        "gc.auto=0",
        "maintenance.auto=false",
        "fetch.recurseSubmodules=false",
        "push.recurseSubmodules=no",
        "push.followTags=false",
        "push.gpgSign=false",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    if copy.auth.is_some()
        && let Some(origin) = origin(&copy.address)
    {
        all.push(format!("credential.{origin}.{HELPER}"));
    }
    all.into_iter()
        .flat_map(|option| ["-c".to_owned(), option])
        .collect()
}

/// Whether one setting of the repository may stand while git talks to `address`.
fn may_say(key: &str, value: &str, address: &str) -> bool {
    let Some((section, rest)) = key.split_once('.') else {
        return false;
    };
    match section {
        "core" => CORE.contains(&rest),
        "extensions" => EXTENSIONS.contains(&rest),
        "remote" => rest.rsplit_once('.').is_some_and(|(name, key)| {
            let own = OWN_REMOTES.contains(&name);
            let redirects = own && ((key == "url" && value != address) || key == "pushurl");
            name != address && REMOTE_KEYS.contains(&key) && !redirects
        }),
        section => SECTIONS.contains(&section),
    }
}

impl Git {
    /// Whether the repository's own settings leave the talk with the copy as Vivarium makes it.
    fn says_nothing_against(&self, address: &str) -> bool {
        let args = ["config", "--local", "--no-includes", "--list", "-z"];
        self.read(&args, &[]).is_some_and(|told| {
            told.split(|byte| *byte == 0)
                .filter(|entry| !entry.is_empty())
                .all(|entry| {
                    let entry = String::from_utf8_lossy(entry);
                    let (key, value) = entry.split_once('\n').unwrap_or((&entry, ""));
                    may_say(key, value, address)
                })
        })
    }

    /// Runs a git that talks to the copy. `args` start with the subcommand.
    pub(crate) fn talk(
        &self,
        copy: &Copy,
        args: &[&str],
        input: Option<&[u8]>,
    ) -> Result<Vec<u8>, RemoteError> {
        // The phone's talk is its own: it reads no setting of the repository, so none can turn it elsewhere.
        #[cfg(any(feature = "phone-git", test))]
        if self.on_phone() {
            return crate::store::phone_git::net::talk(self.root(), copy, args, input);
        }
        run(self.talking(copy, args)?, input)
    }

    /// As [`Git::talk`], telling `watch` how much of what it writes git says it has written, out of 100. When it answers that it is
    /// not wanted any more, the talk ends there and has failed. The phone's talk says nothing of how far it is.
    pub(crate) fn talk_watched(
        &self,
        copy: &Copy,
        args: &[&str],
        watch: &mut dyn FnMut(u32) -> bool,
    ) -> Result<(), RemoteError> {
        #[cfg(any(feature = "phone-git", test))]
        if self.on_phone() {
            return self.talk(copy, args, None).map(drop);
        }
        watched(self.talking(copy, args)?, watch)
    }

    /// The git that is to talk to the copy, closed to whatever is not hers.
    fn talking(&self, copy: &Copy, args: &[&str]) -> Result<Command, RemoteError> {
        if !self.says_nothing_against(&copy.address) {
            return Err(RemoteError::Failed);
        }
        let options = options(copy);
        let mut all: Vec<&str> = options.iter().map(String::as_str).collect();
        all.extend_from_slice(args);
        let mut command = self.command(&all, &[], Writing::default());
        closed_to_the_computer(&mut command, &copy.address);
        if let Some(auth) = &copy.auth {
            command
                .env("VIVARIUM_CLOUD_USER", &auth.user)
                .env("VIVARIUM_CLOUD_KEY", &auth.key);
        }
        pass_on_only(&mut command, std::env::vars_os().map(|(name, _)| name));
        #[cfg(debug_assertions)]
        trust_for_checks(&mut command);
        Ok(command)
    }
}

/// Leaves out the computer's own git settings and what would ask on the screen, and lets git use only the kind of address the copy
/// is at: the web, or the folder she chose.
fn closed_to_the_computer(command: &mut Command, address: &str) {
    let protocol = if origin(address).is_some() {
        "https"
    } else {
        "file"
    };
    command
        .env("GIT_ALLOW_PROTOCOL", protocol)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("LC_ALL", "C")
        .stderr(Stdio::piped());
}

/// What the git that talks is given of the app's own environment: where programs and folders are, and who she is. Nothing that
/// says how to talk: it could switch off the check of who is at the other end, print the key or send it elsewhere.
const PASSED_ON: [&str; 6] = ["PATH", "HOME", "TMPDIR", "USER", "LOGNAME", "DEVELOPER_DIR"];

/// Drops every inherited variable that is not passed on, keeping what Vivarium set itself. Called once all of that is set.
fn pass_on_only(command: &mut Command, inherited: impl Iterator<Item = OsString>) {
    let ours: BTreeSet<OsString> = command
        .get_envs()
        .filter(|(_, value)| value.is_some())
        .map(|(name, _)| name.to_owned())
        .collect();
    for name in inherited {
        if !ours.contains(&name) && !PASSED_ON.iter().any(|one| name == *one) {
            command.env_remove(name);
        }
    }
}

/// The journeys' own copy shows a certificate of its own. A build for the author does not hold this.
#[cfg(debug_assertions)]
fn trust_for_checks(command: &mut Command) {
    if let Some(certificate) = std::env::var_os("VIVARIUM_DEBUG_CLOUD_CA") {
        command.env("GIT_SSL_CAINFO", certificate);
    }
}

fn run(mut command: Command, input: Option<&[u8]>) -> Result<Vec<u8>, RemoteError> {
    let failed = |_| RemoteError::Failed;
    if input.is_some() {
        command.stdin(Stdio::piped());
    }
    let mut child = command.spawn().map_err(failed)?;
    let fed = match child.stdin.take().zip(input) {
        Some((mut stdin, bytes)) => stdin.write_all(bytes),
        None => Ok(()),
    };
    let done = child.wait_with_output().map_err(failed)?;
    // A git that refuses ends without reading all it is given: why it refused is what it says, not that it stopped reading.
    if !done.status.success() {
        return Err(told_apart(&String::from_utf8_lossy(&done.stderr)));
    }
    fed.map_err(failed)?;
    Ok(done.stdout)
}

/// The percentage a line of git's progress of writing says.
fn percent(line: &str) -> Option<u32> {
    let told = line.strip_prefix("Writing objects:")?;
    told.split('%').next()?.trim().parse().ok()
}

fn watched(mut command: Command, watch: &mut dyn FnMut(u32) -> bool) -> Result<(), RemoteError> {
    let failed = |_| RemoteError::Failed;
    // In a group of its own: what git starts to talk to the copy ends with it.
    command.stdout(Stdio::null()).process_group(0);
    let mut child = command.spawn().map_err(failed)?;
    let errors = child.stderr.take();
    let said = errors.and_then(|errors| listen(errors, watch));
    if said.is_none() {
        end(&child);
    }
    let finished = child.wait().map_err(failed)?;
    let said = said.ok_or(RemoteError::Failed)?;
    if finished.success() {
        Ok(())
    } else {
        Err(told_apart(&String::from_utf8_lossy(&said)))
    }
}

/// Everything git says until it ends, telling `watch` each percentage. None when it cannot be read any more or is not wanted.
fn listen(mut errors: impl Read, watch: &mut dyn FnMut(u32) -> bool) -> Option<Vec<u8>> {
    let (mut said, mut chunk) = (Vec::new(), [0_u8; 1024]);
    let mut from = 0;
    loop {
        let read = errors.read(&mut chunk).ok()?;
        if read == 0 {
            return Some(said);
        }
        said.extend_from_slice(&chunk[..read]);
        while let Some(end) = said[from..]
            .iter()
            .position(|byte| matches!(byte, b'\r' | b'\n'))
        {
            let done = percent(&String::from_utf8_lossy(&said[from..from + end]));
            if done.is_some_and(|done| !watch(done)) {
                return None;
            }
            from += end + 1;
        }
    }
}

/// Ends a git and what it started. It is asked to end and not cut off: it takes what it left half written out of the copy.
fn end(child: &Child) {
    let group = i32::try_from(child.id()).ok().and_then(Pid::from_raw);
    if let Some(group) = group {
        let _ = kill_process_group(group, Signal::TERM);
    }
}

/// Which refusal git's words are.
fn told_apart(said: &str) -> RemoteError {
    const WORDS: [(RemoteError, &[&str]); 5] = [
        (
            RemoteError::Behind,
            &[
                "non-fast-forward",
                "fetch first",
                "[rejected]",
                // Another device was writing at that very moment.
                "cannot lock ref",
            ],
        ),
        (
            RemoteError::SignIn,
            &[
                "Authentication failed",
                "could not read Username",
                "could not read Password",
                "returned error: 401",
                "returned error: 403",
            ],
        ),
        (
            RemoteError::Gone,
            &[
                "Repository not found",
                "does not appear to be a git repository",
                "returned error: 404",
                "' not found",
            ],
        ),
        (
            RemoteError::Offline,
            &[
                "Could not resolve host",
                "Failed to connect",
                "Couldn't connect",
                "Connection timed out",
                "Operation too slow",
                "Connection reset",
                "Network is unreachable",
            ],
        ),
        (
            RemoteError::NoRoom,
            &["No space left", "Disk quota exceeded"],
        ),
    ];
    WORDS
        .iter()
        .find(|(_, words)| words.iter().any(|word| said.contains(word)))
        .map_or(RemoteError::Failed, |(error, _)| *error)
}

/// What branches the copy has.
pub(crate) fn heads(git: &Git, copy: &Copy) -> Result<Found, RemoteError> {
    let told = git.talk(
        copy,
        &["ls-remote", "--heads", "--tags", &copy.address],
        None,
    )?;
    let mut found = Found::default();
    for line in String::from_utf8_lossy(&told).lines() {
        match line.split_once('\t') {
            Some((commit, super::BRANCH)) => found.main = Some(commit.to_owned()),
            Some(_) => found.others = true,
            None => {}
        }
    }
    Ok(found)
}

/// Looks at the copy from a repository of its own that is thrown away, so that asking leaves nothing anywhere.
pub(crate) fn probe(copy: &Copy, phone: bool) -> Result<(Found, Option<Tip>), RemoteError> {
    let folder = tempfile::tempdir().map_err(|_| RemoteError::Failed)?;
    if phone {
        store::use_phone_side(folder.path());
    }
    let git = Git::new(folder.path());
    git.init().map_err(|_| RemoteError::Failed)?;
    let git = Git::new(folder.path());
    let found = heads(&git, copy)?;
    let tip = match &found.main {
        Some(commit) => Some(tip(&git, copy, commit, folder.path())?),
        None => None,
    };
    Ok((found, tip))
}

fn tip(git: &Git, copy: &Copy, commit: &str, folder: &Path) -> Result<Tip, RemoteError> {
    let failed = || RemoteError::Failed;
    git.write(
        &["config", "remote.copy.url", &copy.address],
        &[],
        Writing::default(),
    )
    .ok_or_else(failed)?;
    let wanted = format!("+{}:{}", super::BRANCH, super::TRACKED);
    let args = [
        "fetch",
        "--quiet",
        "--no-tags",
        "--depth=1",
        "--filter=blob:none",
        "copy",
        &wanted,
    ];
    git.talk(copy, &args, None)?;
    let git = Git::new(folder);
    let paths = git
        .read(&["ls-tree", "-r", "-z", "--name-only", super::TRACKED], &[])
        .ok_or_else(failed)?;
    let format = "--format=%ct%x00%(trailers:key=Vivarium-Device,valueonly)";
    let told = git
        .read(&["log", "-1", format, super::TRACKED], &[])
        .ok_or_else(failed)?;
    let told = String::from_utf8_lossy(&told);
    let (at, device) = told.split_once('\0').ok_or_else(failed)?;
    Ok(Tip {
        commit: commit.to_owned(),
        paths: String::from_utf8_lossy(&paths)
            .split_terminator('\0')
            .map(str::to_owned)
            .collect(),
        at: at.parse().unwrap_or(0),
        device: device.lines().next().map(str::to_owned),
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::ffi::OsStr;
    use std::time::Duration;

    use super::*;
    use crate::store::remote::{Auth, Copy};

    type Test = Result<(), Box<dyn std::error::Error>>;

    fn key_for(host: &str) -> Result<String, Box<dyn std::error::Error>> {
        let copy = Copy {
            address: "https://copy.example/nora/space.git".to_owned(),
            auth: Some(Auth {
                user: "nora".to_owned(),
                key: "not-a-real-key".to_owned(),
            }),
            github: None,
        };
        let folder = tempfile::tempdir()?;
        let mut child = Command::new("git")
            .args(options(&copy))
            .args(["credential", "fill"])
            .current_dir(folder.path())
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_TERMINAL_PROMPT", "0")
            .env_remove("GIT_ASKPASS")
            .env_remove("SSH_ASKPASS")
            .env("VIVARIUM_CLOUD_USER", "nora")
            .env("VIVARIUM_CLOUD_KEY", "not-a-real-key")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let asked = format!("protocol=https\nhost={host}\n\n");
        child
            .stdin
            .take()
            .ok_or("no input")?
            .write_all(asked.as_bytes())?;
        Ok(String::from_utf8(child.wait_with_output()?.stdout)?)
    }

    #[test]
    fn e117_what_the_app_s_environment_says_about_how_to_talk_does_not_reach_git() {
        let mut command = Command::new("git");
        command.env("GIT_DIR", "/space/.git");
        let inherited = ["GIT_SSL_NO_VERIFY", "https_proxy", "PATH", "GIT_DIR"];
        pass_on_only(&mut command, inherited.into_iter().map(OsString::from));
        let told: BTreeMap<_, _> = command.get_envs().collect();
        assert_eq!(told.get(OsStr::new("GIT_SSL_NO_VERIFY")), Some(&None));
        assert_eq!(told.get(OsStr::new("https_proxy")), Some(&None));
        assert_eq!(told.get(OsStr::new("PATH")), None, "passed on as it is");
        assert!(
            told[OsStr::new("GIT_DIR")].is_some(),
            "Vivarium's own stays"
        );
    }

    #[test]
    fn e122_two_devices_writing_at_once_is_being_behind_and_no_failure() {
        let said = "remote: error: cannot lock ref 'refs/heads/main': is at 1 but expected 2\n ! [remote rejected] main -> main (failed to update ref)";
        assert_eq!(told_apart(said), RemoteError::Behind);
    }

    /// A program that stands for git, run in `folder`.
    fn as_git(folder: &Path, script: &str) -> Command {
        let mut command = Command::new("sh");
        command.args(["-c", script]).current_dir(folder);
        command.stdout(Stdio::piped()).stderr(Stdio::piped());
        command
    }

    #[test]
    fn a_git_that_refuses_without_reading_what_it_is_given_is_known_by_its_words() -> Test {
        let folder = tempfile::tempdir()?;
        let script = "echo 'fatal: Authentication failed' >&2; exit 128";
        let given = vec![b'a'; 1 << 20];
        let told = run(as_git(folder.path(), script), Some(&given));
        assert_eq!(told, Err(RemoteError::SignIn));
        Ok(())
    }

    /// E131. What git starts to talk to the copy would go on by itself.
    #[test]
    fn e131_a_talk_that_is_not_wanted_any_more_ends_with_all_it_started() -> Test {
        let folder = tempfile::tempdir()?;
        let script = "echo $$ > group; sleep 60 & printf 'Writing objects: 10%%\\r' >&2; wait";
        let mut heard = Vec::new();
        let told = watched(as_git(folder.path(), script), &mut |done| {
            heard.push(done);
            false
        });
        assert_eq!((told, heard), (Err(RemoteError::Failed), vec![10]));
        let group = std::fs::read_to_string(folder.path().join("group"))?;
        let group = Pid::from_raw(group.trim().parse()?).ok_or("no group")?;
        let gone = (0..500).any(|_| {
            std::thread::sleep(Duration::from_millis(10));
            rustix::process::test_kill_process_group(group).is_err()
        });
        assert!(gone, "something it started goes on");
        Ok(())
    }

    #[test]
    fn e117_the_key_is_given_only_to_the_copy_s_own_host_and_no_redirect_is_followed() -> Test {
        assert!(key_for("copy.example")?.contains("password=not-a-real-key"));
        assert!(!key_for("elsewhere.example")?.contains("not-a-real-key"));
        let copy = Copy {
            address: "https://copy.example/x.git".to_owned(),
            auth: None,
            github: None,
        };
        assert!(options(&copy).contains(&"http.followRedirects=false".to_owned()));
        Ok(())
    }

    #[test]
    fn e117_a_setting_that_would_turn_the_talk_elsewhere_refuses_it() {
        let address = "https://copy.example/x.git";
        for key in [
            "url.https://elsewhere.example/.insteadof",
            "http.proxy",
            "credential.helper",
            "core.askpass",
            "core.sshcommand",
            "core.hookspath",
            "core.fsmonitor",
            "include.path",
            "remote.origin.uploadpack",
            "remote.origin.receivepack",
            "remote.vivarium-cloud.url",
            "remote.https://copy.example/x.git.url",
        ] {
            assert!(!may_say(key, "x", address), "{key}");
        }
        for key in [
            "core.bare",
            "remote.origin.url",
            "branch.main.remote",
            "user.name",
        ] {
            assert!(may_say(key, "x", address), "{key}");
        }
    }
}

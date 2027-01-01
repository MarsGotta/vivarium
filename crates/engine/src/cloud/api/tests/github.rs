//! GitHub against a fake of it on 127.0.0.1. Nothing here reaches GitHub, the Keychain or the network.

mod fake;

use std::process::Command;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use fake::{Fake, SECOND};

use super::*;
use crate::base::locks;
use crate::cloud::api::{GithubCopies, GithubCopy};
use crate::cloud::event::CloudEvent;
use crate::cloud::github::{Sites, Tokens};
use crate::cloud::payload::{CloudOutcome, CloudRefusal, CloudState};
use crate::cloud::sign_in::{GithubCreate, GithubPage, GithubSignIn};
use crate::engine::{Engine, EngineEvent};

/// Puts a file that is no space in a repository of the fake.
fn with_code(folder: &Path) -> Test {
    let seed = tempfile::tempdir()?;
    write(seed.path(), "code.txt", "x")?;
    let init: &[&str] = &["init", "--quiet", "-b", "main", "."];
    let commit = [
        "-c",
        "user.name=t",
        "-c",
        "user.email=t@t",
        "commit",
        "-qm",
        "x",
    ];
    for args in [init, &["add", "code.txt"], &commit] {
        git(seed.path(), args)?;
    }
    git(
        seed.path(),
        &["push", "-q", &folder.to_string_lossy(), "main"],
    )?;
    Ok(())
}

/// A device with a space, its Keychain of the tests and the fake GitHub.
struct Signing {
    fake: Fake,
    device: Device,
    keys: Arc<Keys>,
}

impl Signing {
    fn new() -> Made<Self> {
        let fake = Fake::new()?;
        let device = Device::with_a_space("Mac")?;
        let keys = Arc::new(Keys::default());
        device.engine.hand_services(keeping(keys.clone()));
        device.engine.point_github_at(fake.sites());
        Ok(Signing { fake, device, keys })
    }

    fn engine(&self) -> &Engine {
        &self.device.engine
    }

    /// Waits for the sign-in to stop waiting.
    fn ends(&self) -> GithubSignIn {
        let until = Instant::now() + Duration::from_secs(20);
        loop {
            match self.engine().github_sign_in() {
                GithubSignIn::Waiting { .. } if Instant::now() < until => {
                    thread::sleep(Duration::from_millis(5));
                }
                state => return state,
            }
        }
    }

    fn sign_in(&self) -> Test {
        self.fake.state().polls.push_back("granted");
        let asked = self.engine().start_github_sign_in();
        assert!(matches!(asked, GithubSignIn::Waiting { .. }), "{asked:?}");
        let state = self.ends();
        let login = "nora".to_owned();
        assert_eq!(state, GithubSignIn::SignedIn { login });
        Ok(())
    }

    fn create(&self, join: bool, another: bool) -> Made<CloudOutcome> {
        let request = GithubCreate {
            device: "Mac".to_owned(),
            join,
            another,
        };
        Ok(self.engine().create_github_copy(&request)?)
    }

    fn connected(&self) -> Test {
        self.sign_in()?;
        let made = self.create(false, false)?;
        assert!(matches!(made, CloudOutcome::Done { .. }), "{made:?}");
        self.device.catch_up();
        assert_eq!(self.device.state(), CloudState::UpToDate);
        Ok(())
    }

    /// Every answer and event the interface would be given.
    fn everything_told(&self) -> Made<String> {
        let mut said = format!("{:?}", self.device.status());
        said += &serde_json::to_string(&self.engine().github_sign_in())?;
        said += &serde_json::to_string(&self.engine().github_copies())?;
        said += &serde_json::to_string(&self.create(false, false)?)?;
        for event in self.device.events.try_iter() {
            if let EngineEvent::Cloud(CloudEvent::GithubSignIn(state)) = event {
                said += &format!("{state:?}");
            }
        }
        Ok(said)
    }

    fn holds_no_token_on_disk(&self, app: &Path) -> Test {
        for folder in [self.device.root.as_path(), app, self.fake.folder.path()] {
            assert!(!holds_a_token(&everything(folder)?), "{}", folder.display());
        }
        Ok(())
    }

    fn offered(&self) -> Made<Vec<GithubCopy>> {
        match self.engine().github_copies() {
            GithubCopies::Found { copies } => Ok(copies),
            other => Err(format!("{other:?}").into()),
        }
    }

    fn kept(&self) -> Option<String> {
        self.keys.key("https://sign-in.vivarium.invalid", "nora")
    }
}

fn refused(outcome: CloudOutcome) -> Made<CloudRefusal> {
    match outcome {
        CloudOutcome::Refused { why } => Ok(why),
        other => Err(format!("not refused: {other:?}").into()),
    }
}

#[test]
fn e116_with_no_client_id_github_cannot_be_used_and_nothing_else_changes() -> Test {
    let mac = Device::with_a_space("Mac")?;
    mac.engine.point_github_at(Sites {
        client_id: String::new(),
        ..Sites::default()
    });
    assert_eq!(mac.engine.github_sign_in(), GithubSignIn::Unavailable);
    assert_eq!(mac.engine.start_github_sign_in(), GithubSignIn::Unavailable);
    assert_eq!(mac.engine.github_page(GithubPage::Code), None);
    let remote = Remote::new()?;
    mac.connect(&remote)?;
    assert_eq!(mac.state(), CloudState::UpToDate);
    assert!(!mac.status().github);
    Ok(())
}

#[test]
fn e116_she_confirms_the_code_and_a_private_copy_is_made_and_filled() -> Test {
    let nora = Signing::new()?;
    nora.fake
        .state()
        .polls
        .extend(["authorization_pending", "granted"]);
    let asked = nora.engine().start_github_sign_in();
    let GithubSignIn::Waiting {
        code,
        page,
        expires_at,
    } = asked
    else {
        return Err(format!("{asked:?}").into());
    };
    assert_eq!(code, "WXYZ-1234");
    assert_eq!(page, format!("{}/login/device", nora.fake.address));
    assert_eq!(nora.engine().github_page(GithubPage::Code), Some(page));
    assert!(expires_at > 0);
    assert_eq!(
        nora.ends(),
        GithubSignIn::SignedIn {
            login: "nora".to_owned()
        }
    );
    let made = nora.create(false, false)?;
    assert!(matches!(made, CloudOutcome::Done { .. }), "{made:?}");
    nora.device.catch_up();
    let status = nora.device.status();
    assert_eq!(status.state, CloudState::UpToDate);
    assert!(status.github);
    assert_eq!(status.user.as_deref(), Some("nora"));
    let repos = nora.fake.state().repos.clone();
    assert_eq!(repos.len(), 1);
    assert!(repos[0].private && repos[0].name == "space");
    let files = git(
        &nora.fake.folder_of("space"),
        &["ls-tree", "-r", "--name-only", "main"],
    )?;
    assert!(files.contains(PART));
    let told: Vec<EngineEvent> = nora.device.events.try_iter().collect();
    assert!(told.iter().any(|event| matches!(
        event,
        EngineEvent::Cloud(CloudEvent::GithubSignIn(GithubSignIn::SignedIn { .. }))
    )));
    Ok(())
}

#[test]
fn e116_it_waits_as_github_says_and_longer_when_told_to_slow_down() -> Test {
    let nora = Signing::new()?;
    nora.fake
        .state()
        .polls
        .extend(["authorization_pending", "slow_down", "granted"]);
    let began = Instant::now();
    let _ = nora.engine().start_github_sign_in();
    assert!(matches!(nora.ends(), GithubSignIn::SignedIn { .. }));
    let state = nora.fake.state();
    let polls: Vec<Instant> = state
        .asked
        .iter()
        .filter(|one| one.line == "POST /login/oauth/access_token")
        .map(|one| one.at)
        .collect();
    assert_eq!(polls.len(), 3);
    assert!(polls[0] - began >= SECOND * 5);
    assert!(polls[1] - polls[0] >= SECOND * 5);
    assert!(
        polls[2] - polls[1] >= SECOND * 12,
        "{:?}",
        polls[2] - polls[1]
    );
    Ok(())
}

#[test]
fn e118_a_code_that_expired_or_a_permission_denied_is_said_and_nothing_goes_up() -> Test {
    for (answer, said) in [
        ("expired_token", GithubSignIn::CodeExpired),
        ("access_denied", GithubSignIn::NoPermission),
    ] {
        let nora = Signing::new()?;
        nora.fake.state().polls.push_back(answer);
        let _ = nora.engine().start_github_sign_in();
        assert_eq!(nora.ends(), said);
        assert_eq!(refused(nora.create(false, false)?)?, CloudRefusal::SignIn);
        assert_eq!(nora.fake.count("POST /user/repos"), 0);
        assert_eq!(nora.kept(), None);
        // She can ask again.
        nora.sign_in()?;
    }
    Ok(())
}

#[test]
fn e118_a_code_nobody_answers_expires_by_itself() -> Test {
    let nora = Signing::new()?;
    nora.fake.state().code_lasts = 12;
    let _ = nora.engine().start_github_sign_in();
    assert_eq!(nora.ends(), GithubSignIn::CodeExpired);
    Ok(())
}

#[test]
fn e118_a_cancelled_sign_in_stops_asking_and_keeps_nothing() -> Test {
    let nora = Signing::new()?;
    let _ = nora.engine().start_github_sign_in();
    assert_eq!(nora.engine().cancel_github_sign_in(), GithubSignIn::Idle);
    nora.fake.state().polls.push_back("granted");
    thread::sleep(SECOND * 20);
    assert_eq!(nora.fake.count("POST /login/oauth/access_token"), 0);
    assert_eq!(nora.engine().github_sign_in(), GithubSignIn::Idle);
    assert_eq!(nora.kept(), None);
    Ok(())
}

#[test]
fn e118_with_no_connection_it_says_so_and_a_moment_without_one_is_waited_out() -> Test {
    let nora = Signing::new()?;
    let closed = std::net::TcpListener::bind("127.0.0.1:0")?.local_addr()?;
    let mut sites = nora.fake.sites();
    sites.web = format!("http://{closed}");
    nora.engine().point_github_at(sites);
    assert_eq!(nora.engine().start_github_sign_in(), GithubSignIn::Offline);

    nora.engine().point_github_at(nora.fake.sites());
    nora.fake.state().polls.extend(["drop", "drop", "granted"]);
    let _ = nora.engine().start_github_sign_in();
    assert!(matches!(nora.ends(), GithubSignIn::SignedIn { .. }));

    nora.fake
        .state()
        .polls
        .extend(["drop", "drop", "drop", "granted"]);
    let _ = nora.engine().start_github_sign_in();
    assert_eq!(nora.ends(), GithubSignIn::Offline);
    Ok(())
}

#[test]
fn e130_a_token_about_to_run_out_is_renewed_and_two_who_ask_at_once_renew_it_once() -> Test {
    let nora = Signing::new()?;
    nora.fake.state().lasts = 1;
    nora.sign_in()?;
    let first = nora.kept();
    let copy = nora.fake.folder_of("space");
    let address = copy.to_string_lossy().into_owned();
    let asking: Vec<_> = (0..2)
        .map(|_| {
            let (engine, address) = (nora.engine().clone(), address.clone());
            thread::spawn(move || engine.copy_of(&address, Some("nora"), true))
        })
        .collect();
    let mut keys = Vec::new();
    for one in asking {
        let copy = one.join().map_err(|_| "a thread failed")?;
        let copy = copy.map_err(|error| format!("{error:?}"))?;
        keys.push(copy.auth.ok_or("no token")?.key);
    }
    assert_eq!(keys, ["ghu_access_2", "ghu_access_2"]);
    assert_eq!(nora.fake.renewals(), 1);
    assert_ne!(nora.kept(), first);
    Ok(())
}

#[test]
fn e116_a_token_is_taken_whatever_its_length() {
    // GitHub made some of them longer than 500 letters in 2026, with dots, and says to take no length for granted.
    let long = format!("ghu_{}.{}", "a".repeat(900), "b-_".repeat(400));
    let line = format!("v1 {long} {long} 1800000000 1900000000");
    let kept = Tokens::from_line(&line);
    assert_eq!(kept.map(|tokens| tokens.line()), Some(line));
    assert!(Tokens::from_line("v1 ghu_año ghr_1 1800000000 1900000000").is_none());
}

#[test]
fn e116_a_token_github_does_not_know_yet_is_asked_about_again() -> Test {
    let nora = Signing::new()?;
    nora.fake.state().refuse = 2;
    nora.sign_in()?;
    assert_eq!(nora.fake.count("GET /user"), 3);
    assert_eq!(nora.fake.renewals(), 0);
    Ok(())
}

#[test]
fn e118_a_token_github_never_knows_ends_the_sign_in_and_is_not_kept() -> Test {
    let nora = Signing::new()?;
    nora.fake.state().refuse = 20;
    nora.fake.state().polls.push_back("granted");
    let asked = nora.engine().start_github_sign_in();
    assert!(matches!(asked, GithubSignIn::Waiting { .. }), "{asked:?}");
    assert_eq!(nora.ends(), GithubSignIn::Failed);
    assert_eq!(nora.fake.count("GET /user"), 4);
    assert_eq!(nora.kept(), None);
    Ok(())
}

#[test]
fn e130_a_token_github_refuses_is_renewed_once() -> Test {
    let nora = Signing::new()?;
    nora.sign_in()?;
    nora.fake.state().refuse = 1;
    let made = nora.create(false, false)?;
    assert!(matches!(made, CloudOutcome::Done { .. }), "{made:?}");
    assert_eq!(nora.fake.renewals(), 1);
    Ok(())
}

#[test]
fn e130_a_copy_that_refuses_a_version_s_token_gets_a_new_one_and_the_version_goes() -> Test {
    let nora = Signing::new()?;
    nora.connected()?;
    let hooks = nora.fake.folder_of("space").join("hooks");
    let once = hooks.join("refuse-once");
    fs::write(&once, "")?;
    let hook = hooks.join("pre-receive");
    fs::write(
        &hook,
        format!(
            "#!/bin/sh\nif [ -e '{0}' ]; then rm '{0}'; echo 'Authentication failed' >&2; exit 1; fi\n",
            once.display()
        ),
    )?;
    Command::new("chmod").arg("+x").arg(&hook).status()?;
    nora.device
        .change(PART, "The tide came in.", "The tide went out.")?;
    nora.device.catch_up();
    assert_eq!(nora.device.state(), CloudState::UpToDate);
    assert_eq!(nora.fake.renewals(), 1);
    Ok(())
}

#[test]
fn e130_when_the_token_cannot_be_renewed_she_has_to_sign_in_again() -> Test {
    let nora = Signing::new()?;
    nora.fake.state().lasts = 1;
    nora.sign_in()?;
    // The first renewal goes well; the next one is refused.
    let made = nora.create(false, false)?;
    assert!(matches!(made, CloudOutcome::Done { .. }), "{made:?}");
    nora.device.catch_up();
    nora.fake.state().refuse_renewal = true;
    nora.fake.state().lasts = 1;
    nora.sign_in()?;
    nora.device
        .change(PART, "The tide came in.", "The tide went out.")?;
    nora.device.catch_up();
    assert_eq!(nora.device.state(), CloudState::SignIn);
    let written = nora.device.read(PART)?;
    assert!(written.contains("The tide went out."));

    nora.fake.state().refuse_renewal = false;
    nora.sign_in()?;
    nora.device.catch_up();
    assert_eq!(nora.device.state(), CloudState::UpToDate);
    Ok(())
}

#[test]
fn e116_a_repository_of_hers_that_holds_a_copy_is_asked_about() -> Test {
    let nora = Signing::new()?;
    nora.connected()?;
    let other = Signing {
        device: Device::with_a_space("iPad")?,
        keys: Arc::new(Keys::default()),
        fake: nora.fake,
    };
    other.engine().hand_services(keeping(other.keys.clone()));
    other.engine().point_github_at(other.fake.sites());
    other.sign_in()?;
    let why = refused(other.create(false, false)?)?;
    assert!(matches!(why, CloudRefusal::AlreadyACopy { .. }), "{why:?}");
    another_copy_and_then_joined(&other)
}

fn another_copy_and_then_joined(other: &Signing) -> Test {
    // «No, crear otra copia».
    let made = other.create(false, true)?;
    assert!(matches!(made, CloudOutcome::Done { .. }), "{made:?}");
    let names: Vec<String> = other
        .fake
        .state()
        .repos
        .iter()
        .map(|one| one.name.clone())
        .collect();
    assert_eq!(names, ["space", "space-2"]);
    // «Sí, juntarlas», from a space that is still not connected.
    other.engine().disconnect_cloud()?;
    other.sign_in()?;
    let joined = other.create(true, false)?;
    assert!(matches!(joined, CloudOutcome::Done { .. }), "{joined:?}");
    Ok(())
}

#[test]
fn e117_a_repository_of_that_name_with_other_things_or_public_is_not_touched() -> Test {
    for private in [true, false] {
        let nora = Signing::new()?;
        let folder = nora.fake.holds("space", private, true)?;
        with_code(&folder)?;
        let before = git(&folder, &["rev-parse", "main"])?;
        nora.sign_in()?;
        assert_eq!(refused(nora.create(false, false)?)?, CloudRefusal::NotEmpty);
        assert_eq!(git(&folder, &["rev-parse", "main"])?, before);
    }
    Ok(())
}

#[test]
fn e116_an_empty_private_repository_of_hers_is_taken() -> Test {
    let nora = Signing::new()?;
    nora.fake.holds("space", true, true)?;
    nora.connected()?;
    assert_eq!(nora.fake.state().repos.len(), 1);
    Ok(())
}

#[test]
fn e130_with_no_access_to_the_repository_the_page_that_gives_it_is_told() -> Test {
    let nora = Signing::new()?;
    nora.sign_in()?;
    let page = format!("{}/apps/vivarium-test/installations/new", nora.fake.address);
    let no_access = |taken: Option<&str>| CloudRefusal::NoAccess {
        page: page.clone(),
        taken: taken.map(str::to_owned),
    };
    let opened = nora.engine().github_page(GithubPage::Access);
    assert_eq!(opened.as_ref(), Some(&page));
    nora.fake.state().forbid_creation = true;
    assert_eq!(refused(nora.create(false, false)?)?, no_access(None));
    nora.fake.state().forbid_creation = false;
    nora.fake.holds("space", true, false)?;
    assert_eq!(
        refused(nora.create(false, false)?)?,
        no_access(Some("space"))
    );
    Ok(())
}

/// A device with no space yet, which knows the same GitHub.
fn new_device(fake: Fake) -> Made<Signing> {
    let folder = tempfile::tempdir()?;
    let (engine, events) = engine("Mac")?;
    let keys = Arc::new(Keys::default());
    engine.hand_services(keeping(keys.clone()));
    engine.point_github_at(fake.sites());
    let root = fs::canonicalize(folder.path())?.join("Space");
    let device = Device {
        engine,
        root,
        name: "iPad",
        events,
        _folder: folder,
    };
    Ok(Signing { fake, device, keys })
}

/// Repositories that are not to be offered: no space, public, not given to the App, and one that lies about its address.
fn holds_others(fake: &Fake) -> Test {
    fake.holds("notes", true, true)?;
    fake.holds("public", false, true)?;
    fake.holds("not-given", true, false)?;
    fake.holds("lying", true, true)?;
    if let Some(held) = fake.state().repos.last_mut() {
        held.says = Some("https://elsewhere.example/nora/lying".to_owned());
    }
    Ok(())
}

#[test]
fn e128_only_the_private_repositories_that_hold_a_space_are_offered_and_one_is_brought() -> Test {
    let nora = Signing::new()?;
    nora.connected()?;
    holds_others(&nora.fake)?;
    let phone = new_device(nora.fake)?;
    phone.sign_in()?;
    let copies = phone.offered()?;
    let names: Vec<&str> = copies.iter().map(|copy| copy.name.as_str()).collect();
    assert_eq!(names, ["space"]);
    assert_eq!(copies[0].found.trees, 1);
    brought_and_up_to_date(&phone, &copies[0].address)
}

fn brought_and_up_to_date(phone: &Signing, address: &str) -> Test {
    let mut asked = request(address, "iPad");
    asked.github = true;
    asked.folder = Some(phone.device.root.to_string_lossy().into_owned());
    let brought = phone.engine().bring_cloud_space(&asked);
    assert!(matches!(brought, CloudOutcome::Done { .. }), "{brought:?}");
    assert_eq!(phone.device.read(PART)?, BEFORE);
    phone.device.catch_up();
    assert_eq!(phone.device.state(), CloudState::UpToDate);
    assert!(phone.device.status().github);
    Ok(())
}

#[test]
fn e128_an_answer_that_is_not_what_it_should_be_is_not_obeyed() -> Test {
    let nora = Signing::new()?;
    nora.fake.state().code_page = Some("https://elsewhere.example/device".to_owned());
    assert_eq!(nora.engine().start_github_sign_in(), GithubSignIn::Failed);
    nora.fake.state().code_page = None;
    nora.sign_in()?;
    let redirect = format!(
        "HTTP/1.1 302 X\r\nLocation: {}/elsewhere\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        nora.fake.address
    );
    let huge = format!(
        "HTTP/1.1 201 X\r\nContent-Length: 3000000\r\nConnection: close\r\n\r\n{}",
        "x".repeat(3_000_000)
    );
    let nonsense =
        "HTTP/1.1 201 X\r\nContent-Length: 4\r\nConnection: close\r\n\r\nnope".to_owned();
    for answer in [redirect, huge, nonsense] {
        nora.fake.state().raw = Some(answer);
        assert_eq!(refused(nora.create(false, false)?)?, CloudRefusal::Failed);
    }
    assert_eq!(nora.fake.count("GET /elsewhere"), 0);
    assert_eq!(nora.device.state(), CloudState::NotConnected);
    Ok(())
}

#[test]
fn e131_disconnecting_lets_go_of_the_sign_in() -> Test {
    let nora = Signing::new()?;
    nora.connected()?;
    assert!(nora.kept().is_some());
    nora.engine().disconnect_cloud()?;
    assert_eq!(nora.kept(), None);
    assert_eq!(refused(nora.create(false, false)?)?, CloudRefusal::SignIn);
    Ok(())
}

/// Every file under a folder, and every version a repository under it holds, as one run of bytes each.
fn everything(folder: &Path) -> Made<Vec<u8>> {
    let mut all = Vec::new();
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            all.extend(everything(&entry.path())?);
        } else if entry.file_type()?.is_file() {
            all.extend(entry.file_name().as_encoded_bytes());
            all.extend(fs::read(entry.path())?);
        }
    }
    Ok(all)
}

fn holds_a_token(bytes: &[u8]) -> bool {
    let text = String::from_utf8_lossy(bytes);
    ["ghu_", "ghr_", "device-secret"]
        .iter()
        .any(|secret| text.contains(secret))
}

#[test]
fn e117_a_token_shows_in_no_file_event_answer_address_or_hook() -> Test {
    let nora = Signing::new()?;
    let app = tempfile::tempdir()?;
    locks::lock(&nora.engine().state).library.settings = Some(app.path().join("settings.json"));
    let hooks = nora.device.root.join(".git/hooks");
    fs::create_dir_all(&hooks)?;
    let spied = app.path().join("hook-saw");
    let hook = hooks.join("pre-push");
    fs::write(&hook, format!("#!/bin/sh\nenv > '{}'\n", spied.display()))?;
    Command::new("chmod").arg("+x").arg(&hook).status()?;
    nora.fake.state().lasts = 1;
    nora.connected()?;
    let said = nora.everything_told()?;
    assert!(
        nora.kept()
            .is_some_and(|line| holds_a_token(line.as_bytes()))
    );
    assert!(!holds_a_token(said.as_bytes()), "{said}");
    assert!(
        !spied.exists(),
        "a hook ran with the token in its environment"
    );
    nora.holds_no_token_on_disk(app.path())?;
    let history = git(&nora.device.root, &["log", "--all", "-p"])?;
    assert!(!holds_a_token(history.as_bytes()));
    assert!(app.path().join("cloud-copies.json").exists());
    let state = nora.fake.state();
    assert!(
        state
            .asked
            .iter()
            .all(|one| !holds_a_token(one.line.as_bytes()))
    );
    Ok(())
}

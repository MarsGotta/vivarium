//! A GitHub of the tests' own, on 127.0.0.1: the sign-in with a code and the few questions of the API, with bare repositories in a
//! temporary folder for what it keeps. Nothing here is GitHub and nothing reaches the network.

use std::collections::VecDeque;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::cloud::api::tests::{Made, git};
use crate::cloud::github::Sites;

/// What the fake counts as a second.
pub(super) const SECOND: Duration = Duration::from_millis(10);

/// One request as it arrived.
#[derive(Clone, Debug)]
pub(super) struct Asked {
    pub(super) line: String,
    pub(super) token: String,
    pub(super) body: String,
    pub(super) at: Instant,
}

/// One repository it holds.
#[derive(Clone)]
pub(super) struct Held {
    pub(super) name: String,
    pub(super) private: bool,
    /// Whether the App was given it.
    pub(super) reached: bool,
    /// The address it says, when it is to lie.
    pub(super) says: Option<String>,
}

#[derive(Default)]
pub(super) struct State {
    /// What each question about the code gets, in turn; `authorization_pending` once it is empty.
    pub(super) polls: VecDeque<&'static str>,
    pub(super) asked: Vec<Asked>,
    pub(super) repos: Vec<Held>,
    /// How long the next token lasts, in seconds.
    pub(super) lasts: u64,
    pub(super) code_lasts: u64,
    /// How many tokens it has given; only the last one is good.
    pub(super) given: u32,
    /// How many questions of the API are to be refused.
    pub(super) refuse: u32,
    pub(super) refuse_renewal: bool,
    pub(super) forbid_creation: bool,
    /// The page it says the code is typed at, when it is to lie.
    pub(super) code_page: Option<String>,
    /// Sends this whole answer to the next question of the API.
    pub(super) raw: Option<String>,
}

pub(super) struct Fake {
    state: Arc<Mutex<State>>,
    pub(super) address: String,
    pub(super) folder: tempfile::TempDir,
}

fn lock(state: &Mutex<State>) -> MutexGuard<'_, State> {
    state.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Fake {
    pub(super) fn new() -> Made<Self> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let address = format!("http://{}", listener.local_addr()?);
        let folder = tempfile::tempdir()?;
        let state = Arc::new(Mutex::new(State {
            lasts: 28_800,
            code_lasts: 900,
            ..State::default()
        }));
        let server = Server {
            state: state.clone(),
            address: address.clone(),
            repos: folder.path().to_path_buf(),
        };
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let server = server.clone();
                thread::spawn(move || server.answer(stream));
            }
        });
        Ok(Fake {
            state,
            address,
            folder,
        })
    }

    pub(super) fn state(&self) -> MutexGuard<'_, State> {
        lock(&self.state)
    }

    pub(super) fn sites(&self) -> Sites {
        Sites {
            client_id: "test-client".to_owned(),
            app_slug: "vivarium-test".to_owned(),
            web: self.address.clone(),
            api: self.address.clone(),
            repos: self.folder.path().to_string_lossy().into_owned(),
            https_only: false,
            second: SECOND,
        }
    }

    pub(super) fn folder_of(&self, name: &str) -> PathBuf {
        self.folder.path().join("nora").join(name)
    }

    /// A repository that is there already.
    pub(super) fn holds(&self, name: &str, private: bool, reached: bool) -> Made<PathBuf> {
        let folder = self.folder_of(name);
        make_bare(&folder)?;
        self.state().repos.push(Held {
            name: name.to_owned(),
            private,
            reached,
            says: None,
        });
        Ok(folder)
    }

    /// How many requests began with `start`.
    pub(super) fn count(&self, start: &str) -> usize {
        let state = self.state();
        state
            .asked
            .iter()
            .filter(|one| one.line.starts_with(start))
            .count()
    }

    pub(super) fn renewals(&self) -> usize {
        let state = self.state();
        let renewed = |one: &&Asked| one.body.contains("grant_type=refresh_token");
        state.asked.iter().filter(renewed).count()
    }
}

fn make_bare(folder: &std::path::Path) -> Made<()> {
    std::fs::create_dir_all(folder)?;
    git(folder, &["init", "--quiet", "--bare", "-b", "main", "."])?;
    git(folder, &["config", "uploadpack.allowFilter", "true"])?;
    Ok(())
}

#[derive(Clone)]
struct Server {
    state: Arc<Mutex<State>>,
    address: String,
    repos: PathBuf,
}

fn read(stream: &TcpStream) -> Option<Asked> {
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    let line = line.trim_end().trim_end_matches(" HTTP/1.1").to_owned();
    let (mut length, mut token) = (0, String::new());
    loop {
        let mut header = String::new();
        reader.read_line(&mut header).ok()?;
        let Some((name, value)) = header.trim_end().split_once(": ") else {
            break;
        };
        match name.to_ascii_lowercase().as_str() {
            "content-length" => length = value.parse().ok()?,
            "authorization" => token = value.trim_start_matches("Bearer ").to_owned(),
            _ => {}
        }
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body).ok()?;
    Some(Asked {
        line,
        token,
        body: String::from_utf8(body).ok()?,
        at: Instant::now(),
    })
}

fn http(status: u16, body: &Value) -> String {
    let body = body.to_string();
    format!(
        "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

impl Server {
    fn answer(&self, mut stream: TcpStream) {
        let Some(asked) = read(&stream) else { return };
        let renewal = asked.body.contains("grant_type=refresh_token");
        lock(&self.state).asked.push(asked.clone());
        // Slow enough for a second renewal to be asked while the first is on its way.
        if renewal {
            thread::sleep(Duration::from_millis(150));
        }
        if let Some(answer) = self.route(&asked) {
            let _ = stream.write_all(answer.as_bytes());
        }
    }

    /// None closes the connection with no answer.
    fn route(&self, asked: &Asked) -> Option<String> {
        let mut state = lock(&self.state);
        match asked.line.as_str() {
            "POST /login/device/code" => Some(self.code(&state)),
            "POST /login/oauth/access_token" => Self::token(&mut state, &asked.body),
            _ => {
                if let Some(raw) = state.raw.take() {
                    return Some(raw);
                }
                let stale = asked.token != format!("ghu_access_{}", state.given);
                if stale || state.refuse > 0 {
                    state.refuse = state.refuse.saturating_sub(1);
                    return Some(http(401, &json!({"message": "Bad credentials"})));
                }
                Some(self.api(&mut state, asked))
            }
        }
    }

    fn code(&self, state: &State) -> String {
        let page = format!("{}/login/device", self.address);
        http(
            200,
            &json!({
                "device_code": "device-secret-code",
                "user_code": "WXYZ-1234",
                "verification_uri": state.code_page.clone().unwrap_or(page),
                "expires_in": state.code_lasts,
                "interval": 5,
            }),
        )
    }

    fn grant(state: &mut State) -> String {
        state.given += 1;
        http(
            200,
            &json!({
                "access_token": format!("ghu_access_{}", state.given),
                "expires_in": state.lasts,
                "refresh_token": format!("ghr_refresh_{}", state.given),
                "refresh_token_expires_in": 15_897_600,
                "token_type": "bearer",
            }),
        )
    }

    fn token(state: &mut State, body: &str) -> Option<String> {
        if body.contains("grant_type=refresh_token") {
            // A refresh token is good for one use: only the last one given is taken.
            let good = body.contains(&format!("refresh_token=ghr_refresh_{}", state.given));
            if state.refuse_renewal {
                // What GitHub says of one it does not know.
                return Some(http(200, &json!({"error": "incorrect_client_credentials"})));
            }
            if !good {
                return Some(http(200, &json!({"error": "bad_refresh_token"})));
            }
            state.lasts = 28_800;
            return Some(Self::grant(state));
        }
        Some(
            match state.polls.pop_front().unwrap_or("authorization_pending") {
                "drop" => return None,
                "granted" => Self::grant(state),
                "slow_down" => http(200, &json!({"error": "slow_down", "interval": 12})),
                error => http(200, &json!({"error": error})),
            },
        )
    }

    fn repository(&self, held: &Held) -> Value {
        let address = self.repos.join("nora").join(&held.name);
        json!({
            "name": held.name,
            "owner": {"login": "nora"},
            "private": held.private,
            "html_url": held.says.clone().unwrap_or_else(|| address.to_string_lossy().into_owned()),
        })
    }

    fn create(&self, state: &mut State, body: &str) -> String {
        if state.forbid_creation {
            return http(
                403,
                &json!({"message": "Resource not accessible by integration"}),
            );
        }
        let asked: Value = serde_json::from_str(body).unwrap_or_default();
        let name = asked["name"].as_str().unwrap_or_default().to_owned();
        if state.repos.iter().any(|held| held.name == name)
            || make_bare(&self.repos.join("nora").join(&name)).is_err()
        {
            return http(422, &json!({"message": "Repository creation failed."}));
        }
        let held = Held {
            name,
            private: asked["private"] == json!(true),
            reached: true,
            says: None,
        };
        let answer = http(201, &self.repository(&held));
        state.repos.push(held);
        answer
    }

    fn api(&self, state: &mut State, asked: &Asked) -> String {
        let path = asked.line.split('?').next().unwrap_or_default();
        let missing = || http(404, &json!({"message": "Not Found"}));
        let reached = |name: &str| {
            state
                .repos
                .iter()
                .find(|held| held.name == name && held.reached)
        };
        match path {
            "GET /user" => http(200, &json!({"login": "nora", "email": "not read"})),
            "POST /user/repos" => self.create(state, &asked.body),
            "GET /user/installations" => http(200, &json!({"installations": [{"id": 7}]})),
            "GET /user/installations/7/repositories" => {
                let listed: Vec<Value> = state
                    .repos
                    .iter()
                    .filter(|held| held.reached)
                    .map(|held| self.repository(held))
                    .collect();
                http(200, &json!({ "repositories": listed }))
            }
            _ => {
                let Some(rest) = path.strip_prefix("GET /repos/nora/") else {
                    return missing();
                };
                if let Some(name) = rest.strip_suffix("/contents/vivarium.yml") {
                    let folder = self.repos.join("nora").join(name);
                    let there = git(&folder, &["cat-file", "-e", "main:vivarium.yml"]).is_ok();
                    return match reached(name) {
                        Some(_) if there => http(200, &json!({"type": "file"})),
                        _ => missing(),
                    };
                }
                reached(rest).map_or_else(missing, |held| http(200, &self.repository(held)))
            }
        }
    }
}

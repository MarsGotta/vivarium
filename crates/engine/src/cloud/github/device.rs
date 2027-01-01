//! The device flow: a code she types in the browser, the wait for her answer, and the renewal of the token it gives. No secret of the
//! App takes part in any of it.

use std::time::{SystemTime, UNIX_EPOCH};

use serde::Deserialize;

use super::{GithubError, Sites, http};
use crate::base::trouble_log::{Level, Line, note};

/// How long before a token runs out it is renewed, in seconds.
const MARGIN: u64 = 5 * 60;
/// The longest a code, a wait or a token is taken to last, whatever is said.
const HOUR: u64 = 60 * 60;
const YEAR: u64 = 365 * 24 * HOUR;

/// The code she types, and what is needed to ask whether she did.
pub(crate) struct Code {
    pub(crate) device: String,
    pub(crate) user: String,
    /// Seconds until it is no use.
    pub(crate) expires_in: u64,
    /// Seconds to leave between one question and the next.
    pub(crate) interval: u64,
}

/// What GitHub says while she is asked.
pub(crate) enum Poll {
    Pending,
    /// Too often: the wait it gives, or none for five more seconds.
    SlowDown(Option<u64>),
    Expired,
    Denied,
    Granted(Tokens),
}

/// The token of a sign-in. It says nothing of itself when printed.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct Tokens {
    pub(crate) access: String,
    /// Empty for a token that does not run out.
    refresh: String,
    /// When each runs out, in seconds since 1970; zero for never.
    access_until: u64,
    refresh_until: u64,
}

impl std::fmt::Debug for Tokens {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("Tokens")
    }
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// The longest a token or a code may be. GitHub says to take no length for granted, and has made some of them longer than 500.
const LONGEST_WORD: usize = 8 * 1024;

/// A word that can be a token or a code: printable, without spaces, not too long.
fn is_word(word: &str) -> bool {
    (1..=LONGEST_WORD).contains(&word.len()) && word.bytes().all(|byte| byte.is_ascii_graphic())
}

impl Tokens {
    /// Whether it has run out, or is about to.
    pub(crate) fn stale(&self) -> bool {
        self.access_until != 0 && now() + MARGIN >= self.access_until
    }

    /// As one line, for the Keychain and nowhere else.
    pub(crate) fn line(&self) -> String {
        let refresh = if self.refresh.is_empty() {
            "-"
        } else {
            &self.refresh
        };
        format!(
            "v1 {} {refresh} {} {}",
            self.access, self.access_until, self.refresh_until
        )
    }

    pub(crate) fn from_line(line: &str) -> Option<Tokens> {
        let mut words = line.strip_prefix("v1 ")?.split(' ');
        let access = words.next().filter(|word| is_word(word))?.to_owned();
        let refresh = words.next().filter(|word| is_word(word))?;
        let refresh = if refresh == "-" { "" } else { refresh };
        Some(Tokens {
            access,
            refresh: refresh.to_owned(),
            access_until: words.next()?.parse().ok()?,
            refresh_until: words.next()?.parse().ok()?,
        })
    }
}

#[derive(Deserialize)]
struct CodeAnswer {
    device_code: String,
    user_code: String,
    verification_uri: String,
    expires_in: u64,
    #[serde(default)]
    interval: Option<u64>,
}

/// Asks for a code. The page it is typed at must be GitHub's own.
pub(crate) fn ask_code(sites: &Sites) -> Result<Code, GithubError> {
    let fields = [("client_id", sites.client_id.as_str())];
    let answer: CodeAnswer = http::form(sites, "/login/device/code", &fields)?;
    let readable = (1..=16).contains(&answer.user_code.len())
        && answer
            .user_code
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-');
    if !readable || !is_word(&answer.device_code) || answer.verification_uri != sites.code_page() {
        return Err(GithubError::Unexpected);
    }
    Ok(Code {
        device: answer.device_code,
        user: answer.user_code,
        expires_in: answer.expires_in.min(HOUR),
        interval: answer.interval.unwrap_or(5).clamp(1, 60),
    })
}

#[derive(Deserialize)]
struct TokenAnswer {
    #[serde(default)]
    error: Option<String>,
    #[serde(default)]
    interval: Option<u64>,
    #[serde(default)]
    access_token: Option<String>,
    #[serde(default)]
    expires_in: Option<u64>,
    #[serde(default)]
    refresh_token: Option<String>,
    #[serde(default)]
    refresh_token_expires_in: Option<u64>,
}

impl TokenAnswer {
    fn tokens(self) -> Result<Tokens, GithubError> {
        let access = self.access_token.filter(|token| is_word(token));
        let refresh = self.refresh_token.unwrap_or_default();
        let until = |lasts: Option<u64>| lasts.map_or(0, |lasts| now() + lasts.min(YEAR));
        if !refresh.is_empty() && !is_word(&refresh) {
            return Err(GithubError::Unexpected);
        }
        Ok(Tokens {
            access: access.ok_or(GithubError::Unexpected)?,
            refresh,
            access_until: until(self.expires_in),
            refresh_until: until(self.refresh_token_expires_in),
        })
    }
}

/// The sign-in answered with an error of its own: its name, which is one plain word, is put in the record.
fn not_expected(what: &'static str, why: &str) -> GithubError {
    note(Level::Error, Line::new("github", what).code(why));
    GithubError::Unexpected
}

/// Asks once whether she has said yes.
pub(crate) fn poll(sites: &Sites, device: &str) -> Result<Poll, GithubError> {
    let fields = [
        ("client_id", sites.client_id.as_str()),
        ("device_code", device),
        ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
    ];
    let answer: TokenAnswer = http::form(sites, "/login/oauth/access_token", &fields)?;
    match answer.error.as_deref() {
        None => answer.tokens().map(Poll::Granted),
        Some("authorization_pending") => Ok(Poll::Pending),
        Some("slow_down") => Ok(Poll::SlowDown(answer.interval)),
        Some("expired_token") => Ok(Poll::Expired),
        Some("access_denied") => Ok(Poll::Denied),
        Some(why) => Err(not_expected("token", why)),
    }
}

/// A new token for an old one. The refresh token is good for one use: the caller keeps what comes back before anything else.
pub(crate) fn refresh(sites: &Sites, tokens: &Tokens) -> Result<Tokens, GithubError> {
    let spent = tokens.refresh_until != 0 && now() >= tokens.refresh_until;
    if tokens.refresh.is_empty() || spent {
        return Err(GithubError::SignIn);
    }
    let fields = [
        ("client_id", sites.client_id.as_str()),
        ("grant_type", "refresh_token"),
        ("refresh_token", tokens.refresh.as_str()),
    ];
    let answer: TokenAnswer = http::form(sites, "/login/oauth/access_token", &fields)?;
    match answer.error.as_deref() {
        None => answer.tokens(),
        // GitHub says the second of a refresh token it does not know: tried on 29 December 2026.
        Some("bad_refresh_token" | "incorrect_client_credentials") => Err(GithubError::SignIn),
        Some(why) => Err(not_expected("renewal", why)),
    }
}

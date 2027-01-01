//! One request to GitHub: https only, no redirect followed, a limit on how long it takes and on how much is read.

use std::sync::Arc;
use std::time::Duration;

use serde::de::DeserializeOwned;
use ureq::Agent;
use ureq::http::{Response, StatusCode};
use ureq::tls::TlsConfig;

use super::{GithubError, Sites};
use crate::base::tls::ring_provider;
use crate::base::trouble_log::{Level, Line, note};

/// The most of an answer that is read. A page of a hundred repositories is well within it.
const LIMIT: u64 = 2 * 1024 * 1024;
const TIMEOUT: Duration = Duration::from_secs(20);

fn agent(sites: &Sites) -> Agent {
    // Named, so that the phone's build needs no other one and the app's never has to choose.
    let ring = Arc::new(ring_provider());
    let tls = TlsConfig::builder()
        .unversioned_rustls_crypto_provider(ring)
        .build();
    Agent::config_builder()
        .tls_config(tls)
        .https_only(sites.https_only)
        .max_redirects(0)
        .max_redirects_will_error(false)
        .http_status_as_error(false)
        .timeout_global(Some(TIMEOUT))
        .user_agent("Vivarium")
        .build()
        .into()
}

/// The status and, read within the limit, the body.
fn read(
    response: Result<Response<ureq::Body>, ureq::Error>,
) -> Result<(StatusCode, Vec<u8>), GithubError> {
    let mut response = response.map_err(|error| match error {
        ureq::Error::BodyExceedsLimit(_) | ureq::Error::RequireHttpsOnly(_) => {
            GithubError::Unexpected
        }
        _ => GithubError::Offline,
    })?;
    let status = response.status();
    let body = response
        .body_mut()
        .with_config()
        .limit(LIMIT)
        .read_to_vec()
        .map_err(|error| match error {
            ureq::Error::BodyExceedsLimit(_) => GithubError::Unexpected,
            _ => GithubError::Offline,
        })?;
    Ok((status, body))
}

/// What a status that is no success means.
pub(super) fn refusal(status: StatusCode) -> GithubError {
    match status.as_u16() {
        401 => GithubError::SignIn,
        403 => GithubError::Forbidden,
        404 => GithubError::Missing,
        other => {
            note(
                Level::Error,
                Line::new("github", "status").num("status", other),
            );
            match other {
                429 | 500..=599 => GithubError::Offline,
                _ => GithubError::Unexpected,
            }
        }
    }
}

pub(super) fn parsed<T: DeserializeOwned>(body: &[u8]) -> Result<T, GithubError> {
    serde_json::from_slice(body).map_err(|_| GithubError::Unexpected)
}

/// A form sent to the sign-in. It travels in the body, never in the address.
pub(super) fn form<T: DeserializeOwned>(
    sites: &Sites,
    path: &str,
    fields: &[(&str, &str)],
) -> Result<T, GithubError> {
    let url = format!("{}{path}", sites.web);
    let request = agent(sites).post(&url).header("Accept", "application/json");
    let (status, body) = read(request.send_form(fields.iter().copied()))?;
    if status.is_success() {
        parsed(&body)
    } else {
        Err(refusal(status))
    }
}

/// A question to the API, with the token in its header.
pub(super) fn get(
    sites: &Sites,
    token: &str,
    path: &str,
) -> Result<(StatusCode, Vec<u8>), GithubError> {
    let url = format!("{}{path}", sites.api);
    let request = agent(sites)
        .get(&url)
        .header("Accept", "application/vnd.github+json")
        .header("Authorization", format!("Bearer {token}"))
        .header("X-GitHub-Api-Version", super::sites::API_VERSION);
    read(request.call())
}

/// Something sent to the API.
pub(super) fn post(
    sites: &Sites,
    token: &str,
    path: &str,
    json: &serde_json::Value,
) -> Result<(StatusCode, Vec<u8>), GithubError> {
    let url = format!("{}{path}", sites.api);
    let request = agent(sites)
        .post(&url)
        .header("Accept", "application/vnd.github+json")
        .header("Authorization", format!("Bearer {token}"))
        .header("X-GitHub-Api-Version", super::sites::API_VERSION)
        .header("Content-Type", "application/json");
    read(request.send(json.to_string().as_str()))
}

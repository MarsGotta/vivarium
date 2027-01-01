//! Keeping the text of a web page. The page is untrusted: only http and https, never an address of this
//! computer or of its network (after resolving the name, again on every redirect), limits of size, time and
//! redirects, no cookies and nothing run; what is kept is its words.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use html5ever::tendril::StrTendril;
use html5ever::tokenizer::states::RawKind;
use html5ever::tokenizer::{
    BufferQueue, Tag, TagKind, Token, TokenSink, TokenSinkResult, Tokenizer, TokenizerOpts,
};
use ureq::config::Config;
use ureq::http::Uri;
use ureq::tls::TlsConfig;
use ureq::unversioned::resolver::{DefaultResolver, ResolvedSocketAddrs, Resolver};
use ureq::unversioned::transport::{DefaultConnector, NextTimeout};
use ureq::{Agent, Error};

use crate::base::error::EngineError;
use crate::base::tls::ring_provider;

const LIMIT: u64 = 5 * 1024 * 1024;
const TIMEOUT: Duration = Duration::from_secs(20);
const MOST_REDIRECTS: usize = 5;
const MOST_PARAGRAPHS: usize = 4000;
const LONGEST_LINK: usize = 2000;

/// The words of a page.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Page {
    pub(crate) title: Option<String>,
    pub(crate) paragraphs: Vec<String>,
}

/// What asking for a page gave.
pub(crate) enum Fetched {
    Page(Page),
    /// There was no way to reach it: its link is kept and its text comes later.
    Offline,
}

fn refused(link: &str) -> EngineError {
    EngineError::Invalid(format!("{link} is not a page that can be kept"))
}

/// The address of a link, when it is one that may be asked for.
fn address(link: &str) -> Option<Uri> {
    let uri: Uri = link.trim().parse().ok()?;
    let web = matches!(uri.scheme_str(), Some("http" | "https"));
    let authority = uri.authority()?;
    let plain = link.len() <= LONGEST_LINK && !authority.as_str().contains('@');
    (web && plain && !authority.host().is_empty()).then_some(uri)
}

/// The host of a link, as it is said under a kept page.
pub(crate) fn host(link: &str) -> Option<String> {
    address(link)?.host().map(str::to_owned)
}

/// The link as it may be handed to the browser: one that could have been kept, and that does not name this
/// computer or its network. A file is the author's, but what it says of its origin came from outside.
pub(crate) fn openable(link: &str) -> Option<&str> {
    let uri = address(link)?;
    let host = uri.host()?.trim_end_matches('.').to_ascii_lowercase();
    if let Ok(socket) = uri.authority()?.as_str().parse::<SocketAddr>()
        && allowed_for_tests(socket)
    {
        return Some(link.trim());
    }
    let literal = host.trim_start_matches('[').trim_end_matches(']').parse();
    literal
        .map_or_else(|_| public_name(&host), is_public)
        .then_some(link.trim())
}

/// A name with no dot, or of this network, and a number written another way are not the public web.
fn public_name(host: &str) -> bool {
    let local = [".local", ".localhost", ".internal"];
    host.contains('.')
        && !local.iter().any(|end| host.ends_with(end))
        && !host.rsplit('.').next().is_some_and(numeric)
}

/// Whether the last part of a name makes a browser read the whole of it as a number.
fn numeric(label: &str) -> bool {
    label.starts_with("0x") || label.bytes().all(|byte| byte.is_ascii_digit())
}

/// The IPv4 ranges the public internet does not route, beyond the private, loopback and link-local ones: each
/// with the bits of its prefix.
const RESERVED: [([u8; 4], u32); 9] = [
    ([0, 0, 0, 0], 8),
    ([100, 64, 0, 0], 10),
    ([192, 0, 0, 0], 24),
    ([192, 0, 2, 0], 24),
    ([192, 88, 99, 0], 24),
    ([198, 18, 0, 0], 15),
    ([198, 51, 100, 0], 24),
    ([203, 0, 113, 0], 24),
    // Multicast and everything above it.
    ([224, 0, 0, 0], 3),
];

fn public_v4(ip: Ipv4Addr) -> bool {
    let bits = u32::from(ip);
    let reserved = RESERVED
        .iter()
        .any(|(base, prefix)| (bits ^ u32::from_be_bytes(*base)) >> (32 - prefix) == 0);
    !(reserved || ip.is_private() || ip.is_loopback() || ip.is_link_local())
}

/// Only global unicast, without the ranges that carry another address inside them.
fn public_v6(ip: Ipv6Addr) -> bool {
    let [first, second, ..] = ip.segments();
    let global = (first & 0xe000) == 0x2000;
    let special = first == 0x2002 || (first == 0x2001 && (second == 0 || second == 0x0db8));
    global && !special
}

pub(crate) fn is_public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => public_v4(ip),
        IpAddr::V6(ip) => public_v6(ip),
    }
}

/// The one address of this computer a debug build may be told to fetch from, for the journeys' own server.
#[cfg(debug_assertions)]
fn allowed_for_tests(address: SocketAddr) -> bool {
    std::env::var("VIVARIUM_DEBUG_MATERIAL_HOST")
        .ok()
        .and_then(|host| host.parse::<SocketAddr>().ok())
        == Some(address)
}

/// The app the author installs has no such address: the code that reads it is not even in it.
#[cfg(not(debug_assertions))]
fn allowed_for_tests(_address: SocketAddr) -> bool {
    false
}

/// The system's resolver, refusing a name that leads anywhere but the public internet. The connection is made to
/// these very addresses, so a name cannot answer one thing here and another there.
#[derive(Debug, Default)]
struct PublicOnly(DefaultResolver);

impl Resolver for PublicOnly {
    fn resolve(
        &self,
        uri: &Uri,
        config: &Config,
        timeout: NextTimeout,
    ) -> Result<ResolvedSocketAddrs, Error> {
        let found = self.0.resolve(uri, config, timeout)?;
        let public = found
            .iter()
            .all(|address| is_public(address.ip()) || allowed_for_tests(*address));
        if public {
            Ok(found)
        } else {
            Err(Error::BadUri("not a public address".to_owned()))
        }
    }
}

fn agent() -> Agent {
    let tls = TlsConfig::builder()
        .unversioned_rustls_crypto_provider(Arc::new(ring_provider()))
        .build();
    let config = Agent::config_builder()
        .tls_config(tls)
        .proxy(None)
        .max_redirects(0)
        .max_redirects_will_error(false)
        .http_status_as_error(false)
        .timeout_global(Some(TIMEOUT))
        .user_agent("Vivarium")
        .build();
    Agent::with_parts(config, DefaultConnector::default(), PublicOnly::default())
}

/// What one request answered.
enum Step {
    Moved(String),
    Read { bytes: Vec<u8>, kind: String },
    Offline,
    Refused,
}

fn ask(agent: &Agent, uri: &Uri) -> Step {
    let response = agent
        .get(uri)
        .header("Accept", "text/html, text/plain;q=0.9")
        .call();
    let mut response = match response {
        Ok(response) => response,
        Err(Error::BadUri(_)) => return Step::Refused,
        Err(_) => return Step::Offline,
    };
    let header = |name: &str| {
        response
            .headers()
            .get(name)
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned)
    };
    if response.status().is_redirection() {
        return header("location").map_or(Step::Refused, Step::Moved);
    }
    let kind = header("content-type")
        .unwrap_or_default()
        .to_ascii_lowercase();
    if !response.status().is_success() {
        return Step::Refused;
    }
    match response.body_mut().with_config().limit(LIMIT).read_to_vec() {
        Ok(bytes) => Step::Read { bytes, kind },
        Err(Error::BodyExceedsLimit(_)) => Step::Refused,
        Err(_) => Step::Offline,
    }
}

/// Where a redirect leads, read from the page it left.
fn joined(from: &Uri, to: &str) -> String {
    let scheme = from.scheme_str().unwrap_or("https");
    let authority = from.authority().map_or("", |found| found.as_str());
    if to.starts_with("//") {
        format!("{scheme}:{to}")
    } else if to.contains("://") {
        to.to_owned()
    } else if to.starts_with('/') {
        format!("{scheme}://{authority}{to}")
    } else {
        let folder = from
            .path()
            .rsplit_once('/')
            .map_or("", |(folder, _)| folder);
        format!("{scheme}://{authority}{folder}/{to}")
    }
}

/// Fetches a page, following its redirects, each checked as the first address was.
pub(crate) fn fetch(link: &str) -> Result<Fetched, EngineError> {
    let agent = agent();
    let mut uri = address(link).ok_or_else(|| refused(link))?;
    for _ in 0..=MOST_REDIRECTS {
        match ask(&agent, &uri) {
            Step::Moved(to) => {
                uri = address(&joined(&uri, &to)).ok_or_else(|| refused(link))?;
            }
            Step::Read { bytes, kind } => {
                return page(&bytes, &kind)
                    .map(Fetched::Page)
                    .ok_or_else(|| refused(link));
            }
            Step::Offline => return Ok(Fetched::Offline),
            Step::Refused => return Err(refused(link)),
        }
    }
    Err(refused(link))
}

/// The text of the answer, in UTF-8 or the western encoding old pages declare.
fn decode(bytes: &[u8], kind: &str) -> String {
    let start = String::from_utf8_lossy(&bytes[..bytes.len().min(2048)]).to_ascii_lowercase();
    let western = ["iso-8859-1", "windows-1252"]
        .iter()
        .any(|name| kind.contains(name) || start.contains(name));
    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_owned(),
        Err(_) if western => bytes.iter().map(|byte| char::from(*byte)).collect(),
        Err(_) => String::from_utf8_lossy(bytes).into_owned(),
    }
}

fn page(bytes: &[u8], kind: &str) -> Option<Page> {
    let text = decode(bytes, kind);
    let page = if kind.contains("html") {
        words(&text)
    } else if kind.starts_with("text/plain") {
        Page {
            title: None,
            paragraphs: text
                .lines()
                .map(str::to_owned)
                .take(MOST_PARAGRAPHS)
                .collect(),
        }
    } else {
        return None;
    };
    page.paragraphs
        .iter()
        .any(|paragraph| !paragraph.trim().is_empty())
        .then_some(page)
}

/// What a tag holds that is never words of the page.
const UNREAD: [&str; 9] = [
    "script", "style", "noscript", "template", "svg", "iframe", "nav", "select", "button",
];
/// Tags that end a paragraph.
const BREAKS: [&str; 24] = [
    "p",
    "div",
    "br",
    "li",
    "ul",
    "ol",
    "tr",
    "table",
    "blockquote",
    "section",
    "article",
    "header",
    "footer",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "pre",
    "figure",
    "figcaption",
    "hr",
    "body",
];

#[derive(Default)]
struct Reading {
    page: Page,
    buffer: String,
    skipping: Option<(String, u32)>,
    in_title: bool,
}

impl Reading {
    fn flush(&mut self) {
        let text = std::mem::take(&mut self.buffer);
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        if text.is_empty() {
            return;
        }
        if self.in_title {
            self.page.title.get_or_insert(text);
        } else if self.page.paragraphs.len() < MOST_PARAGRAPHS {
            self.page.paragraphs.push(text);
        }
    }

    fn skip(&mut self, name: &str, opening: bool) {
        let Some((skipped, depth)) = &mut self.skipping else {
            if opening {
                self.skipping = Some((name.to_owned(), 1));
            }
            return;
        };
        if skipped == name {
            *depth = if opening { *depth + 1 } else { *depth - 1 };
            if *depth == 0 {
                self.skipping = None;
            }
        }
    }

    fn tag(&mut self, tag: &Tag) {
        let name = &*tag.name;
        let opening = tag.kind == TagKind::StartTag;
        if UNREAD.contains(&name) {
            if !(opening && tag.self_closing) {
                self.skip(name, opening);
            }
        } else if self.skipping.is_none() && name == "title" {
            self.flush();
            self.in_title = opening;
        } else if self.skipping.is_none() && BREAKS.contains(&name) {
            self.flush();
        }
    }
}

#[derive(Default)]
struct Sink(std::cell::RefCell<Reading>);

impl TokenSink for Sink {
    type Handle = ();

    fn process_token(&self, token: Token, _line: u64) -> TokenSinkResult<()> {
        let mut reading = self.0.borrow_mut();
        match token {
            Token::CharacterTokens(text) if reading.skipping.is_none() => {
                reading.buffer.push_str(&text);
            }
            Token::TagToken(tag) => {
                reading.tag(&tag);
                return raw(&tag);
            }
            _ => {}
        }
        TokenSinkResult::Continue
    }
}

/// What a tag's content is read as, so that a `<` inside a script opens nothing.
fn raw(tag: &Tag) -> TokenSinkResult<()> {
    if tag.kind != TagKind::StartTag {
        return TokenSinkResult::Continue;
    }
    match &*tag.name {
        "script" => TokenSinkResult::RawData(RawKind::ScriptData),
        "style" | "iframe" | "noscript" | "noembed" | "noframes" => {
            TokenSinkResult::RawData(RawKind::Rawtext)
        }
        "title" | "textarea" => TokenSinkResult::RawData(RawKind::Rcdata),
        _ => TokenSinkResult::Continue,
    }
}

/// The words of an HTML page, a paragraph per block of it.
fn words(html: &str) -> Page {
    let tokenizer = Tokenizer::new(Sink::default(), TokenizerOpts::default());
    let queue = BufferQueue::default();
    queue.push_back(StrTendril::from(html));
    // Nothing runs scripts here, so the tokenizer never stops to wait for one.
    let _ = tokenizer.feed(&queue);
    tokenizer.end();
    let mut reading = tokenizer.sink.0.into_inner();
    reading.flush();
    reading.page
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod openable_tests {
    use super::openable;

    #[test]
    fn e163_only_a_page_of_the_public_web_is_handed_to_the_browser() {
        assert_eq!(
            openable(" https://example.org/a#b "),
            Some("https://example.org/a#b")
        );
        for link in [
            "file:///etc/passwd",
            "http://127.0.0.1/",
            "http://[::1]/",
            "http://localhost:8080/",
            "http://router.local/",
            "http://0x7f.0.0.1/",
            "http://127.1/",
            "http://2130706433/",
            "http://user@example.org/",
            "http://192.168.1.1/",
        ] {
            assert_eq!(openable(link), None, "{link}");
        }
    }
}

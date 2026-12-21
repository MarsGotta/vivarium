//! The Mac as the hub of the author's devices, for now only its door: the device identity, the pairing window and QR code, the
//! paired phones, and a TLS 1.3 listener with mutual authentication that runs only while the app is open and a phone is paired or
//! a pairing window is open. One request is answered after pairing, `hello`. No author text crosses this channel yet.
//!
//! Everything this module keeps lives in the app's own data folder (owner-only), never in the author's space, so none of it goes
//! through the `store`: it is device state, not the author's writing.

mod addresses;
#[cfg(target_os = "macos")]
mod advertise;
mod bring_in;
mod client;
mod code;
mod identity;
mod offer;
mod tls;
mod wire;

use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tokio::net::TcpListener;
use tokio::sync::Semaphore;
use tokio::time::timeout;
use tokio_rustls::TlsAcceptor;
use tokio_util::sync::CancellationToken;
use ts_rs::TS;

use crate::error::EngineError;
use crate::random;

pub use addresses::{Route, route_of};
pub use client::{ClientError, HelloReply, MacTarget, PairedMac, Session, hello, pair};
pub use code::confirmation_code;
pub use identity::{Identity, fingerprint_of};
use offer::VERSION as PAYLOAD_VERSION;
pub use offer::{PairingPayload, PayloadError};
use wire::{PROTOCOL, SYNC_FRAME};

use crate::mac_ai::{AiContext, AiReply};
use crate::sync::{Reply, SyncContext, SyncHost};

/// How long a pairing window, and the token it holds, stays open.
const WINDOW: Duration = Duration::from_secs(10 * 60);
/// How many wrong tokens close a pairing window.
const WRONG_TOKENS: u8 = 5;
/// How long a phone has to say its first word, and how long a paired one may stay silent.
const FIRST_WORD: Duration = Duration::from_secs(10);
/// How long the author has to answer a phone that presented a valid token.
const CONFIRM: Duration = Duration::from_secs(120);
const IDLE: Duration = Duration::from_secs(120);
/// How many connections are served at once.
const CONNECTIONS: usize = 16;

/// The time of day, which tests hold still or move.
pub type Clock = Arc<dyn Fn() -> SystemTime + Send + Sync>;

/// What the Mac knows about its agents when a phone says hello: the same answer its own Ajustes shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Agents {
    /// Claude Code is connected on the Mac.
    pub claude: bool,
    /// Codex is connected on the Mac.
    pub codex: bool,
}

/// What the app hands the hub at startup.
pub struct HubConfig {
    /// The app's own data folder for the hub; the hub makes it private.
    pub folder: PathBuf,
    /// The Mac's name as its owner sees it.
    pub name: String,
    /// Asked for each `hello`; may take a moment.
    pub agents: Arc<dyn Fn() -> Agents + Send + Sync>,
    /// The time of day.
    pub clock: Clock,
    /// Called after the list of phones or the pairing window changes, from any thread.
    pub on_change: Arc<dyn Fn() + Send + Sync>,
    /// What answers a paired phone's sync; none, and the Mac refuses it.
    pub sync: Option<Arc<dyn SyncHost>>,
}

/// A phone the author paired.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PairedDevice {
    /// The name the phone gave itself.
    pub name: String,
    /// The SHA-256 fingerprint of its certificate.
    pub fingerprint: String,
    /// When it was paired, in seconds since 1970.
    #[ts(type = "number")]
    pub paired_at: u64,
}

/// An open pairing window, as the screen shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PairingOffer {
    /// The text the QR code holds.
    pub payload: String,
    /// When the token stops working, in seconds since 1970.
    #[ts(type = "number")]
    pub expires_at: u64,
}

/// What Ajustes › Conexiones shows about the hub.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct HubView {
    /// The Mac's name, as a phone is told.
    pub name: String,
    /// The paired phones.
    pub devices: Vec<PairedDevice>,
    /// The pairing window, while one is open.
    pub offer: Option<PairingOffer>,
    /// A phone that presented a valid token and waits for the author's answer.
    pub confirm: Option<PairingConfirm>,
    /// Whether the Mac accepts connections now.
    pub listening: bool,
}

/// The phone the author is asked about.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PairingConfirm {
    /// The name the phone gave itself.
    pub name: String,
    /// The six digits the phone shows too.
    pub code: String,
}

#[derive(Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct Saved {
    port: u16,
    devices: Vec<PairedDevice>,
}

struct Window {
    token: String,
    expires: SystemTime,
    wrong: u8,
}

/// A phone whose token was valid and that waits for «Conectar» on the Mac. The token is spent: nothing else can use it.
struct Pending {
    id: u64,
    name: String,
    fingerprint: String,
    code: String,
    expires: SystemTime,
    decision: Option<bool>,
}

struct Listener {
    id: u64,
    port: u16,
    cancel: CancellationToken,
    thread: Option<JoinHandle<()>>,
    /// Held only so that dropping the listener withdraws the announcement.
    #[cfg(target_os = "macos")]
    _announcement: Option<advertise::Announcement>,
}

struct State {
    saved: Saved,
    window: Option<Window>,
    pending: Option<Pending>,
    listener: Option<Listener>,
    next_id: u64,
}

/// Why a pairing was not accepted. The phone is told only that the token did not open it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Redeem {
    NoWindow,
    Expired,
    Wrong,
}

struct Inner {
    folder: PathBuf,
    name: String,
    identity: Identity,
    agents: Arc<dyn Fn() -> Agents + Send + Sync>,
    clock: Clock,
    on_change: Arc<dyn Fn() + Send + Sync>,
    sync: Option<Arc<dyn SyncHost>>,
    state: Mutex<State>,
}

/// The hub: owns the identity, the paired phones and the listener.
pub struct Hub {
    inner: Arc<Inner>,
}

fn seconds(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// Whether two tokens are the same, taking as long either way.
fn same_token(left: &str, right: &str) -> bool {
    let (left, right) = (Sha256::digest(left), Sha256::digest(right));
    left.iter()
        .zip(right.iter())
        .fold(0_u8, |sum, (a, b)| sum | (a ^ b))
        == 0
}

impl State {
    fn open(&self, now: SystemTime) -> bool {
        self.window
            .as_ref()
            .is_some_and(|window| now < window.expires)
    }

    /// The listener runs while a phone is paired or a pairing window is open.
    fn should_listen(&self, now: SystemTime) -> bool {
        !self.saved.devices.is_empty() || self.open(now) || self.pending.is_some()
    }

    /// Spends the token if it opens the window, once.
    fn redeem(&mut self, token: &str, now: SystemTime) -> Result<(), Redeem> {
        let Some(window) = self.window.as_mut() else {
            return Err(Redeem::NoWindow);
        };
        if now >= window.expires {
            self.window = None;
            return Err(Redeem::Expired);
        }
        if same_token(&window.token, token) {
            self.window = None;
            return Ok(());
        }
        window.wrong += 1;
        if window.wrong >= WRONG_TOKENS {
            self.window = None;
        }
        Err(Redeem::Wrong)
    }
}

impl Inner {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn now(&self) -> SystemTime {
        (self.clock)()
    }

    fn save(&self, saved: &Saved) {
        if let Ok(text) = serde_json::to_vec_pretty(saved) {
            let _ = identity::write_private(&self.folder.join("state.json"), &text);
        }
    }

    /// Whether a certificate may complete the handshake: a paired phone always, any phone while a window is open.
    fn admits(&self, fingerprint: &str) -> bool {
        let state = self.lock();
        state.open(self.now())
            || state
                .saved
                .devices
                .iter()
                .any(|device| device.fingerprint == fingerprint)
    }

    /// The name a paired phone gave itself.
    fn device_name(&self, fingerprint: &str) -> Option<String> {
        self.lock()
            .saved
            .devices
            .iter()
            .find(|device| device.fingerprint == fingerprint)
            .map(|device| device.name.clone())
    }

    fn is_paired(&self, fingerprint: &str) -> bool {
        self.lock()
            .saved
            .devices
            .iter()
            .any(|device| device.fingerprint == fingerprint)
    }

    /// Spends the token if it opens the window, and asks the author about the phone: nothing is recorded yet.
    fn begin_pairing(&self, fingerprint: &str, token: &str, name: &str) -> Result<u64, Redeem> {
        let now = self.now();
        let mut state = self.lock();
        state.redeem(token, now)?;
        let name: String = name.trim().chars().take(80).collect();
        state.next_id += 1;
        let id = state.next_id;
        state.pending = Some(Pending {
            id,
            name: if name.is_empty() {
                "iPhone".to_owned()
            } else {
                name
            },
            fingerprint: fingerprint.to_owned(),
            code: confirmation_code(&self.identity.fingerprint(), fingerprint, token),
            expires: now + CONFIRM,
            decision: None,
        });
        drop(state);
        (self.on_change)();
        Ok(id)
    }

    /// Waits for the author's answer to pending pairing `id`: «Conectar», «Rechazar», the window closing or two minutes.
    async fn answer_of(&self, id: u64) -> bool {
        loop {
            {
                let mut state = self.lock();
                let now = self.now();
                let settled = match state.pending.as_ref().filter(|pending| pending.id == id) {
                    None => Some(false),
                    Some(pending) if pending.decision.is_some() => pending.decision,
                    Some(pending) if now >= pending.expires => Some(false),
                    Some(_) => None,
                };
                if let Some(accepted) = settled {
                    if state
                        .pending
                        .as_ref()
                        .is_some_and(|pending| pending.id == id)
                    {
                        state.pending = None;
                    }
                    drop(state);
                    (self.on_change)();
                    return accepted;
                }
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }

    /// Records the phone the author said yes to.
    fn accept_pending(&self) {
        let now = self.now();
        let mut state = self.lock();
        let Some(pending) = state
            .pending
            .as_mut()
            .filter(|pending| pending.decision.is_none() && now < pending.expires)
        else {
            return;
        };
        pending.decision = Some(true);
        let device = PairedDevice {
            name: pending.name.clone(),
            fingerprint: pending.fingerprint.clone(),
            paired_at: seconds(now),
        };
        state
            .saved
            .devices
            .retain(|known| known.fingerprint != device.fingerprint);
        state.saved.devices.push(device);
        self.save(&state.saved);
        drop(state);
        (self.on_change)();
    }

    /// Starts the listener when it should run and is not, and stops it when it runs and should not.
    fn reconcile(self: &Arc<Self>) {
        let mut state = self.lock();
        let wanted = state.should_listen(self.now());
        if wanted && state.listener.is_none() {
            self.start_listener(&mut state);
        } else if !wanted && let Some(listener) = state.listener.take() {
            drop(state);
            stop(listener);
        }
    }

    fn start_listener(self: &Arc<Self>, state: &mut State) {
        let bound = std::net::TcpListener::bind(("0.0.0.0", state.saved.port))
            .or_else(|_| std::net::TcpListener::bind(("0.0.0.0", 0)));
        let Ok(bound) = bound else { return };
        let Ok(port) = bound.local_addr().map(|address| address.port()) else {
            return;
        };
        if bound.set_nonblocking(true).is_err() {
            return;
        }
        if state.saved.port != port {
            state.saved.port = port;
            self.save(&state.saved);
        }
        state.next_id += 1;
        let (id, cancel) = (state.next_id, CancellationToken::new());
        let (inner, token) = (Arc::clone(self), cancel.clone());
        let thread = std::thread::Builder::new()
            .name("vivarium-hub".to_owned())
            .spawn(move || serve(&inner, id, bound, &token))
            .ok();
        state.listener = Some(Listener {
            id,
            port,
            cancel,
            thread,
            #[cfg(target_os = "macos")]
            _announcement: advertise::Announcement::start(
                &self.name,
                &self.identity.fingerprint(),
                port,
            ),
        });
    }

    /// Asked by the listener's own thread: whether it should go on. When not, it is no longer the listener.
    fn keep_listening(&self, id: u64) -> bool {
        let mut state = self.lock();
        if state.should_listen(self.now()) {
            return true;
        }
        let mine = state
            .listener
            .as_ref()
            .is_some_and(|listener| listener.id == id);
        let ended = if mine { state.listener.take() } else { None };
        drop(state);
        drop(ended);
        (self.on_change)();
        false
    }
}

/// Stops a listener and waits until its thread is gone, so that its port is closed when this returns.
fn stop(mut listener: Listener) {
    listener.cancel.cancel();
    if let Some(thread) = listener.thread.take() {
        let _ = thread.join();
    }
}

/// The listener's thread: accepts until told to stop or until nothing keeps it open.
fn serve(inner: &Arc<Inner>, id: u64, bound: std::net::TcpListener, cancel: &CancellationToken) {
    let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    else {
        return;
    };
    runtime.block_on(async {
        let Ok(listener) = TcpListener::from_std(bound) else {
            return;
        };
        let admit = {
            let inner = Arc::clone(inner);
            Arc::new(move |fingerprint: &str| inner.admits(fingerprint))
        };
        let Ok(config) = tls::server_config(&inner.identity, admit) else {
            return;
        };
        let acceptor = TlsAcceptor::from(config);
        let permits = Arc::new(Semaphore::new(CONNECTIONS));
        let mut tick = tokio::time::interval(Duration::from_millis(250));
        loop {
            tokio::select! {
                () = cancel.cancelled() => break,
                _ = tick.tick() => {
                    if !inner.keep_listening(id) {
                        break;
                    }
                }
                accepted = listener.accept() => {
                    let Ok((stream, _)) = accepted else { continue };
                    let Ok(permit) = Arc::clone(&permits).try_acquire_owned() else { continue };
                    let (inner, acceptor) = (Arc::clone(inner), acceptor.clone());
                    tokio::spawn(async move {
                        converse(&inner, &acceptor, stream).await;
                        drop(permit);
                    });
                }
            }
        }
    });
}

/// What the Mac says to a paired phone's request for its editorial team.
async fn answer_ai(
    inner: &Arc<Inner>,
    fingerprint: &str,
    call: crate::mac_ai::AiCall,
) -> wire::Response {
    let (Some(host), Some(device)) = (inner.sync.clone(), inner.device_name(fingerprint)) else {
        return wire::Response::Ai {
            reply: AiReply::refused("noSpace"),
        };
    };
    let folder = inner.folder.clone();
    let reply = tokio::task::spawn_blocking(move || {
        host.serve_ai(
            &AiContext {
                folder: &folder,
                device: &device,
            },
            call,
        )
    })
    .await
    .unwrap_or_else(|_| AiReply::refused("bad"));
    wire::Response::Ai { reply }
}

/// What the Mac says to one request, or `None` when it says nothing and drops the connection. A certificate that is not paired
/// gets no second word: it is dropped before its request is understood.
async fn answer(
    inner: &Arc<Inner>,
    fingerprint: &str,
    request: wire::Request,
) -> Option<wire::Response> {
    let paired = inner.is_paired(fingerprint);
    match request {
        wire::Request::Pair { token, name } => {
            Some(answer_pair(inner, fingerprint, paired, &token, &name).await)
        }
        _ if !paired => None,
        wire::Request::Hello => Some(answer_hello(inner).await),
        wire::Request::Sync { call } => Some(answer_sync(inner, fingerprint, call).await),
        wire::Request::Ai { call } => Some(answer_ai(inner, fingerprint, call).await),
        wire::Request::BringIn { call } => Some(bring_in::answer(inner, fingerprint, call).await),
    }
}

/// The answer to a pairing: a phone already paired is told so; a new one waits for the author's «Conectar».
async fn answer_pair(
    inner: &Arc<Inner>,
    fingerprint: &str,
    paired: bool,
    token: &str,
    name: &str,
) -> wire::Response {
    let accepted = paired
        || match inner.begin_pairing(fingerprint, token, name) {
            Ok(id) => inner.answer_of(id).await,
            Err(_) => false,
        };
    if accepted {
        wire::Response::Paired {
            name: inner.name.clone(),
        }
    } else {
        wire::Response::Refused
    }
}

/// The answer to `hello`: who the Mac is and whether Claude and Codex are connected on it.
async fn answer_hello(inner: &Arc<Inner>) -> wire::Response {
    let agents = Arc::clone(&inner.agents);
    let known = tokio::task::spawn_blocking(move || agents())
        .await
        .unwrap_or(Agents {
            claude: false,
            codex: false,
        });
    wire::Response::Hello {
        protocol: PROTOCOL,
        name: inner.name.clone(),
        claude: known.claude,
        codex: known.codex,
    }
}

/// The answer to a step of a paired phone's sync.
async fn answer_sync(
    inner: &Arc<Inner>,
    fingerprint: &str,
    call: crate::sync::Call,
) -> wire::Response {
    let (Some(host), Some(device)) = (inner.sync.clone(), inner.device_name(fingerprint)) else {
        return wire::Response::Sync {
            reply: Reply::refused("noSpace"),
        };
    };
    let inbox = inner.folder.join("inbox");
    let reply = tokio::task::spawn_blocking(move || {
        host.serve(
            &SyncContext {
                inbox: &inbox,
                device: &device,
            },
            call,
        )
    })
    .await
    .unwrap_or_else(|_| Reply::refused("bad"));
    wire::Response::Sync { reply }
}

/// One connection: the handshake, then the phone's requests until it stops or is not paired.
async fn converse(inner: &Arc<Inner>, acceptor: &TlsAcceptor, stream: tokio::net::TcpStream) {
    let Ok(Ok(tls)) = timeout(FIRST_WORD, acceptor.accept(stream)).await else {
        return;
    };
    let Some(fingerprint) = tls::peer_fingerprint(tls.get_ref().1.peer_certificates()) else {
        return;
    };
    let (mut reader, mut writer) = tokio::io::split(tls);
    let mut wait = FIRST_WORD;
    loop {
        // Only a device the Mac knows may send more than a short word.
        let limit = if inner.is_paired(&fingerprint) {
            SYNC_FRAME
        } else {
            wire::MAX_FRAME
        };
        let Ok(Ok(request)) =
            timeout(wait, wire::read::<_, wire::Request>(&mut reader, limit)).await
        else {
            return;
        };
        let Some(response) = answer(inner, &fingerprint, request).await else {
            return;
        };
        if wire::write(&mut writer, &response).await.is_err() {
            return;
        }
        if matches!(response, wire::Response::Refused) {
            // Say goodbye properly, so that the refusal is read before the connection is gone.
            let _ = tokio::io::AsyncWriteExt::shutdown(&mut writer).await;
            return;
        }
        if !inner.is_paired(&fingerprint) {
            return;
        }
        wait = IDLE;
    }
}

impl Hub {
    /// Opens the hub: reads or makes the Mac's identity and the list of paired phones, and listens when a phone is paired.
    ///
    /// # Errors
    /// When the folder cannot be read or written.
    pub fn open(config: HubConfig) -> Result<Self, EngineError> {
        let identity = Identity::load_or_create(&config.folder, &config.name)?;
        let saved = fs::read(config.folder.join("state.json"))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        let hub = Self {
            inner: Arc::new(Inner {
                folder: config.folder,
                name: config.name,
                identity,
                agents: config.agents,
                clock: config.clock,
                on_change: config.on_change,
                sync: config.sync,
                state: Mutex::new(State {
                    saved,
                    window: None,
                    pending: None,
                    listener: None,
                    next_id: 0,
                }),
            }),
        };
        hub.inner.reconcile();
        Ok(hub)
    }

    /// The Mac's certificate fingerprint, which a phone pins.
    #[must_use]
    pub fn fingerprint(&self) -> String {
        self.inner.identity.fingerprint()
    }

    /// Opens a pairing window of ten minutes with a new token, replacing any open one, and starts listening.
    ///
    /// # Errors
    /// When no token can be made.
    pub fn open_pairing(&self) -> Result<(), EngineError> {
        let token = random::token().map_err(|error| EngineError::Io(error.to_string()))?;
        {
            let mut state = self.inner.lock();
            state.window = Some(Window {
                token,
                expires: self.inner.now() + WINDOW,
                wrong: 0,
            });
        }
        self.inner.reconcile();
        (self.inner.on_change)();
        Ok(())
    }

    /// Closes the pairing window; the Mac stops listening if no phone is paired.
    pub fn close_pairing(&self) {
        {
            let mut state = self.inner.lock();
            state.window = None;
            if let Some(pending) = state.pending.as_mut().filter(|p| p.decision.is_none()) {
                pending.decision = Some(false);
            }
        }
        self.inner.reconcile();
        (self.inner.on_change)();
    }

    /// «Rechazar» on the Mac: the phone that waits is refused, and its token stays spent.
    pub fn reject_pairing(&self) {
        self.close_pairing();
    }

    /// «Conectar» on the Mac: records the phone that waits for an answer.
    pub fn confirm_pairing(&self) {
        self.inner.accept_pending();
    }

    /// Forgets a paired phone: its certificate is refused from now on, and the Mac stops listening when it was the last one.
    pub fn remove_device(&self, fingerprint: &str) {
        {
            let mut state = self.inner.lock();
            state
                .saved
                .devices
                .retain(|device| device.fingerprint != fingerprint);
            self.inner.save(&state.saved);
        }
        self.inner.reconcile();
        (self.inner.on_change)();
    }

    /// What Ajustes shows now.
    #[must_use]
    pub fn view(&self) -> HubView {
        let now = self.inner.now();
        let state = self.inner.lock();
        let offer = state
            .window
            .as_ref()
            .filter(|window| now < window.expires)
            .zip(state.listener.as_ref())
            .and_then(|(window, listener)| {
                let (addresses, tailscale) = addresses::own_addresses();
                PairingPayload {
                    app: "vivarium".to_owned(),
                    v: PAYLOAD_VERSION,
                    name: self.inner.name.clone(),
                    fingerprint: self.inner.identity.fingerprint(),
                    token: window.token.clone(),
                    expires: seconds(window.expires),
                    port: listener.port,
                    addresses,
                    tailscale,
                }
                .encode()
                .ok()
                .map(|payload| PairingOffer {
                    payload,
                    expires_at: seconds(window.expires),
                })
            });
        let confirm = state
            .pending
            .as_ref()
            .filter(|pending| pending.decision.is_none() && now < pending.expires)
            .map(|pending| PairingConfirm {
                name: pending.name.clone(),
                code: pending.code.clone(),
            });
        HubView {
            name: self.inner.name.clone(),
            devices: state.saved.devices.clone(),
            offer,
            confirm,
            listening: state.listener.is_some(),
        }
    }

    /// The port the listener is on, when it is listening.
    #[must_use]
    pub fn port(&self) -> Option<u16> {
        self.inner
            .lock()
            .listener
            .as_ref()
            .map(|listener| listener.port)
    }
}

impl Drop for Hub {
    /// The app closing closes the door.
    fn drop(&mut self) {
        let listener = self.inner.lock().listener.take();
        if let Some(listener) = listener {
            stop(listener);
        }
    }
}

#[cfg(test)]
mod tests;

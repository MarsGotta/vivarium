//! The phone's side of pairing with the Mac and of talking to it: the device's identity, the pairing through the QR code's payload
//! and `hello`. The channel is the engine's (TLS 1.3, pinned to the Mac's fingerprint, mutual); this file only turns its types into
//! the bridge's. Nothing is stored here: the app keeps the key in the Keychain and hands it in each time.

use std::future::Future;
use std::sync::OnceLock;

use tokio::runtime::{Builder, Runtime};
use vivarium_engine::{
    ClientError, Identity, MacTarget, PairingPayload, PayloadError, Route, SyncError,
    confirmation_code, fingerprint_of, hello, pair, route_of,
};

use super::Space;

/// What went wrong while linking with the Mac, in words the app can switch on.
#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum LinkError {
    /// No address answered.
    #[error("the Mac did not answer")]
    Unreachable,
    /// Something answered, but its certificate is not the Mac's.
    #[error("another device answered where the Mac should be")]
    WrongMac,
    /// The Mac does not know this device.
    #[error("the Mac does not know this device")]
    NotPaired,
    /// The token was wrong, used or expired.
    #[error("the pairing code did not work")]
    TokenRefused,
    /// The scanned text is not a code of this version.
    #[error("not a pairing code: {reason}")]
    BadCode {
        /// `notVivarium`, `version` or `damaged`.
        reason: String,
    },
    /// The Mac has another version of Vivarium, which speaks another way.
    #[error("the Mac has another version of Vivarium")]
    Version,
    /// The Mac answers, but took too long over this.
    #[error("the Mac took too long to answer")]
    Slow,
    /// The connection broke in the middle of a sync: what was done stays done.
    #[error("the connection was lost")]
    Dropped,
    /// The Mac does not take the sync, and says why in a word: `otherSpace`, `otherCopy`, `noSpace`, `noVersions`, `tooBig`, `path`, `busy` or `bad`.
    #[error("the Mac refused: {reason}")]
    Refused {
        /// The reason.
        reason: String,
    },
    /// A file changed while it was being synced; the next sync takes it.
    #[error("a file changed in the middle of the sync")]
    Changed,
    /// Something else failed.
    #[error("the link failed: {detail}")]
    Failed {
        /// What failed.
        detail: String,
    },
}

impl From<ClientError> for LinkError {
    fn from(error: ClientError) -> Self {
        match error {
            ClientError::Unreachable => Self::Unreachable,
            ClientError::WrongMac => Self::WrongMac,
            ClientError::NotPaired => Self::NotPaired,
            ClientError::TokenRefused => Self::TokenRefused,
            ClientError::Protocol => Self::Failed {
                detail: "the Mac spoke another protocol".to_owned(),
            },
            ClientError::Dropped => Self::Dropped,
            ClientError::Version => Self::Version,
            ClientError::Slow => Self::Slow,
            ClientError::TooBig => Self::Refused {
                reason: "tooBig".to_owned(),
            },
        }
    }
}

impl From<SyncError> for LinkError {
    fn from(error: SyncError) -> Self {
        match error {
            SyncError::Link(error) => error.into(),
            SyncError::Refused(reason) => Self::Refused { reason },
            SyncError::Changed => Self::Changed,
            SyncError::Failed(detail) => Self::Failed { detail },
        }
    }
}

impl From<PayloadError> for LinkError {
    fn from(error: PayloadError) -> Self {
        Self::BadCode {
            reason: match error {
                PayloadError::NotVivarium => "notVivarium",
                PayloadError::Version => "version",
                PayloadError::Damaged => "damaged",
            }
            .to_owned(),
        }
    }
}

/// This device's key and certificate, as the bytes the app keeps in the Keychain.
#[derive(Debug, Clone, uniffi::Record)]
pub struct DeviceIdentity {
    /// The private key, PKCS #8 DER.
    pub key_der: Vec<u8>,
    /// The certificate, DER.
    pub certificate_der: Vec<u8>,
    /// The certificate's SHA-256 fingerprint.
    pub fingerprint: String,
}

/// The Mac as the phone remembers it after pairing.
#[derive(Debug, Clone, uniffi::Record)]
pub struct LinkedMac {
    /// The Mac's name.
    pub name: String,
    /// The fingerprint of its certificate.
    pub fingerprint: String,
    /// Its port.
    pub port: u16,
    /// Every address the QR code gave, the local network's first.
    pub addresses: Vec<String>,
    /// The address that answered.
    pub via: String,
    /// How that address goes: `wifi` or `tailscale`.
    pub route: String,
}

/// What the Mac said to `hello`.
#[derive(Debug, Clone, uniffi::Record)]
pub struct MacStatus {
    /// The Mac's name.
    pub name: String,
    /// Claude is connected on the Mac.
    pub claude: bool,
    /// Codex is connected on the Mac.
    pub codex: bool,
    /// Whether the Mac knew how Claude and Codex stand: when not, the two above say nothing.
    pub known: bool,
    /// The id of the author space the Mac has open; none when it has none open or has not given it one yet.
    pub space: Option<String>,
    /// The address that answered.
    pub via: String,
    /// How that address goes: `wifi` or `tailscale`.
    pub route: String,
}

pub(crate) fn route_name(address: &str) -> String {
    match route_of(address) {
        Some(Route::Tailscale) => "tailscale",
        _ => "wifi",
    }
    .to_owned()
}

pub(crate) fn identity(key_der: Vec<u8>, certificate_der: Vec<u8>) -> Result<Identity, LinkError> {
    Identity::from_der(key_der, certificate_der).map_err(|error| LinkError::Failed {
        detail: error.to_string(),
    })
}

/// The runtime the channel runs on, made once. The calls below are async so that the app's JavaScript thread never waits.
pub(crate) fn runtime() -> Result<&'static Runtime, LinkError> {
    static RUNTIME: OnceLock<Option<Runtime>> = OnceLock::new();
    RUNTIME
        .get_or_init(|| {
            Builder::new_multi_thread()
                .worker_threads(2)
                .enable_all()
                .build()
                .ok()
        })
        .as_ref()
        .ok_or_else(|| LinkError::Failed {
            detail: "no runtime".to_owned(),
        })
}

/// Runs a future on the channel's runtime and waits for it without blocking the caller's thread.
pub(crate) async fn run<T, F>(future: F) -> Result<T, LinkError>
where
    T: Send + 'static,
    F: Future<Output = Result<T, LinkError>> + Send + 'static,
{
    runtime()?
        .spawn(future)
        .await
        .map_err(|error| LinkError::Failed {
            detail: error.to_string(),
        })?
}

/// A new key pair and certificate for this device. The app keeps them in the Keychain and never shows them.
///
/// # Errors
/// When the key cannot be made.
#[uniffi::export]
pub fn new_device_identity(name: String) -> Result<DeviceIdentity, LinkError> {
    let made = Identity::generate(&name).map_err(|error| LinkError::Failed {
        detail: error.to_string(),
    })?;
    Ok(DeviceIdentity {
        key_der: made.key_der().to_vec(),
        certificate_der: made.certificate_der().to_vec(),
        fingerprint: made.fingerprint(),
    })
}

/// Checks the text a QR code held without connecting anywhere: `Ok` when it is a pairing code of this version.
///
/// # Errors
/// [`LinkError::BadCode`] with why not.
#[uniffi::export]
pub fn check_pairing_code(text: String) -> Result<(), LinkError> {
    PairingPayload::parse(&text)?;
    Ok(())
}

/// The six digits this phone and the Mac both show while the author confirms on the Mac, from the Mac's fingerprint and the token in
/// the code and this device's own certificate. Shown before `pair_with_mac` returns, which waits for the author.
///
/// # Errors
/// When the code is not one of this version.
#[uniffi::export]
pub fn confirmation_digits(certificate_der: Vec<u8>, code: String) -> Result<String, LinkError> {
    let payload = PairingPayload::parse(&code)?;
    Ok(confirmation_code(
        &payload.fingerprint,
        &fingerprint_of(&certificate_der),
        &payload.token,
    ))
}

/// Pairs this device with the Mac the scanned code describes, pinning the Mac's certificate to the code's fingerprint.
///
/// # Errors
/// When the code is not one, the Mac cannot be reached or is not the one named, or its token does not open the pairing.
#[uniffi::export]
pub async fn pair_with_mac(
    key_der: Vec<u8>,
    certificate_der: Vec<u8>,
    code: String,
    device_name: String,
) -> Result<LinkedMac, LinkError> {
    let identity = identity(key_der, certificate_der)?;
    let payload = PairingPayload::parse(&code)?;
    run(async move {
        let paired = pair(&identity, &payload, &device_name).await?;
        Ok(LinkedMac {
            name: paired.name,
            fingerprint: payload.fingerprint.clone(),
            port: payload.port,
            addresses: payload.all_addresses(),
            route: route_name(&paired.via),
            via: paired.via,
        })
    })
    .await
}

/// Asks the paired Mac who it is and what it can do, trying `addresses` in order.
///
/// # Errors
/// When the Mac cannot be reached, is not the one remembered, or has forgotten this device.
#[uniffi::export]
pub async fn hello_mac(
    key_der: Vec<u8>,
    certificate_der: Vec<u8>,
    fingerprint: String,
    port: u16,
    addresses: Vec<String>,
) -> Result<MacStatus, LinkError> {
    let identity = identity(key_der, certificate_der)?;
    let target = MacTarget {
        fingerprint,
        port,
        addresses,
    };
    run(async move {
        let reply = hello(&identity, &target).await?;
        Ok(MacStatus {
            name: reply.name,
            claude: reply.claude,
            codex: reply.codex,
            known: reply.known,
            space: reply.space,
            route: route_name(&reply.via),
            via: reply.via,
        })
    })
    .await
}

#[uniffi::export]
impl Space {
    /// The id of the Mac's author space this phone holds, to tell whether the one the Mac has open is it; none while the phone has met
    /// no Mac.
    pub fn linked_space(&self) -> Option<String> {
        self.engine.linked_space()
    }
}

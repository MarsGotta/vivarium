//! What Ajustes shows of the hub: the paired phones, the pairing window and the phone that waits for an answer.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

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

//! What the QR code holds: everything the phone needs to find the Mac and be sure it is the Mac, and the single-use token
//! that lets it in once. It is versioned so that a later phone and an older Mac fail by saying so.

use std::net::IpAddr;

use serde::{Deserialize, Serialize};

/// The name every Vivarium QR code carries, so that any other QR code is turned away.
const APP: &str = "vivarium";

/// The version of the payload this build writes and reads.
pub(super) const VERSION: u32 = 1;

/// The most characters a payload may have: it is read from a camera, so it is never trusted to be small.
const MAX_LENGTH: usize = 2048;

/// The payload of the pairing QR code.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PairingPayload {
    /// Always `vivarium`.
    pub app: String,
    /// The payload's version.
    pub v: u32,
    /// The Mac's name, as its owner sees it.
    pub name: String,
    /// The SHA-256 fingerprint of the Mac's certificate, in lowercase hexadecimal.
    pub fingerprint: String,
    /// The single-use token, in hexadecimal.
    pub token: String,
    /// When the token stops working, in seconds since 1970.
    pub expires: u64,
    /// The port the Mac listens on.
    pub port: u16,
    /// The Mac's addresses on the local network.
    pub addresses: Vec<String>,
    /// The Mac's Tailscale addresses, when Tailscale is installed.
    pub tailscale: Vec<String>,
}

/// Why a scanned text is not a pairing payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum PayloadError {
    /// The text is not Vivarium's JSON.
    #[error("not a Vivarium pairing code")]
    NotVivarium,
    /// The payload is from a version this build does not know.
    #[error("a pairing code of another version")]
    Version,
    /// A field is missing, malformed or out of range.
    #[error("the pairing code is damaged")]
    Damaged,
}

impl PairingPayload {
    /// The text the QR code holds.
    ///
    /// # Errors
    /// Never in practice: the payload is plain strings and numbers.
    pub fn encode(&self) -> Result<String, PayloadError> {
        serde_json::to_string(self).map_err(|_| PayloadError::Damaged)
    }

    /// Reads and checks a scanned text.
    ///
    /// # Errors
    /// When the text is not a payload of this version with sound fields.
    pub fn parse(text: &str) -> Result<Self, PayloadError> {
        if text.len() > MAX_LENGTH {
            return Err(PayloadError::NotVivarium);
        }
        let value: serde_json::Value =
            serde_json::from_str(text).map_err(|_| PayloadError::NotVivarium)?;
        if value.get("app").and_then(|app| app.as_str()) != Some(APP) {
            return Err(PayloadError::NotVivarium);
        }
        match value.get("v").and_then(serde_json::Value::as_u64) {
            Some(version) if version == u64::from(VERSION) => {}
            Some(_) => return Err(PayloadError::Version),
            None => return Err(PayloadError::Damaged),
        }
        let payload: Self = serde_json::from_value(value).map_err(|_| PayloadError::Damaged)?;
        payload.check()?;
        Ok(payload)
    }

    /// Every address, the local network's first and Tailscale's after, as the phone tries them.
    #[must_use]
    pub fn all_addresses(&self) -> Vec<String> {
        self.addresses
            .iter()
            .chain(&self.tailscale)
            .cloned()
            .collect()
    }

    fn check(&self) -> Result<(), PayloadError> {
        let addresses = self.all_addresses();
        let sound = self.names_a_mac()
            && !addresses.is_empty()
            && addresses.len() <= 32
            && addresses
                .iter()
                .all(|address| address.parse::<IpAddr>().is_ok());
        if sound {
            Ok(())
        } else {
            Err(PayloadError::Damaged)
        }
    }

    /// The Mac's name, its fingerprint (lowercase SHA-256), the port, and a token of 128 bits at the least.
    fn names_a_mac(&self) -> bool {
        let hexadecimal = |text: &str, length: usize| {
            text.len() >= length && text.bytes().all(|byte| byte.is_ascii_hexdigit())
        };
        !self.name.trim().is_empty()
            && self.name.len() <= 200
            && hexadecimal(&self.fingerprint, 64)
            && self.fingerprint.len() == 64
            && self.fingerprint == self.fingerprint.to_ascii_lowercase()
            && hexadecimal(&self.token, 32)
            && self.port != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn payload() -> PairingPayload {
        PairingPayload {
            app: APP.to_owned(),
            v: VERSION,
            name: "Mac de prueba".to_owned(),
            fingerprint: "ab".repeat(32),
            token: "cd".repeat(32),
            expires: 1_800_000_000,
            port: 49_321,
            addresses: vec!["192.168.1.20".to_owned()],
            tailscale: vec!["100.101.102.103".to_owned()],
        }
    }

    #[test]
    fn a_payload_comes_back_as_it_went() -> Result<(), Box<dyn std::error::Error>> {
        let sent = payload();
        assert_eq!(PairingPayload::parse(&sent.encode()?)?, sent);
        assert_eq!(
            sent.all_addresses(),
            ["192.168.1.20", "100.101.102.103"],
            "the local network is tried before Tailscale"
        );
        Ok(())
    }

    #[test]
    fn other_codes_other_versions_and_damaged_fields_are_turned_away()
    -> Result<(), Box<dyn std::error::Error>> {
        assert_eq!(
            PairingPayload::parse("https://example.com"),
            Err(PayloadError::NotVivarium)
        );
        assert_eq!(
            PairingPayload::parse("{\"app\":\"other\"}"),
            Err(PayloadError::NotVivarium)
        );
        let mut next = payload();
        next.v = 2;
        assert_eq!(
            PairingPayload::parse(&next.encode()?),
            Err(PayloadError::Version)
        );
        let mut short = payload();
        short.token = "cd".repeat(15);
        assert_eq!(
            PairingPayload::parse(&short.encode()?),
            Err(PayloadError::Damaged),
            "under 128 bits"
        );
        let mut host = payload();
        host.addresses = vec!["not an address".to_owned()];
        assert_eq!(
            PairingPayload::parse(&host.encode()?),
            Err(PayloadError::Damaged)
        );
        let mut upper = payload();
        upper.fingerprint = "AB".repeat(32);
        assert_eq!(
            PairingPayload::parse(&upper.encode()?),
            Err(PayloadError::Damaged)
        );
        Ok(())
    }
}

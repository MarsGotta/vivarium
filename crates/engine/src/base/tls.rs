//! The cryptography every connection of the engine uses.

use rustls::crypto::{CryptoProvider, ring};

/// The `ring` provider. rustls deprecated its constructor because the provider has no post-quantum key exchange; the channel
/// does not need one, and `ring` is the provider that builds for the phone without CMake. This is the one place that says so.
#[allow(deprecated)]
pub(crate) fn ring_provider() -> CryptoProvider {
    ring::default_provider()
}

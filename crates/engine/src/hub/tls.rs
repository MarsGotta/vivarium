//! The channel's TLS 1.3, with certificates nobody signs: each side knows the other by the fingerprint of its certificate.
//! The phone pins the Mac's from the QR code; the Mac admits the phones it has paired, and for the one minute of a pairing
//! it lets an unknown certificate reach the pairing request, which only the token can open.

use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::{CryptoProvider, WebPkiSupportedAlgorithms, ring};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName, UnixTime};
use rustls::server::danger::{ClientCertVerified, ClientCertVerifier};
use rustls::sign::SigningKey;
use rustls::{
    CertificateError, ClientConfig, DigitallySignedStruct, DistinguishedName, Error, ServerConfig,
    SignatureScheme,
};

use super::identity::{Identity, fingerprint_of};

/// The one name phones connect to: the certificate is pinned, so no name is ever checked.
pub(super) const SERVER_NAME: &str = "vivarium.invalid";

/// The `ring` provider. rustls deprecated its constructor because the provider has no post-quantum key exchange; the channel
/// does not need one, and `ring` is the provider that builds for the phone without CMake. This is the one place that says so.
#[allow(deprecated)]
pub(crate) fn ring_provider() -> CryptoProvider {
    ring::default_provider()
}

fn provider() -> Arc<CryptoProvider> {
    Arc::new(ring_provider())
}

fn private_key(identity: &Identity) -> PrivateKeyDer<'static> {
    PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(identity.key_der().to_vec()))
}

/// The identity's key as rustls signs with it; it fails when the bytes are no key.
pub(super) fn signing_key(identity: &Identity) -> Result<Arc<dyn SigningKey>, Error> {
    provider()
        .key_provider
        .load_private_key(private_key(identity))
}

fn algorithms() -> WebPkiSupportedAlgorithms {
    ring_provider().signature_verification_algorithms
}

/// Admits the clients whose fingerprint `admit` knows.
pub(super) struct AdmitClients {
    admit: Arc<dyn Fn(&str) -> bool + Send + Sync>,
}

impl fmt::Debug for AdmitClients {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("AdmitClients")
    }
}

impl ClientCertVerifier for AdmitClients {
    fn root_hint_subjects(&self) -> &[DistinguishedName] {
        &[]
    }

    fn verify_client_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _now: UnixTime,
    ) -> Result<ClientCertVerified, Error> {
        if (self.admit)(&fingerprint_of(end_entity.as_ref())) {
            Ok(ClientCertVerified::assertion())
        } else {
            Err(Error::InvalidCertificate(
                CertificateError::ApplicationVerificationFailure,
            ))
        }
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        rustls::crypto::verify_tls12_signature(message, cert, dss, &algorithms())
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        rustls::crypto::verify_tls13_signature(message, cert, dss, &algorithms())
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        algorithms().supported_schemes()
    }
}

/// The Mac's side of the channel: TLS 1.3 only, and a client certificate is required.
pub(super) fn server_config(
    identity: &Identity,
    admit: Arc<dyn Fn(&str) -> bool + Send + Sync>,
) -> Result<Arc<ServerConfig>, Error> {
    let verifier = Arc::new(AdmitClients { admit });
    let config = ServerConfig::builder_with_provider(provider())
        .with_protocol_versions(&[&rustls::version::TLS13])?
        .with_client_cert_verifier(verifier)
        .with_single_cert(
            vec![CertificateDer::from(identity.certificate_der().to_vec())],
            private_key(identity),
        )?;
    Ok(Arc::new(config))
}

/// Accepts the Mac whose certificate has the fingerprint the phone was given, and no other.
#[derive(Debug)]
struct PinnedMac {
    fingerprint: String,
    mismatch: Arc<AtomicBool>,
}

impl ServerCertVerifier for PinnedMac {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        _now: UnixTime,
    ) -> Result<ServerCertVerified, Error> {
        if fingerprint_of(end_entity.as_ref()) == self.fingerprint {
            Ok(ServerCertVerified::assertion())
        } else {
            self.mismatch.store(true, Ordering::SeqCst);
            Err(Error::InvalidCertificate(
                CertificateError::ApplicationVerificationFailure,
            ))
        }
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        rustls::crypto::verify_tls12_signature(message, cert, dss, &algorithms())
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        rustls::crypto::verify_tls13_signature(message, cert, dss, &algorithms())
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        algorithms().supported_schemes()
    }
}

/// The phone's side: pinned to the Mac's fingerprint, presenting the phone's certificate. The flag says the Mac showed
/// another certificate.
pub(super) fn client_config(
    identity: &Identity,
    mac_fingerprint: &str,
) -> Result<(Arc<ClientConfig>, Arc<AtomicBool>), Error> {
    let mismatch = Arc::new(AtomicBool::new(false));
    let verifier = Arc::new(PinnedMac {
        fingerprint: mac_fingerprint.to_ascii_lowercase(),
        mismatch: Arc::clone(&mismatch),
    });
    let config = ClientConfig::builder_with_provider(provider())
        .with_protocol_versions(&[&rustls::version::TLS13])?
        .dangerous()
        .with_custom_certificate_verifier(verifier)
        .with_client_auth_cert(
            vec![CertificateDer::from(identity.certificate_der().to_vec())],
            private_key(identity),
        )?;
    Ok((Arc::new(config), mismatch))
}

/// The fingerprint of the certificate the peer presented, once the handshake is done.
pub(super) fn peer_fingerprint(certificates: Option<&[CertificateDer<'_>]>) -> Option<String> {
    certificates
        .and_then(<[CertificateDer<'_>]>::first)
        .map(|certificate| fingerprint_of(certificate.as_ref()))
}

//! A device's identity: a key pair and the self-signed certificate that carries its public key. The certificate's SHA-256
//! fingerprint is the device's name on the channel; nobody else signs anything.

use std::fs;
use std::io::{ErrorKind, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::Path;

use sha2::{Digest, Sha256};

use crate::base::error::EngineError;
use crate::phone::link::tls;

/// The key and certificate of one device, as DER bytes.
#[derive(Clone)]
pub struct Identity {
    key: Vec<u8>,
    certificate: Vec<u8>,
}

impl std::fmt::Debug for Identity {
    /// The key never reaches a log.
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Identity")
            .field("fingerprint", &self.fingerprint())
            .finish_non_exhaustive()
    }
}

/// The SHA-256 of a certificate's DER bytes, as lowercase hexadecimal.
#[must_use]
pub fn fingerprint_of(certificate: &[u8]) -> String {
    Sha256::digest(certificate)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

impl Identity {
    /// A new key pair and a certificate for it, valid for as long as rcgen's default makes it (the channel never reads dates).
    ///
    /// # Errors
    /// When the key or the certificate cannot be made.
    pub fn generate(name: &str) -> Result<Self, EngineError> {
        let invalid = |error: rcgen::Error| EngineError::Invalid(format!("identity: {error}"));
        let key = rcgen::KeyPair::generate().map_err(invalid)?;
        let mut params =
            rcgen::CertificateParams::new(vec!["vivarium.invalid".to_owned()]).map_err(invalid)?;
        params
            .distinguished_name
            .push(rcgen::DnType::CommonName, name);
        let certificate = params.self_signed(&key).map_err(invalid)?;
        Ok(Self {
            key: key.serialize_der(),
            certificate: certificate.der().to_vec(),
        })
    }

    /// An identity from the bytes kept somewhere safe.
    ///
    /// # Errors
    /// When the bytes are not a key and a certificate that go together.
    pub fn from_der(key: Vec<u8>, certificate: Vec<u8>) -> Result<Self, EngineError> {
        let identity = Self { key, certificate };
        // Building a signing key proves the key is one rustls can sign with.
        tls::signing_key(&identity)
            .map_err(|error| EngineError::Invalid(format!("identity: {error}")))?;
        Ok(identity)
    }

    /// The private key, PKCS #8 DER. It goes only to protected storage.
    #[must_use]
    pub fn key_der(&self) -> &[u8] {
        &self.key
    }

    /// The certificate, DER.
    #[must_use]
    pub fn certificate_der(&self) -> &[u8] {
        &self.certificate
    }

    /// The certificate's fingerprint.
    #[must_use]
    pub fn fingerprint(&self) -> String {
        fingerprint_of(&self.certificate)
    }

    /// Reads the identity kept in `folder`, or makes one and keeps it there when there is none that can be used. The folder is the
    /// app's own, never the author's.
    ///
    /// # Errors
    /// When the folder cannot be read or written.
    pub fn load_or_create(folder: &Path, name: &str) -> Result<Self, EngineError> {
        let io = |error: std::io::Error| EngineError::Io(error.to_string());
        let (key, certificate) = (
            folder.join("device-key.der"),
            folder.join("device-cert.der"),
        );
        if let (Some(key), Some(certificate)) = (read_private(&key)?, read_private(&certificate)?)
            && let Ok(identity) = Self::from_der(key, certificate)
        {
            return Ok(identity);
        }
        make_private_folder(folder).map_err(io)?;
        let identity = Self::generate(name)?;
        write_private(&key, identity.key_der()).map_err(io)?;
        write_private(&certificate, identity.certificate_der()).map_err(io)?;
        Ok(identity)
    }
}

/// A folder only its owner can enter.
pub(super) fn make_private_folder(folder: &Path) -> std::io::Result<()> {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder)
}

/// What `path` holds, or nothing when there is no such file. One that is there and cannot be read is an error, so that it is not taken
/// for a missing one and written over.
pub(super) fn read_private(path: &Path) -> Result<Option<Vec<u8>>, EngineError> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(EngineError::Io(error.to_string())),
    }
}

/// Writes `bytes` to `path` so that only the owner can read them, replacing any file there in one step.
pub(super) fn write_private(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let partial = path.with_extension("partial");
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(&partial)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    fs::rename(&partial, path)
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    #[test]
    fn an_identity_is_kept_for_owner_only_and_found_again() -> Result<(), Box<dyn std::error::Error>>
    {
        let folder = tempfile::tempdir()?;
        let hub = folder.path().join("hub");
        let first = Identity::load_or_create(&hub, "Mac de prueba")?;
        let again = Identity::load_or_create(&hub, "Mac de prueba")?;
        assert_eq!(first.fingerprint(), again.fingerprint());
        assert_eq!(first.fingerprint().len(), 64);
        let mode = |path: &Path| fs::metadata(path).map(|m| m.permissions().mode() & 0o777);
        assert_eq!(mode(&hub)?, 0o700);
        assert_eq!(mode(&hub.join("device-key.der"))?, 0o600);
        assert_eq!(mode(&hub.join("device-cert.der"))?, 0o600);
        assert!(
            !format!("{first:?}").contains("key:"),
            "the key never prints"
        );
        Ok(())
    }
}

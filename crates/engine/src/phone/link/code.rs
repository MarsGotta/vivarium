//! The six digits both screens show while a phone waits to be confirmed on the Mac. They come from the two certificates and the
//! token, so a phone that is not the one the author is holding, or a Mac that is not the one in the code, shows other digits.

use sha2::{Digest, Sha256};

/// Six digits from the Mac's fingerprint, the phone's and the token. The same on both sides.
#[must_use]
pub fn confirmation_code(mac_fingerprint: &str, phone_fingerprint: &str, token: &str) -> String {
    let mut hash = Sha256::new();
    for part in [
        "vivarium-pairing-v1",
        mac_fingerprint,
        phone_fingerprint,
        token,
    ] {
        // Each part is led by its length, so that the parts cannot slide into one another.
        hash.update((part.len() as u64).to_be_bytes());
        hash.update(part.as_bytes());
    }
    let digest = hash.finalize();
    let number = u32::from_be_bytes([digest[0], digest[1], digest[2], digest[3]]);
    format!("{:06}", number % 1_000_000)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_code_is_six_digits_and_changes_with_either_certificate_or_the_token() {
        let (mac, phone, token) = ("aa".repeat(32), "bb".repeat(32), "cc".repeat(32));
        let code = confirmation_code(&mac, &phone, &token);
        assert_eq!(code.len(), 6);
        assert!(code.bytes().all(|byte| byte.is_ascii_digit()));
        assert_eq!(code, confirmation_code(&mac, &phone, &token));
        let others = [
            confirmation_code(&"ab".repeat(32), &phone, &token),
            confirmation_code(&mac, &"bc".repeat(32), &token),
            confirmation_code(&mac, &phone, &"cd".repeat(32)),
        ];
        assert!(others.iter().all(|other| *other != code));
    }
}

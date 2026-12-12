//! The bytes Vivarium makes up: the identifier of a comment and the token of a run. They come from
//! the system's own source of randomness, so that nothing else can guess them.

use std::fs::File;
use std::io::{self, Read};

/// How many bytes a token is made of.
const TOKEN_BYTES: usize = 32;

/// `count` bytes from the system's source of randomness.
fn bytes(count: usize) -> io::Result<Vec<u8>> {
    let mut out = vec![0_u8; count];
    File::open("/dev/urandom")?.read_exact(&mut out)?;
    Ok(out)
}

/// An identifier of the shape of a version 4 UUID, as a comment keeps it.
pub(crate) fn uuid() -> io::Result<String> {
    let mut raw = bytes(16)?;
    raw[6] = (raw[6] & 0x0f) | 0x40;
    raw[8] = (raw[8] & 0x3f) | 0x80;
    let hex = hexadecimal(raw);
    let parts = [
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32],
    ];
    Ok(parts.join("-"))
}

/// An identifier short enough to sit in a comment of the author's file: eight hexadecimal characters.
pub(crate) fn short() -> io::Result<String> {
    Ok(hexadecimal(bytes(4)?))
}

/// A token of [`TOKEN_BYTES`] bytes, as hexadecimal characters.
pub(crate) fn token() -> io::Result<String> {
    Ok(hexadecimal(bytes(TOKEN_BYTES)?))
}

fn hexadecimal(raw: Vec<u8>) -> String {
    raw.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_uuid_has_the_shape_of_a_version_4_one() {
        let id = uuid().unwrap_or_default();
        let parts: Vec<&str> = id.split('-').collect();
        assert_eq!(
            parts.iter().map(|part| part.len()).collect::<Vec<_>>(),
            [8, 4, 4, 4, 12]
        );
        assert!(id.chars().all(|c| c.is_ascii_hexdigit() || c == '-'));
        assert!(parts[2].starts_with('4'), "{id} is not version 4");
        assert!(
            matches!(parts[3].chars().next(), Some('8' | '9' | 'a' | 'b')),
            "{id} has no variant"
        );
    }

    #[test]
    fn two_identifiers_and_two_tokens_differ() {
        assert_ne!(uuid().unwrap_or_default(), uuid().unwrap_or_default());
        assert_ne!(token().unwrap_or_default(), token().unwrap_or_default());
    }

    #[test]
    fn a_token_is_sixty_four_hexadecimal_characters() {
        let token = token().unwrap_or_default();
        assert_eq!(token.len(), TOKEN_BYTES * 2);
        assert!(token.chars().all(|c| c.is_ascii_hexdigit()));
    }
}

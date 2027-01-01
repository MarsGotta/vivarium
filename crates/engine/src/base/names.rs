//! How a name becomes one of a file, and how two names are compared.

use unicode_normalization::UnicodeNormalization;

/// A name in its composed form, which is how every name is compared.
pub(crate) fn nfc(name: &str) -> String {
    name.nfc().collect()
}

pub(crate) fn folder_slug(name: &str) -> String {
    let stem = name
        .split(|c: char| !c.is_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
        .to_lowercase();
    stem[..stem.floor_char_boundary(200)]
        .trim_end_matches('-')
        .to_owned()
}

/// Whether `hash` is the spelling of a SHA-256.
pub(crate) fn is_hash(hash: &str) -> bool {
    hash.len() == 64 && hash.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

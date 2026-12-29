//! The pictures of an output: whoever reads the files gives their bytes, keyed by the path each
//! picture block names.

use std::collections::BTreeMap;

/// The kinds of picture a file of an output can name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PictureKind {
    Jpeg,
    Gif,
}

impl PictureKind {
    pub(super) fn mime(self) -> &'static str {
        match self {
            Self::Jpeg => "image/jpeg",
            Self::Gif => "image/gif",
        }
    }
}

/// One picture, ready for both files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PictureData {
    /// The kind of `data`.
    pub kind: PictureKind,
    /// The file as it is, for the HTML.
    pub data: Vec<u8>,
    /// The same picture as an RGB JPEG, for the PDF.
    pub jpeg: Vec<u8>,
    /// The size of the JPEG, in pixels.
    pub width: u32,
    pub height: u32,
}

/// The pictures of a file, by the path their blocks name.
pub type Pictures = BTreeMap<String, PictureData>;

const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// `bytes` in base64, as a `data:` address holds them.
pub(super) fn base64(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let held = chunk
            .iter()
            .chain([0, 0].iter())
            .take(3)
            .fold(0u32, |held, byte| (held << 8) | u32::from(*byte));
        for at in 0..4 {
            if at <= chunk.len() {
                let digit = (held >> (18 - 6 * at)) & 63;
                out.push(char::from(DIGITS[digit as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::base64;

    #[test]
    fn base64_pads_what_is_left_over() {
        assert_eq!(base64(b"Man"), "TWFu");
        assert_eq!(base64(b"Ma"), "TWE=");
        assert_eq!(base64(b"M"), "TQ==");
        assert_eq!(base64(b""), "");
    }
}

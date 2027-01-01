//! Bytes as text and back.

pub(crate) const ALPHABET: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Standard base64, padded.
pub(crate) fn encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for group in bytes.chunks(3) {
        let n = group.iter().enumerate().fold(0_u32, |sum, (i, byte)| {
            sum | (u32::from(*byte) << (16 - 8 * i))
        });
        for i in 0..4 {
            if i <= group.len() {
                out.push(char::from(ALPHABET[((n >> (18 - 6 * i)) & 63) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// Standard base64, padded; none when the text is not.
pub(crate) fn decode(text: &str) -> Option<Vec<u8>> {
    let text = text.as_bytes();
    if !text.len().is_multiple_of(4) {
        return None;
    }
    let mut out = Vec::with_capacity(text.len() / 4 * 3);
    for quad in text.chunks(4) {
        let mut n = 0_u32;
        let mut real = 0;
        for (i, byte) in quad.iter().enumerate() {
            let value = if *byte == b'=' {
                if i < 2 {
                    return None;
                }
                0
            } else {
                if real != i {
                    return None;
                }
                real += 1;
                u32::try_from(ALPHABET.iter().position(|a| a == byte)?).ok()?
            };
            n |= value << (18 - 6 * i);
        }
        let bytes = n.to_be_bytes();
        out.extend_from_slice(&bytes[1..=real.saturating_sub(1)]);
    }
    Some(out)
}

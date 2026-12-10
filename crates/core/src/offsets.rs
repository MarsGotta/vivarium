//! Positions in Rust are UTF-8 bytes. Native text services and the editor use UTF-16 code units.

fn char_ends(text: &str) -> impl Iterator<Item = (char, usize)> {
    text.char_indices()
        .map(|(byte, ch)| (ch, byte + ch.len_utf8()))
}

fn boundaries(
    chars: impl IntoIterator<Item = (char, usize)>,
) -> impl Iterator<Item = (usize, usize)> {
    let ends = chars.into_iter().scan(0, |units, (ch, byte)| {
        *units += ch.len_utf16();
        Some((byte, *units))
    });
    std::iter::once((0, 0)).chain(ends)
}

/// A single conversion without allocating an index.
pub(crate) fn byte_at_utf16(text: &str, units: usize) -> Option<usize> {
    let (byte, found) = boundaries(char_ends(text)).find(|&(_, at)| at >= units)?;
    (found == units).then_some(byte)
}

pub(crate) fn utf16_len(text: &str) -> u32 {
    u32::try_from(text.encode_utf16().count()).unwrap_or(u32::MAX)
}

/// Character boundaries and their corresponding UTF-16 offsets.
pub struct TextOffsets(Vec<(usize, usize)>);

impl TextOffsets {
    #[must_use]
    pub fn new(text: &str) -> Self {
        Self::from_char_ends(char_ends(text))
    }

    /// Maps the shown text onto a source that may also contain Markdown syntax.
    pub(crate) fn from_char_ends(chars: impl IntoIterator<Item = (char, usize)>) -> Self {
        Self(boundaries(chars).collect())
    }

    /// The byte offset at a character boundary. A split surrogate pair has no byte offset.
    #[must_use]
    pub fn byte_at(&self, units: usize) -> Option<usize> {
        let index = self.0.binary_search_by_key(&units, |&(_, at)| at).ok()?;
        Some(self.0[index].0)
    }

    /// The UTF-16 length of the characters ending at or before this source byte.
    #[must_use]
    pub fn units_at(&self, byte: usize) -> usize {
        let index = self.0.partition_point(|&(end, _)| end <= byte);
        self.0[..index].last().map_or(0, |&(_, at)| at)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn character_boundaries_round_trip_in_mixed_unicode() {
        let samples = ["", "ñ", "ó", "o\u{301}", "—", "🪶", "👩‍💻", "a"];
        for prefix in samples {
            for first in samples {
                for last in samples {
                    let text = format!("{prefix}{first}{last}");
                    let map = TextOffsets::new(&text);
                    for (byte, ch) in text.char_indices() {
                        let units = text[..byte].encode_utf16().count();
                        assert_eq!(map.units_at(byte), units);
                        assert_eq!(map.byte_at(units), Some(byte));
                        assert_eq!(byte_at_utf16(&text, units), Some(byte));
                        if ch.len_utf16() == 2 {
                            assert_eq!(map.byte_at(units + 1), None);
                        }
                    }
                    assert_eq!(map.byte_at(text.encode_utf16().count()), Some(text.len()));
                }
            }
        }
    }
}

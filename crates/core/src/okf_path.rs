//! File paths as an OKF link writes them: a space, a non-ASCII letter or a character a link cannot hold is percent-encoded, a
//! `%XX` that is already one is left as it is, and everything else (the slashes, the dots, a `?` or `#` that follows) stays.

const UNSAFE: &[u8] = b"\"<>`()\\^{}|[]%";

fn hex(byte: u8) -> bool {
    byte.is_ascii_hexdigit()
}

/// The path with what a link cannot hold percent-encoded, as UTF-8. Writing it twice gives the same text.
#[must_use]
pub fn okf_path(path: &str) -> String {
    let bytes = path.as_bytes();
    let mut out = String::with_capacity(path.len());
    for (at, &byte) in bytes.iter().enumerate() {
        let escape = byte == b'%'
            && bytes
                .get(at + 1..at + 3)
                .is_some_and(|pair| pair.iter().all(|b| hex(*b)));
        if escape || (byte.is_ascii_graphic() && !UNSAFE.contains(&byte)) {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::okf_path;

    #[test]
    fn spaces_and_non_ascii_are_encoded_and_the_rest_stays() {
        assert_eq!(
            okf_path("../../archive/Biblia de Ñandú/01 nora.md#parte"),
            "../../archive/Biblia%20de%20%C3%91and%C3%BA/01%20nora.md#parte"
        );
        assert_eq!(okf_path("/roots/places/faro.md"), "/roots/places/faro.md");
    }

    #[test]
    fn what_is_already_encoded_is_left_and_a_bare_percent_is_not() {
        assert_eq!(okf_path("a%20b.md"), "a%20b.md");
        assert_eq!(okf_path("100% (casi).md"), "100%25%20%28casi%29.md");
        let once = okf_path("Muelle viejo.md");
        assert_eq!(okf_path(&once), once);
    }
}

//! What the Mac's dictionary says of a word, as the card of «Consultar» shows it, and the addresses that open the word in
//! Diccionario and in the web. The dictionary gives one run of text: the word it found, how it sounds, what kind of word it is,
//! its senses with a number each and their examples. The card keeps the word and its first sense.

/// A word of the dictionary with its first sense.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DictionaryEntry {
    /// The word the dictionary found, which may be another form of the one asked: «correr» for «corrió».
    pub word: String,
    pub definition: String,
}

/// How far into an entry its first sense may start: past that, a «1» is part of what the entry says.
const SENSE_WITHIN: usize = 80;

/// Reads an entry of the dictionary, asked for `asked`; nothing when it holds no words.
#[must_use]
pub fn dictionary_entry(asked: &str, text: &str) -> Option<DictionaryEntry> {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let (word, rest) = headword(asked, &text)?;
    let rest = without_sound(rest.trim());
    let definition = without_examples(first_sense(rest)).trim();
    (!definition.is_empty()).then(|| DictionaryEntry {
        word: word
            .trim_end_matches(|letter: char| letter.is_numeric())
            .to_owned(),
        definition: definition.to_owned(),
    })
}

/// The word an entry opens with, and what follows it. An entry of several words opens with those that were asked.
fn headword<'a>(asked: &str, text: &'a str) -> Option<(&'a str, &'a str)> {
    let asked_length = asked.chars().count();
    let at = text
        .char_indices()
        .nth(asked_length)
        .map_or(text.len(), |(at, _)| at);
    let (start, rest) = text.split_at(at);
    if start.to_lowercase() == asked.to_lowercase() && (rest.is_empty() || rest.starts_with(' ')) {
        return Some((start, rest));
    }
    let (first, rest) = text.split_once(' ')?;
    Some((first, rest))
}

/// Drops the pronunciation, which the dictionary writes between two bars.
fn without_sound(text: &str) -> &str {
    text.strip_prefix("| ")
        .and_then(|sound| sound.split_once(" | "))
        .map_or(text, |(_, rest)| rest)
}

/// The first of the numbered senses, without its number; the whole entry when it has only one.
fn first_sense(text: &str) -> &str {
    let numbered = text.strip_prefix("1 ").or_else(|| {
        text.split_once(" 1 ")
            .and_then(|(kind, sense)| (kind.chars().count() < SENSE_WITHIN).then_some(sense))
    });
    match numbered {
        Some(sense) => sense.split_once(" 2 ").map_or(sense, |(first, _)| first),
        None => text,
    }
}

/// A sense without its examples, which follow a colon and are parted by bars or bullets.
fn without_examples(text: &str) -> &str {
    let text = text.split(" • ").next().unwrap_or(text);
    let Some((sense, _)) = text.split_once(" | ") else {
        return text;
    };
    sense.split_once(": ").map_or(sense, |(sense, _)| sense)
}

/// The address that opens a word in Diccionario.
#[must_use]
pub fn dictionary_address(word: &str) -> String {
    format!("dict://{}", encoded(word))
}

/// The address that looks a word up in the web, in the browser of the author.
#[must_use]
pub fn web_address(word: &str) -> String {
    format!("https://www.google.com/search?q={}", encoded(word))
}

/// A word as an address holds it: every byte that is not a plain letter, figure or one of `-._~` is written as its number.
fn encoded(word: &str) -> String {
    word.trim()
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                char::from(byte).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(asked: &str, text: &str) -> (String, String) {
        let entry = dictionary_entry(asked, text).unwrap_or_else(|| DictionaryEntry {
            word: String::new(),
            definition: String::new(),
        });
        (entry.word, entry.definition)
    }

    #[test]
    fn a_numbered_entry_gives_its_first_sense_without_the_number() {
        assert_eq!(
            read(
                "farol",
                "farol nombre masculino 1 Caja de cristales con una luz dentro. 2 Luz que guía a un barco."
            ),
            (
                "farol".into(),
                "Caja de cristales con una luz dentro.".into()
            )
        );
    }

    #[test]
    fn the_word_is_the_one_the_dictionary_found() {
        assert_eq!(
            read(
                "corrió",
                "correr verbo intransitivo Desplazarse con pasos largos: echar a correr | corre desbocado"
            ),
            (
                "correr".into(),
                "verbo intransitivo Desplazarse con pasos largos".into()
            )
        );
    }

    #[test]
    fn the_sound_the_bullets_and_the_number_of_a_homograph_are_left_out() {
        assert_eq!(
            read(
                "Mirabelle",
                "mirabelle | ˈmɪrəbɛl | noun a sweet yellow fruit. • the tree that bears mirabelles."
            ),
            ("mirabelle".into(), "noun a sweet yellow fruit.".into())
        );
        assert_eq!(
            read("banco", "banco1 nombre masculino 1 Asiento largo. 2 Mesa."),
            ("banco".into(), "Asiento largo.".into())
        );
    }

    #[test]
    fn an_entry_of_several_words_keeps_them_and_an_empty_one_is_nothing() {
        assert_eq!(
            read("a capela", "a capela locución Sin acompañamiento."),
            ("a capela".into(), "locución Sin acompañamiento.".into())
        );
        assert_eq!(dictionary_entry("luz", "  "), None);
        assert_eq!(dictionary_entry("luz", "luz"), None);
    }

    #[test]
    fn an_address_holds_nothing_but_the_word() {
        assert_eq!(dictionary_address(" cámara "), "dict://c%C3%A1mara");
        assert_eq!(
            web_address("a&b=c/../#x \"y\""),
            "https://www.google.com/search?q=a%26b%3Dc%2F..%2F%23x%20%22y%22"
        );
    }
}

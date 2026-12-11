//! The name of a relationship root, in Spanish.

/// The title of a relationship between two roots: «Nora e Iris», «Theo y Nora».
///
/// The conjunction is «e» before a name that starts with the sound of «i», and «y» otherwise.
#[must_use]
pub fn relation_title(first: &str, second: &str) -> String {
    format!("{} {} {}", first.trim(), conjunction(second), second.trim())
}

fn conjunction(next: &str) -> &'static str {
    let mut letters = next.trim_start().chars().flat_map(char::to_lowercase);
    let first = letters.next();
    let (head, after) = if first == Some('h') {
        (letters.next(), letters.next())
    } else {
        (first, letters.next())
    };
    let is_i = matches!(head, Some('i' | 'í'));
    let diphthong = matches!(after, Some('a' | 'e' | 'o' | 'u' | 'á' | 'é' | 'ó' | 'ú'));
    if is_i && !diphthong { "e" } else { "y" }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_that_starts_with_the_sound_of_i_takes_e() {
        assert_eq!(relation_title("Nora", "Iris"), "Nora e Iris");
        assert_eq!(relation_title("Nora", "Hilda"), "Nora e Hilda");
        assert_eq!(relation_title("Theo", "Íñigo"), "Theo e Íñigo");
    }

    #[test]
    fn other_names_and_diphthongs_take_y() {
        assert_eq!(relation_title("Theo", "Nora Vance"), "Theo y Nora Vance");
        assert_eq!(relation_title("Nora", "Hierro"), "Nora y Hierro");
        assert_eq!(relation_title("Nora", "Ion"), "Nora y Ion");
    }
}

//! Reads the list of retired phrases an author kept outside Vivarium, in whatever shape they kept it.
//!
//! A list can be plain phrases, entries with a phrase and why it was retired, or a mapping from each
//! phrase to its reason. The words that name the parts of an entry come from the kit.

use saphyr::{LoadableYamlNode, Yaml};

use crate::kit::RetiredWords;

/// One retired phrase and what the list says about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RetiredEntry {
    /// The phrase.
    pub phrase: String,
    /// Why it was retired, when the list says.
    pub reason: Option<String>,
    /// The day it was retired, when the list says.
    pub since: Option<String>,
    /// What holds now instead, when the list says.
    pub now: Option<String>,
}

fn text(node: &Yaml<'_>) -> Option<String> {
    let found = node
        .as_str()
        .map(str::to_owned)
        .or_else(|| node.as_integer().map(|number| number.to_string()))?;
    let found = found.split_whitespace().collect::<Vec<_>>().join(" ");
    (!found.is_empty()).then_some(found)
}

fn named<'a, 'b>(node: &'b Yaml<'a>, keys: &[String]) -> Option<&'b Yaml<'a>> {
    let Yaml::Mapping(map) = node else {
        return None;
    };
    keys.iter().find_map(|key| {
        map.iter().find_map(|(name, value)| {
            name.as_str()
                .filter(|name| name.eq_ignore_ascii_case(key))
                .map(|_| value)
        })
    })
}

fn phrases_of(node: &Yaml<'_>) -> Vec<String> {
    match node {
        Yaml::Sequence(items) => items.iter().filter_map(text).collect(),
        other => text(other).into_iter().collect(),
    }
}

fn collect(node: &Yaml<'_>, words: &RetiredWords, out: &mut Vec<RetiredEntry>) {
    match node {
        Yaml::Sequence(items) => items.iter().for_each(|item| collect(item, words, out)),
        Yaml::Mapping(map) => {
            if let Some(phrases) = named(node, &words.phrase_keys) {
                let side = |keys: &[String]| named(node, keys).and_then(text);
                let (reason, since, now) = (
                    side(&words.reason_keys),
                    side(&words.since_keys),
                    side(&words.now_keys),
                );
                for phrase in phrases_of(phrases) {
                    out.push(RetiredEntry {
                        phrase,
                        reason: reason.clone(),
                        since: since.clone(),
                        now: now.clone(),
                    });
                }
                return;
            }
            for (key, value) in map.iter() {
                match value {
                    Yaml::Sequence(_) | Yaml::Mapping(_) => collect(value, words, out),
                    other => {
                        if let Some(phrase) = text(key) {
                            out.push(RetiredEntry {
                                phrase,
                                reason: text(other),
                                since: None,
                                now: None,
                            });
                        }
                    }
                }
            }
        }
        other => {
            if let Some(phrase) = text(other) {
                out.push(RetiredEntry {
                    phrase,
                    reason: None,
                    since: None,
                    now: None,
                });
            }
        }
    }
}

/// Every retired phrase the list holds, in its order and without repeats. A list that is not YAML, or
/// that holds nothing, gives none.
#[must_use]
pub fn read_retired_list(source: &str, words: &RetiredWords) -> Vec<RetiredEntry> {
    let Ok(documents) = Yaml::load_from_str(source) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for document in &documents {
        collect(document, words, &mut found);
    }
    let mut seen = Vec::new();
    found.retain(|entry| {
        let key = entry.phrase.to_lowercase();
        let fresh = !seen.contains(&key);
        seen.push(key);
        fresh
    });
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words() -> RetiredWords {
        RetiredWords {
            files: vec![".continuidad/retirado.yml".to_owned()],
            phrase_keys: vec!["frase".to_owned(), "phrase".to_owned()],
            reason_keys: vec!["motivo".to_owned()],
            since_keys: vec!["desde".to_owned()],
            now_keys: vec!["ahora".to_owned()],
        }
    }

    fn phrases(source: &str) -> Vec<String> {
        read_retired_list(source, &words())
            .into_iter()
            .map(|entry| entry.phrase)
            .collect()
    }

    #[test]
    fn a_plain_list_of_phrases_is_read() {
        assert_eq!(
            phrases("- otra pareja de baile\n- la llave del faro\n"),
            ["otra pareja de baile", "la llave del faro"]
        );
    }

    #[test]
    fn entries_carry_their_reason_day_and_what_holds_now() {
        let source = "- frase: Elise pide otra pareja\n  motivo: Se quitó en la escaleta\n  desde: 2026-12-01\n  ahora: Elise baila con Nora\n";
        let found = read_retired_list(source, &words());
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].reason.as_deref(), Some("Se quitó en la escaleta"));
        assert_eq!(found[0].since.as_deref(), Some("2026-12-01"));
        assert_eq!(found[0].now.as_deref(), Some("Elise baila con Nora"));
    }

    #[test]
    fn an_entry_with_several_phrases_shares_its_reason() {
        let source = "retirado:\n  - frase: [uno, dos]\n    motivo: cambió\n";
        let found = read_retired_list(source, &words());
        assert_eq!(
            found
                .iter()
                .map(|entry| entry.phrase.as_str())
                .collect::<Vec<_>>(),
            ["uno", "dos"]
        );
        assert!(
            found
                .iter()
                .all(|entry| entry.reason.as_deref() == Some("cambió"))
        );
    }

    #[test]
    fn a_mapping_of_phrase_to_reason_is_read_and_repeats_are_dropped() {
        let found = read_retired_list("la barca: ya no existe\nLa Barca: otra vez\n", &words());
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].reason.as_deref(), Some("ya no existe"));
    }

    #[test]
    fn something_that_is_not_a_list_gives_none() {
        assert!(phrases(": : [").is_empty());
        assert!(phrases("").is_empty());
    }
}

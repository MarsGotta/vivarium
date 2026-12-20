//! Reads the list of retired phrases an author kept outside Vivarium, in whatever shape they kept it.
//!
//! A list can be plain phrases, entries with a phrase and why it was retired, or a mapping from each
//! phrase to its reason. The words that name the parts of an entry come from the kit.

use saphyr::{LoadableYamlNode, Yaml};

use crate::kit::{KindWords, RetiredWords};

/// One retired phrase and what the list says about it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RetiredEntry {
    /// The phrase.
    pub phrase: String,
    /// Why it was retired, when the list says.
    pub reason: Option<String>,
    /// The day it was retired, when the list says.
    pub since: Option<String>,
    /// What holds now instead, when the list says.
    pub now: Option<String>,
    /// The kind of notebook entry the list says it is, as it wrote it.
    pub label: Option<String>,
    /// Who the entry is about, when it says what somebody knows (`quien`).
    pub who: Option<String>,
    /// Until when it holds, as the list wrote it (`hasta`).
    pub until: Option<String>,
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
                let (reason, since, now, label) = (
                    side(&words.reason_keys),
                    side(&words.since_keys),
                    side(&words.now_keys),
                    side(&words.kind_keys),
                );
                let (who, until) = (side(&words.who_keys), side(&words.until_keys));
                for phrase in phrases_of(phrases) {
                    out.push(RetiredEntry {
                        phrase,
                        reason: reason.clone(),
                        since: since.clone(),
                        now: now.clone(),
                        label: label.clone(),
                        who: who.clone(),
                        until: until.clone(),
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
                                ..RetiredEntry::default()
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
                    ..RetiredEntry::default()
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

/// The longest a notebook title brought in from a reason should run, in characters.
const TITLE_LIMIT: usize = 64;

/// How far past the limit a quotation may run to stay whole.
const QUOTE_ROOM: usize = 40;

fn is_year(token: &str) -> bool {
    token.len() == 4
        && token.chars().all(|c| c.is_ascii_digit())
        && (token.starts_with('1') || token.starts_with('2'))
}

/// The reason without the attribution that closes it, such as «(Ria, 11 de diciembre de 2026)»: a final
/// parenthesis that holds a year. What the attribution said is the day, which has its own field.
#[must_use]
pub fn without_attribution(reason: &str) -> String {
    let text = reason.trim().trim_end_matches('.').trim_end();
    if let Some(inner_end) = text.strip_suffix(')')
        && let Some(open) = inner_end.rfind('(')
        && inner_end[open..]
            .split(|c: char| !c.is_alphanumeric())
            .any(is_year)
    {
        return text[..open]
            .trim_end()
            .trim_end_matches('.')
            .trim_end()
            .to_owned();
    }
    text.to_owned()
}

/// Cuts `text` before the last opening mark that was never closed, so a title never ends inside one.
fn closed(text: &str) -> &str {
    let mut cut = text;
    for (open, close) in [('(', ')'), ('«', '»')] {
        let opened = cut.matches(open).count();
        let shut = cut.matches(close).count();
        if opened > shut
            && let Some(at) = cut.rfind(open)
        {
            cut = cut[..at].trim_end();
        }
    }
    cut
}

fn whole_words(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_owned();
    }
    let mut end = 0;
    for (at, c) in text.char_indices() {
        if text[..at].chars().count() > limit {
            break;
        }
        if c.is_whitespace() {
            end = at;
        }
    }
    let mut kept = text[..end].trim_end();
    // A quotation that the cut would split is kept whole when it closes soon after.
    if kept.matches('«').count() > kept.matches('»').count()
        && let Some(close) = text[end..].find('»')
    {
        let upto = end + close + '»'.len_utf8();
        if text[..upto].chars().count() <= limit + QUOTE_ROOM {
            kept = &text[..upto];
            if upto == text.len() {
                return kept.to_owned();
            }
        }
    }
    format!("{}…", loose_end(closed(kept)))
}

/// The text without what dangles at its end: punctuation, and short lower-case words such as «de» or «el»
/// that only lead into the next word.
fn loose_end(text: &str) -> &str {
    let mut kept = text.trim_end_matches([',', ';', ':', '-', '(', '«', ' ']);
    while let Some((head, last)) = kept.rsplit_once(' ') {
        let short = last.chars().count() <= 3 && last.chars().all(|c| c.is_lowercase());
        if !short {
            break;
        }
        kept = head.trim_end_matches([',', ';', ':', '-', '(', '«', ' ']);
    }
    kept
}

/// A short, whole title from a reason: its first sentence, without the attribution, and cut at a word
/// boundary with «…» when it is longer than about 64 characters.
#[must_use]
pub fn short_title(reason: &str) -> String {
    short_title_within(reason, TITLE_LIMIT)
}

/// Like [`short_title`], with room for `limit` characters: for telling apart two titles that came out alike.
#[must_use]
pub fn short_title_within(reason: &str, limit: usize) -> String {
    let text = without_attribution(reason);
    let mut depth = 0_i32;
    let mut end = text.len();
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    for (index, (at, c)) in chars.iter().enumerate() {
        match c {
            '«' | '(' => depth += 1,
            '»' | ')' => depth -= 1,
            '.' if depth <= 0
                && chars
                    .get(index + 1)
                    .is_some_and(|(_, next)| next.is_whitespace()) =>
            {
                end = *at;
                break;
            }
            _ => {}
        }
    }
    whole_words(&without_attribution(&text[..end]), limit)
}

/// A title as it should be shown. One the bring-in once cut at 80 characters, mid-word or mid-parenthesis,
/// is shortened at a word boundary; every other title is the author's and is left alone.
#[must_use]
pub fn tidy_title(title: &str) -> String {
    let cut_by_hand =
        title.chars().count() == 80 && !title.ends_with(['.', ')', '»', '!', '?', '…']);
    if !cut_by_hand {
        return title.to_owned();
    }
    let kept = closed(title);
    let was_attribution = kept.len() < title.len();
    let kept = kept.trim_end();
    if was_attribution && kept.chars().count() <= TITLE_LIMIT {
        return kept.to_owned();
    }
    whole_words(kept, TITLE_LIMIT)
}

/// The day a text says in words, such as «11 de diciembre de 2026», as `2026-12-11`. The first one counts.
#[must_use]
pub fn day_in(text: &str, months: &[String]) -> Option<String> {
    let lower = text.to_lowercase();
    let words: Vec<&str> = lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect();
    words.windows(5).find_map(|window| {
        let [day, de, month, de_again, year] = window else {
            return None;
        };
        let month = months
            .iter()
            .position(|name| name.to_lowercase() == *month)?
            + 1;
        let (day, year) = (day.parse::<u32>().ok()?, year.parse::<u32>().ok()?);
        (*de == "de" && *de_again == "de" && (1..=31).contains(&day) && year >= 1000)
            .then(|| format!("{year:04}-{month:02}-{day:02}"))
    })
}

/// Whether `text` (lower case) holds `word` as a whole word, or as the start of one when it ends in `*`.
fn tells(text: &str, word: &str) -> bool {
    let (stem, prefix) = word
        .strip_suffix('*')
        .map_or((word, false), |stem| (stem, true));
    let stem = stem.to_lowercase();
    let word_char = |c: char| c.is_alphanumeric();
    text.match_indices(&stem).any(|(at, found)| {
        let before = text[..at].chars().next_back().is_none_or(|c| !word_char(c));
        let after = text[at + found.len()..]
            .chars()
            .next()
            .is_none_or(|c| !word_char(c));
        before && (prefix || after)
    })
}

fn kind_in(groups: &[KindWords], found: impl Fn(&str) -> bool) -> Option<String> {
    groups
        .iter()
        .find(|group| group.words.iter().any(|word| found(word)))
        .map(|group| group.kind.clone())
}

/// The kind of notebook entry a group of retired phrases that share a reason is. A label the list gave
/// wins; otherwise the words of the reason decide, and an entry that tells nothing is the default kind.
#[must_use]
pub fn classify_retired(members: &[RetiredEntry], words: &RetiredWords) -> String {
    let said = members.iter().find_map(|entry| entry.label.as_deref());
    if let Some(label) = said {
        let label = label.trim().to_lowercase();
        if let Some(kind) = kind_in(&words.kind_labels, |word| word.to_lowercase() == label) {
            return kind;
        }
    }
    let reason = members
        .iter()
        .find_map(|entry| entry.reason.as_deref())
        .unwrap_or_default()
        .to_lowercase();
    kind_in(&words.kind_hints, |word| tells(&reason, word))
        .unwrap_or_else(|| words.default_kind.clone())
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
            ..RetiredWords::default()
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
        let source = "- frase: Edith pide otra pareja\n  motivo: Se quitó en la escaleta\n  desde: 2026-12-01\n  ahora: Edith baila con Nora\n";
        let found = read_retired_list(source, &words());
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].reason.as_deref(), Some("Se quitó en la escaleta"));
        assert_eq!(found[0].since.as_deref(), Some("2026-12-01"));
        assert_eq!(found[0].now.as_deref(), Some("Edith baila con Nora"));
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

    fn kinds() -> RetiredWords {
        let group = |kind: &str, words: &[&str]| KindWords {
            kind: kind.to_owned(),
            words: words.iter().map(|word| (*word).to_owned()).collect(),
        };
        RetiredWords {
            kind_keys: vec!["tipo".to_owned(), "type".to_owned()],
            kind_labels: vec![
                group("decision", &["decisión", "decision"]),
                group("knowledge", &["saber", "knowledge"]),
                group("revision", &["revisión", "revision"]),
            ],
            kind_hints: vec![
                group(
                    "revision",
                    &["rehecha", "retocad*", "se publicó", "densidad"],
                ),
                group(
                    "knowledge",
                    &["no sabe", "sabe que", "no ve", "se entera", "hasta que"],
                ),
            ],
            default_kind: "decision".to_owned(),
            ..words()
        }
    }

    fn kind_of(source: &str) -> String {
        let words = kinds();
        classify_retired(&read_retired_list(source, &words), &words)
    }

    #[test]
    fn an_explicit_label_wins_over_the_words_of_the_reason() {
        assert_eq!(
            kind_of("- frase: a\n  motivo: rehecha por densidad\n  tipo: decisión\n"),
            "decision"
        );
        assert_eq!(
            kind_of("- frase: a\n  motivo: algo\n  tipo: saber\n"),
            "knowledge"
        );
        assert_eq!(
            kind_of("- frase: a\n  motivo: algo\n  type: revision\n"),
            "revision"
        );
    }

    #[test]
    fn the_words_of_the_reason_tell_a_revision_or_what_someone_knows() {
        assert_eq!(
            kind_of("- frase: a\n  motivo: 7 (II) rehecha por densidad\n"),
            "revision"
        );
        assert_eq!(
            kind_of("- frase: a\n  motivo: Retocada la escena\n"),
            "revision"
        );
        assert_eq!(
            kind_of("- frase: a\n  motivo: Aida no sabe nada hasta que Lucinda se lo cuenta\n"),
            "knowledge"
        );
        assert_eq!(
            kind_of("- frase: a\n  motivo: Se publicó el 11 de diciembre\n"),
            "revision"
        );
    }

    #[test]
    fn everything_else_is_a_decision_and_words_match_whole_words() {
        assert_eq!(
            kind_of("- frase: a\n  motivo: Edith ya no pide cambiar de barca\n"),
            "decision"
        );
        assert_eq!(
            kind_of("- frase: a\n  motivo: Ella no vence el miedo\n"),
            "decision"
        );
        assert_eq!(kind_of("- frase: a\n"), "decision");
    }

    #[test]
    fn a_day_said_in_words_is_read() {
        let months: Vec<String> = [
            "enero",
            "febrero",
            "marzo",
            "abril",
            "mayo",
            "junio",
            "julio",
            "agosto",
            "septiembre",
            "octubre",
            "noviembre",
            "diciembre",
        ]
        .iter()
        .map(|month| (*month).to_owned())
        .collect();
        assert_eq!(
            day_in("Quitado (Ria, 11 de diciembre de 2026).", &months).as_deref(),
            Some("2026-12-11")
        );
        assert_eq!(
            day_in("1 de Enero de 2027", &months).as_deref(),
            Some("2027-01-01")
        );
        assert_eq!(day_in("sin fecha, de diciembre", &months), None);
    }

    #[test]
    fn something_that_is_not_a_list_gives_none() {
        assert!(phrases(": : [").is_empty());
        assert!(phrases("").is_empty());
    }

    #[test]
    fn an_entry_says_who_it_is_about_and_until_when() {
        let words = RetiredWords {
            who_keys: vec!["quien".to_owned()],
            until_keys: vec!["hasta".to_owned()],
            ..words()
        };
        let source = "- frase: \"Aida ve la luz verde\"\n  motivo: \"no ve que las siguen\"\n  tipo: saber\n  quien: Aida\n  hasta: \"episodio 6\"\n";
        let entries = read_retired_list(source, &words);
        assert_eq!(entries[0].who.as_deref(), Some("Aida"));
        assert_eq!(entries[0].until.as_deref(), Some("episodio 6"));
    }

    #[test]
    fn the_attribution_that_closes_a_reason_is_dropped_and_other_parentheses_stay() {
        assert_eq!(
            without_attribution(
                "Kelly ya no es la pareja de Edith (Ria, 11 de diciembre de 2026)."
            ),
            "Kelly ya no es la pareja de Edith"
        );
        assert_eq!(
            without_attribution(
                "Charlotte intentó desconectar a Greta (Biblia) (11 de diciembre de 2026)."
            ),
            "Charlotte intentó desconectar a Greta (Biblia)"
        );
        assert_eq!(without_attribution("Sale de 12 (IV)."), "Sale de 12 (IV)");
    }

    #[test]
    fn a_title_is_the_first_sentence_whole_or_cut_at_a_word_with_an_ellipsis() {
        assert_eq!(
            short_title("Explícito sí, crudo no (Ria, 11 de diciembre de 2026). Y algo más."),
            "Explícito sí, crudo no"
        );
        let long = "Lucinda ya no llama a Kelly y a Celine; en 8 (I) le dice a Kelly el «uno, dos, tres» en el muelle";
        let title = short_title(long);
        assert!(title.ends_with('…'), "{title}");
        assert!(title.chars().count() <= 66, "{title}");
        assert!(long.starts_with(title.trim_end_matches('…')), "{title}");
        assert!(
            !title.ends_with(" el…") && !title.ends_with(" a…"),
            "{title}"
        );
    }

    #[test]
    fn a_quotation_is_never_cut_in_two_and_a_parenthesis_is_never_left_open() {
        let quoted = short_title(
            "Sonaba vulgar; pasa a «un escalofrío que le subía desde los tobillos hasta la nuca» (Ria, 11 de diciembre de 2026).",
        );
        assert_eq!(
            quoted,
            "Sonaba vulgar; pasa a «un escalofrío que le subía desde los tobillos hasta la nuca»"
        );
        let open = short_title(
            "Se quitó la parte que contaba lo que pasaba en la casa del faro (la que Ria escribió el lunes) y se rehizo",
        );
        assert!(!open.contains('(') || open.contains(')'), "{open}");
    }

    #[test]
    fn a_title_cut_mid_word_by_an_earlier_bring_in_is_shown_whole() {
        let cut =
            "Los interludios pasan a ser partes numeradas: ahora es 12 (IV), contada por Aida";
        assert_eq!(cut.chars().count(), 80);
        assert_eq!(
            tidy_title(cut),
            "Los interludios pasan a ser partes numeradas: ahora es 12 (IV)…"
        );
        // Cut in the middle of its attribution: the sentence was whole.
        let whole = "La apuesta quedó fuera de la noche del capítulo 8 en el muelle";
        let attribution: String = format!("{whole} (Ria, 11 de diciembre de 2026)")
            .chars()
            .take(80)
            .collect();
        assert_eq!(attribution.chars().count(), 80);
        assert_eq!(tidy_title(&attribution), whole);
        // A title the author wrote, or one that is whole, is left as it is.
        assert_eq!(
            tidy_title("Nora ya no cuenta barcas"),
            "Nora ya no cuenta barcas"
        );
        let theirs = "Una decisión que la autora tituló con una frase larga pero suya y completa, sin cortes";
        assert_eq!(tidy_title(theirs), theirs);
    }
}

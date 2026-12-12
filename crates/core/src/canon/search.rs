//! Searching canon: who said what to whom, and where. Names and words are matched without regard to
//! case or accents.

use unicode_normalization::UnicodeNormalization;

use super::{Canon, Line};
use crate::mentions::fold;

/// What a search asks for; every part given must hold.
#[derive(Debug, Clone, Default)]
pub struct Query {
    /// The names the speaker may go by.
    pub speaker: Vec<String>,
    /// The names the addressee may go by.
    pub addressee: Vec<String>,
    /// Words the line holds, all of them.
    pub words: String,
    /// A scene or an episode, by title or anchor.
    pub scene: String,
}

/// A name or word without case, accents or the marks between words.
#[must_use]
pub fn fold_name(text: &str) -> String {
    let plain: String = fold(text)
        .nfd()
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .collect();
    plain.nfc().collect()
}

/// Whether a label (a speaker as the transcript writes it) is one of `names`: the same name, or one that
/// holds it as whole words («ANA MARÍA» is «Ana»).
fn is_named(label: Option<&str>, names: &[String]) -> bool {
    let Some(label) = label else {
        return false;
    };
    let words = tokens(label);
    names.iter().any(|name| {
        let wanted = tokens(name);
        !wanted.is_empty() && words.windows(wanted.len()).any(|window| window == wanted)
    })
}

fn tokens(text: &str) -> Vec<String> {
    fold_name(text)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect()
}

fn says(text: &str, words: &str) -> bool {
    let text = fold_name(text);
    fold_name(words)
        .split_whitespace()
        .all(|word| text.contains(word))
}

fn in_scene(canon: &Canon, line: &Line, scene: &str) -> bool {
    if scene.trim().is_empty() {
        return true;
    }
    let wanted = fold_name(scene);
    let (episode, own) = canon.place(line);
    [episode, own]
        .into_iter()
        .flatten()
        .any(|found| found.id == scene || fold_name(&found.title).contains(wanted.trim()))
}

/// The lines of a document that answer a query, in order.
#[must_use]
pub fn search<'a>(canon: &'a Canon, query: &Query) -> Vec<&'a Line> {
    canon
        .lines
        .iter()
        .filter(|line| {
            (query.speaker.is_empty() || is_named(line.speaker.as_deref(), &query.speaker))
                && (query.addressee.is_empty()
                    || is_named(line.addressee.as_deref(), &query.addressee))
                && says(&line.text, &query.words)
                && in_scene(canon, line, &query.scene)
        })
        .collect()
}

/// The lines in which one of `names` speaks or is spoken to.
#[must_use]
pub fn lines_of<'a>(canon: &'a Canon, names: &[String]) -> Vec<&'a Line> {
    canon
        .lines
        .iter()
        .filter(|line| {
            is_named(line.speaker.as_deref(), names) || is_named(line.addressee.as_deref(), names)
        })
        .collect()
}

//! Joining what nobody is asked about: comments, conversations and settings as JSON, and the logs that hold one record per line.
//! What both changed in their own way is this device's; the other's stays in the versions. Words of hers are not left there
//! without a word: a comment both reworded keeps the other wording as a reply of its thread, and a conversation both renamed is
//! kept twice, once under each name.

use std::collections::BTreeSet;

use serde_json::{Map, Value};

use super::super::hash;

/// The key that tells one object of a list from another.
const ID: &str = "id";

/// Joins two JSON texts changed from `base`; none when one of them is no JSON. `at` is when the other side wrote.
pub(super) fn json(base: Option<&[u8]>, ours: &[u8], theirs: &[u8], at: u32) -> Option<Vec<u8>> {
    let base = base.and_then(read);
    let (mine, other) = (read(ours)?, read(theirs)?);
    let mut joined = value(base.as_ref(), &mine, &other);
    keep_wordings(&mut joined, [base.as_ref(), Some(&mine), Some(&other)], at);
    let mut bytes = serde_json::to_vec_pretty(&joined).ok()?;
    if ours.ends_with(b"\n") {
        bytes.push(b'\n');
    }
    Some(bytes)
}

fn read(bytes: &[u8]) -> Option<Value> {
    serde_json::from_slice(bytes).ok()
}

/// Where a comment holds words that are rewritten in place.
const WORDING: [&str; 3] = ["text", "rationale", "proposal"];

/// The comment known as `id` in a version.
fn comment<'a>(version: Option<&'a Value>, id: &Value) -> Option<&'a Value> {
    let comments = version?.get("comments")?.as_array()?;
    comments.iter().find(|item| item.get(ID) == Some(id))
}

/// Has each comment both sides reworded, each its own way, hold the other's wording as a reply.
fn keep_wordings(joined: &mut Value, versions: [Option<&Value>; 3], at: u32) {
    let Some(comments) = joined.get_mut("comments").and_then(Value::as_array_mut) else {
        return;
    };
    for item in comments {
        let Some(id) = item.get(ID).cloned() else {
            continue;
        };
        let [base, ours, theirs] = versions.map(|version| comment(version, &id));
        let (Some(ours), Some(theirs)) = (ours, theirs) else {
            continue;
        };
        for key in WORDING {
            let said = |of: &Value| of.get(key).and_then(Value::as_str).map(str::to_owned);
            let before = base.and_then(said);
            let (Some(mine), Some(other)) = (said(ours), said(theirs)) else {
                continue;
            };
            if mine != other && before.as_ref() != Some(&mine) && before.as_ref() != Some(&other) {
                reply(item, theirs, &other, at);
            }
        }
    }
}

/// Adds `text` to the thread of a comment, as the one who wrote it there, unless the thread says it already.
fn reply(item: &mut Value, from: &Value, text: &str, at: u32) {
    let author = from.get("author").cloned();
    let author = author.unwrap_or_else(|| Value::from("author"));
    let at = match at {
        0 => from
            .get("createdAt")
            .cloned()
            .unwrap_or_else(|| moment(0).into()),
        at => moment(at).into(),
    };
    let Some(comment) = item.as_object_mut() else {
        return;
    };
    let thread = comment
        .entry("thread")
        .or_insert_with(|| Value::Array(Vec::new()));
    let Some(thread) = thread.as_array_mut() else {
        return;
    };
    if thread
        .iter()
        .all(|message| message.get("text").and_then(Value::as_str) != Some(text))
    {
        let message = [("author", author), ("text", text.into()), ("at", at)];
        let message = message.map(|(key, value)| (key.to_owned(), value));
        thread.push(Value::Object(message.into_iter().collect()));
    }
}

/// A moment told in seconds, as the app writes one: `2026-12-28T10:42:00Z`.
fn moment(at: u32) -> String {
    let (days, seconds) = (at / 86_400, at % 86_400);
    let (hour, minute, second) = (seconds / 3_600, seconds / 60 % 60, seconds % 60);
    // The civil date of a count of days, with years that start in March.
    let shifted = days + 719_468;
    let (era, of_era) = (shifted / 146_097, shifted % 146_097);
    let year_of_era = (of_era - of_era / 1_460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let march = (5 * of_year + 2) / 153;
    let day = of_year - (153 * march + 2) / 5 + 1;
    let month = if march < 10 { march + 3 } else { march - 9 };
    let year = year_of_era + era * 400 + u32::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

/// A conversation both renamed, each its own way, as the other side has it, to be kept beside: under an id of its own, the same
/// wherever it is made. Its id and what it holds.
pub(super) fn other_name(
    base: Option<&[u8]>,
    ours: &[u8],
    theirs: &[u8],
) -> Option<(String, Vec<u8>)> {
    let mut other = renamed_apart(base, ours, theirs)?;
    let named = other.get("title")?.as_str()?;
    let id = id_from(&format!("{}{named}", other.get(ID)?))?;
    other
        .as_object_mut()?
        .insert(ID.to_owned(), id.clone().into());
    Some((id, serde_json::to_vec_pretty(&other).ok()?))
}

/// The other side's, when each side gave the same thing a title of its own.
fn renamed_apart(base: Option<&[u8]>, ours: &[u8], theirs: &[u8]) -> Option<Value> {
    let title = |of: &Value| of.get("title").and_then(Value::as_str).map(str::to_owned);
    let before = base.and_then(read).as_ref().and_then(title);
    let (mine, other) = (title(&read(ours)?)?, read(theirs)?);
    let named = title(&other)?;
    let one_renamed = before.as_ref() == Some(&mine) || before.as_ref() == Some(&named);
    (mine != named && !one_renamed).then_some(other)
}

/// An id shaped as the app's are, made from `seed`.
fn id_from(seed: &str) -> Option<String> {
    let told = hash(seed.as_bytes());
    let parts = [(0, 8), (8, 12), (12, 16), (16, 20), (20, 32)];
    let parts: Option<Vec<&str>> = parts.iter().map(|&(from, to)| told.get(from..to)).collect();
    Some(parts?.join("-"))
}

fn value(base: Option<&Value>, ours: &Value, theirs: &Value) -> Value {
    if ours == theirs || base == Some(theirs) {
        return ours.clone();
    }
    if base == Some(ours) {
        return theirs.clone();
    }
    match (ours, theirs) {
        (Value::Object(ours), Value::Object(theirs)) => object(base, ours, theirs),
        (Value::Array(ours), Value::Array(theirs)) => list(base, ours, theirs),
        _ => ours.clone(),
    }
}

/// Of one thing two sides have or had, what the joined one holds: one taken out on a side and untouched on the other goes.
fn entry(base: Option<&Value>, ours: Option<&Value>, theirs: Option<&Value>) -> Option<Value> {
    match (ours, theirs) {
        (Some(ours), Some(theirs)) => Some(value(base, ours, theirs)),
        (Some(one), None) | (None, Some(one)) => (base != Some(one)).then(|| one.clone()),
        (None, None) => None,
    }
}

fn object(base: Option<&Value>, ours: &Map<String, Value>, theirs: &Map<String, Value>) -> Value {
    let keys: BTreeSet<&String> = ours.keys().chain(theirs.keys()).collect();
    let joined = keys.into_iter().filter_map(|key| {
        let before = base.and_then(|base| base.get(key));
        entry(before, ours.get(key), theirs.get(key)).map(|value| (key.clone(), value))
    });
    Value::Object(joined.collect())
}

/// What an item of a list is known by: its id, or all it says.
fn known(item: &Value) -> String {
    item.get(ID)
        .map_or_else(|| item.to_string(), Value::to_string)
}

fn list(base: Option<&Value>, ours: &[Value], theirs: &[Value]) -> Value {
    let base = base
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice);
    let find =
        |items: &[Value], wanted: &str| items.iter().find(|item| known(item) == wanted).cloned();
    let mut seen = BTreeSet::new();
    let joined = ours.iter().chain(theirs).filter_map(|item| {
        let id = known(item);
        if !seen.insert(id.clone()) {
            return None;
        }
        let before = find(base, &id);
        entry(
            before.as_ref(),
            find(ours, &id).as_ref(),
            find(theirs, &id).as_ref(),
        )
    });
    Value::Array(joined.collect())
}

/// Joins two logs: this device's lines, then the ones only the other has, each once.
pub(super) fn lines(base: Option<&[u8]>, ours: &[u8], theirs: &[u8]) -> Vec<u8> {
    let split = |bytes: &[u8]| -> Vec<Vec<u8>> {
        bytes
            .split(|byte| *byte == b'\n')
            .filter(|line| !line.is_empty())
            .map(<[u8]>::to_vec)
            .collect()
    };
    let before: BTreeSet<Vec<u8>> = split(base.unwrap_or_default()).into_iter().collect();
    let (ours, theirs) = (split(ours), split(theirs));
    let mine: BTreeSet<&Vec<u8>> = ours.iter().collect();
    let others: BTreeSet<&Vec<u8>> = theirs.iter().collect();
    let kept = ours
        .iter()
        .filter(|line| !before.contains(*line) || others.contains(line));
    let added = theirs
        .iter()
        .filter(|line| !before.contains(*line) && !mine.contains(line));
    kept.chain(added)
        .flat_map(|line| line.iter().copied().chain(*b"\n"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_moment_is_written_as_a_date() {
        assert_eq!(moment(0), "1970-01-01T00:00:00Z");
        assert_eq!(moment(1_798_450_332), "2026-12-28T09:32:12Z");
        assert_eq!(moment(951_782_400), "2000-02-29T00:00:00Z");
    }
}

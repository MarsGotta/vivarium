//! The front matter joined by its keys: two changes to different keys join though they are lines next to each other, and a value is
//! never made of half of one side's and half of the other's.

use super::{Piece, both, items, lines_of, pick};

/// The key a note keeps the moment of its last edit under.
const EDITED: &str = "x-vivarium-edited";

/// The byte order mark and the front matter of a text.
type Head<'a> = (&'a str, &'a str);

/// A key of the front matter with every line that is its own; the lines before the first key have none.
struct Entry<'a> {
    key: &'a str,
    text: String,
}

/// The front matter of a text: its first and last lines, with the keys between them.
struct Front<'a> {
    first: &'a str,
    entries: Vec<Entry<'a>>,
    last: &'a str,
}

pub(super) fn join(base: Head<'_>, ours: Head<'_>, theirs: Head<'_>, by_items: bool) -> Vec<Piece> {
    let mark = pick(base.0, ours.0, theirs.0).unwrap_or_else(|| ours.0.max(theirs.0));
    let mut out = vec![Piece::Same(mark.to_owned())];
    let read = (read(base.1), read(ours.1), read(theirs.1));
    match (pick(base.1, ours.1, theirs.1), read) {
        (Some(front), _) => out.push(Piece::Same(front.to_owned())),
        (None, (Some(base), Some(ours), Some(theirs))) => {
            out.extend(by_keys(&base, &ours, &theirs, by_items));
        }
        (None, _) => out.push(both(
            base.1.to_owned(),
            ours.1.to_owned(),
            theirs.1.to_owned(),
        )),
    }
    out
}

/// The key a line of the front matter starts, when it starts one.
fn key_of(line: &str) -> Option<&str> {
    let (key, _) = line.split_once(':')?;
    let plain = !key.starts_with(|ch: char| ch.is_whitespace() || matches!(ch, '#' | '-'));
    (plain && !key.trim().is_empty()).then(|| key.trim())
}

/// Reads the front matter; none when there is none, or when it names a key twice.
fn read(front: &str) -> Option<Front<'_>> {
    let lines = lines_of(front);
    let (first, rest) = lines.split_first()?;
    let (last, inner) = rest.split_last()?;
    let mut entries = vec![Entry {
        key: "",
        text: String::new(),
    }];
    for &line in inner {
        match key_of(line) {
            Some(key) if entries.iter().any(|entry| entry.key == key) => return None,
            Some(key) => entries.push(Entry {
                key,
                text: line.to_owned(),
            }),
            None => entries.last_mut()?.text.push_str(line),
        }
    }
    Some(Front {
        first,
        entries,
        last,
    })
}

impl<'a> Front<'a> {
    fn text(&self, key: &str) -> &str {
        self.entries
            .iter()
            .find(|entry| entry.key == key)
            .map_or("", |entry| &entry.text)
    }

    fn keys(&self) -> Vec<&'a str> {
        self.entries.iter().map(|entry| entry.key).collect()
    }
}

/// Of two lines that say when a text was edited, the one that says the later moment.
fn later<'a>(one: &'a str, other: &'a str) -> &'a str {
    let moment = |line: &str| {
        let value = line.split_once(':').map_or("", |(_, value)| value);
        crate::base::calendar::instant_of(value.trim().trim_matches(['"', '\'']))
    };
    std::cmp::max_by_key(one, other, |line| (moment(line), *line))
}

fn by_keys(base: &Front<'_>, ours: &Front<'_>, theirs: &Front<'_>, by_items: bool) -> Vec<Piece> {
    let line = |values: [&str; 3]| {
        let [base, ours, theirs] = values;
        Piece::Same(
            pick(base, ours, theirs)
                .unwrap_or_else(|| ours.max(theirs))
                .to_owned(),
        )
    };
    let mut out = vec![line([base.first, ours.first, theirs.first])];
    for key in order(&base.keys(), &ours.keys(), &theirs.keys()) {
        let (b, o, t) = (base.text(key), ours.text(key), theirs.text(key));
        match pick(b, o, t) {
            Some(text) => out.push(Piece::Same(text.to_owned())),
            // When it was last edited is not something she is asked: the later of the two stays.
            None if key == EDITED => out.push(Piece::Same(later(o, t).to_owned())),
            None => out.extend(both_changed([b, o, t], by_items)),
        }
    }
    out.push(line([base.last, ours.last, theirs.last]));
    out
}

/// A key both changed: thing by thing when it lists named ones and that is asked, else whole.
fn both_changed(texts: [&str; 3], by_items: bool) -> Vec<Piece> {
    let by_item = by_items.then(|| items::join(texts)).flatten();
    by_item.unwrap_or_else(|| {
        let [base, ours, theirs] = texts.map(str::to_owned);
        vec![both(base, ours, theirs)]
    })
}

/// The keys of the three in the order the joined front matter has them: the one a side gave them, with the keys the other added after
/// the one each follows there.
pub(super) fn order<'a>(base: &[&'a str], ours: &[&'a str], theirs: &[&'a str]) -> Vec<&'a str> {
    let kept = |side: &[&'a str]| -> Vec<&'a str> {
        side.iter()
            .copied()
            .filter(|key| base.contains(key))
            .collect()
    };
    let in_order = |side: &[&'a str]| {
        let kept = kept(side);
        base.iter().filter(|key| kept.contains(key)).eq(kept.iter())
    };
    let lead = match (in_order(ours), in_order(theirs)) {
        (false, true) => ours,
        (true, false) => theirs,
        _ => base,
    };
    let mut placed: Vec<(usize, usize, &str)> = Vec::new();
    for side in [base, ours, theirs] {
        let (mut after, mut steps) = (0, 0);
        for &key in side {
            if let Some(at) = lead.iter().position(|led| *led == key) {
                (after, steps) = (at, 0);
            } else {
                steps += 1;
                if !placed.iter().any(|(_, _, there)| *there == key) {
                    placed.push((after, steps, key));
                }
            }
        }
    }
    placed.extend(lead.iter().enumerate().map(|(at, key)| (at, 0, *key)));
    placed.sort_unstable();
    placed.into_iter().map(|(_, _, key)| key).collect()
}

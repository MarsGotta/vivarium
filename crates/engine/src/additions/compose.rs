//! The new text of a root for what the author adds to it: only the lines the addition needs change.

use vivarium_core::{
    Data, Holds, PropertyValue, add_property, mark_new, properties_of, put_value, read_front,
};
use vivarium_core::{Document, Fact, NewFact, RootHeader, add_fact, facts, replace_fact, split};

use super::href;
use super::types::{AdditionAs, Resolution};
use crate::error::EngineError;
use crate::kit::AdditionsConfig;
use crate::knowers::{self, KNOWN_BY, SUSPECTS};
use crate::payload::{RootField, RootType};
use crate::roots::{self, OWN_FIELDS, sheet_value, template};

/// Where the words come from.
pub(crate) struct Source<'a> {
    pub(crate) document: Option<&'a str>,
    /// What it is called, «8 (III)».
    pub(crate) label: Option<&'a str>,
    pub(crate) draft: bool,
    pub(crate) from_ai: bool,
    /// Whether the document is a part of the work, from which a fact can change.
    pub(crate) part: bool,
}

impl Source<'_> {
    /// What the footnote of something kept in `root_id` says.
    pub(crate) fn note(&self, root_id: &str, config: &AdditionsConfig) -> String {
        let link = self.document.map(|document| {
            let label = self.label.unwrap_or(document);
            format!("[{label}]({})", href(root_id, document))
        });
        let draft = (self.draft && link.is_some()).then(|| config.draft_note.clone());
        let ai = self.from_ai.then(|| config.ai_note.clone());
        link.into_iter()
            .chain(draft)
            .chain(ai)
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// One addition to a root that exists.
#[derive(Clone, Copy)]
pub(crate) struct Kept<'a> {
    pub(crate) root_id: &'a str,
    /// The root's file as it stands.
    pub(crate) file: &'a str,
    pub(crate) kind: Option<&'a RootType>,
    pub(crate) config: &'a AdditionsConfig,
    pub(crate) from: &'a Source<'a>,
    pub(crate) keep: &'a AdditionAs,
    pub(crate) text: &'a str,
    /// Whether the text is blocks of another file, kept line by line.
    pub(crate) whole: bool,
    pub(crate) resolution: Option<Resolution>,
}

pub(crate) enum Composed {
    /// The file's new text and the field or heading that holds what was added.
    Text(String, String),
    Conflict {
        field: String,
        existing: String,
        existing_from: Option<String>,
        since: Option<String>,
    },
    /// Already there: nothing is written.
    Saved(String),
}

pub(crate) fn compose(kept: &Kept<'_>) -> Result<Composed, EngineError> {
    if kept.resolution != Some(Resolution::Since) {
        return compose_in_either(kept);
    }
    // What the field says now is asked first; saying since when is written in the new format.
    let asked = Kept {
        resolution: None,
        ..*kept
    };
    match compose_in_either(&asked)? {
        Composed::Conflict {
            field, existing, ..
        } => since(kept, &field, &existing),
        other => Ok(other),
    }
}

/// Composes over the old fields, as a root in either format reads.
fn compose_in_either(kept: &Kept<'_>) -> Result<Composed, EngineError> {
    let seen = crate::roots::seen_file(kept.file);
    if *seen == *kept.file {
        return compose_fields(kept);
    }
    Ok(
        match compose_fields(&Kept {
            file: &seen,
            ..*kept
        })? {
            Composed::Text(next, field) => Composed::Text(
                crate::roots::through_old(kept.file, |_| Ok(next), unreadable)?,
                field,
            ),
            other => other,
        },
    )
}

fn compose_fields(kept: &Kept<'_>) -> Result<Composed, EngineError> {
    match kept.keep {
        AdditionAs::Alias => alias(kept),
        AdditionAs::Field { key } => field(kept, key),
        AdditionAs::Quote => Ok(under(kept, &kept.config.quotes_heading, !kept.whole)),
        AdditionAs::Together => Ok(under(kept, &kept.config.together_label, false)),
        AdditionAs::Learns { who, suspects } => learns(kept, who, *suspects),
    }
}

fn unreadable() -> EngineError {
    EngineError::Invalid("the root's header cannot take this".to_owned())
}

fn header(file: &str) -> Result<RootHeader<'_>, EngineError> {
    RootHeader::read(split(file).front).ok_or_else(unreadable)
}

fn with_front(file: &str, front: &str) -> String {
    Document::parse(file.to_owned())
        .with_front(front)
        .source()
        .to_owned()
}

fn same(one: &str, other: &str) -> bool {
    let plain = |text: &str| {
        text.split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .trim_end_matches('.')
            .to_lowercase()
    };
    plain(one) == plain(other)
}

fn alias(kept: &Kept<'_>) -> Result<Composed, EngineError> {
    let words = kept.text.split_whitespace().collect::<Vec<_>>().join(" ");
    if words.is_empty() {
        return Err(EngineError::Invalid("an alias needs a word".to_owned()));
    }
    let header = header(kept.file)?;
    let named = header
        .text("title")
        .into_iter()
        .map(str::to_owned)
        .chain(header.aliases())
        .any(|name| same(&name, &words));
    if named {
        return Ok(Composed::Saved(String::new()));
    }
    let front = header.with_alias(&words).ok_or_else(unreadable)?;
    Ok(Composed::Text(with_front(kept.file, &front), String::new()))
}

fn facts_under(file: &str, heading: &str) -> Vec<Fact> {
    facts(file)
        .into_iter()
        .filter(|fact| {
            vivarium_core::normalize_name(&fact.heading) == vivarium_core::normalize_name(heading)
        })
        .collect()
}

/// Adds the words under `heading`, unless they are already there.
fn under(kept: &Kept<'_>, heading: &str, quoted: bool) -> Composed {
    if facts_under(kept.file, heading)
        .iter()
        .any(|fact| same(&fact.text, kept.text))
    {
        return Composed::Saved(heading.to_owned());
    }
    let note = kept.from.note(kept.root_id, kept.config);
    let added = add_fact(
        kept.file,
        &NewFact {
            heading,
            text: kept.text,
            whole: kept.whole,
            quoted,
            note: &note,
        },
    );
    Composed::Text(added, heading.to_owned())
}

/// What a field says today: in the header, in the data sheet its text opens with, or under its heading.
pub(crate) struct Held {
    pub(crate) label: String,
    pub(crate) value: Option<String>,
    pub(crate) from: Option<String>,
    place: Place,
}

enum Place {
    Header(String),
    Own(usize),
    Sheet,
    Fact(String),
    Nowhere,
}

/// What the author's own field `label` says.
fn own_field(header: &RootHeader<'_>, label: &str) -> Option<(usize, String)> {
    header
        .records(OWN_FIELDS, &["label".to_owned(), "value".to_owned()])
        .into_iter()
        .enumerate()
        .find_map(|(row, cells)| match cells.as_slice() {
            [Some(found), Some(value)] if *found == label => Some((row, (*value).to_owned())),
            _ => None,
        })
}

pub(crate) const OWN_KEY: &str = "own:";

fn stored(file: &str, field: Option<&RootField>, key: &str) -> Option<(String, Place)> {
    let header = header(file).ok()?;
    if let Some(label) = key.strip_prefix(OWN_KEY) {
        return own_field(&header, label).map(|(row, value)| (value, Place::Own(row)));
    }
    let value = header.values(key).join(", ");
    if !value.trim().is_empty() {
        return Some((value, Place::Header(key.to_owned())));
    }
    let sheet = vivarium_core::leading_pairs(split(file).body);
    sheet_value(field?, &sheet).map(|value| (value, Place::Sheet))
}

/// The field `key` of a root of type `kind`: its name and what it says.
pub(crate) fn held(file: &str, kind: Option<&RootType>, key: &str) -> Result<Held, EngineError> {
    let field = kind.and_then(|kind| {
        kind.fields
            .iter()
            .find(|field| field.key == key && !field.structured)
    });
    let label = key
        .strip_prefix(OWN_KEY)
        .map(str::to_owned)
        .or_else(|| field.map(|field| field.label.clone()))
        .ok_or_else(|| EngineError::Invalid("unknown root field".to_owned()))?;
    let fact = facts_under(file, &label).pop();
    Ok(match (stored(file, field, key), fact) {
        (Some((value, place)), _) => Held {
            label,
            value: Some(value),
            from: None,
            place,
        },
        (None, Some(fact)) => Held {
            label,
            value: Some(fact.text),
            from: fact.link.map(|(words, _)| words),
            place: Place::Fact(fact.label),
        },
        (None, None) => Held {
            label,
            value: None,
            from: None,
            place: Place::Nowhere,
        },
    })
}

fn field(kept: &Kept<'_>, key: &str) -> Result<Composed, EngineError> {
    let held = held(kept.file, kept.kind, key)?;
    if facts_under(kept.file, &held.label)
        .iter()
        .any(|fact| same(&fact.text, kept.text))
        || held
            .value
            .as_deref()
            .is_some_and(|value| same(value, kept.text))
    {
        return Ok(Composed::Saved(held.label));
    }
    let single = key.starts_with(OWN_KEY) || kept.config.single_fields.iter().any(|one| one == key);
    match (&held.value, kept.resolution) {
        (Some(existing), None) if single => Ok(Composed::Conflict {
            existing: existing.clone(),
            since: kept
                .from
                .label
                .filter(|_| kept.from.part)
                .map(str::to_owned),
            existing_from: held.from,
            field: held.label,
        }),
        (Some(_), Some(Resolution::Replace)) => replace(kept, held),
        _ => Ok(under(kept, &held.label, false)),
    }
}

/// Puts the words where the field said the old ones. The old ones stay in the file's history.
fn replace(kept: &Kept<'_>, held: Held) -> Result<Composed, EngineError> {
    let words = kept.text.split_whitespace().collect::<Vec<_>>().join(" ");
    let next = match &held.place {
        Place::Header(key) => {
            let front = header(kept.file)?.with_text(key, &words);
            Some(with_front(kept.file, &front.ok_or_else(unreadable)?))
        }
        Place::Own(row) => {
            let columns = ["label".to_owned(), "value".to_owned()];
            let front =
                header(kept.file)?.with_record(OWN_FIELDS, *row, &columns, &[None, Some(words)]);
            Some(with_front(kept.file, &front.ok_or_else(unreadable)?))
        }
        Place::Fact(label) => {
            let note = kept.from.note(kept.root_id, kept.config);
            replace_fact(kept.file, label, kept.text, &note)
        }
        Place::Sheet => held
            .value
            .as_deref()
            .map(|old| replace_in_sheet(kept.file, &held.label, old, &words)),
        Place::Nowhere => None,
    };
    Ok(match next {
        Some(next) => Composed::Text(next, held.label),
        None => under(kept, &held.label, false),
    })
}

/// The words hold from their part on, and what the field said until there. Only the new format
/// says since when, so the root is turned.
fn since(kept: &Kept<'_>, name: &str, existing: &str) -> Result<Composed, EngineError> {
    let part = kept
        .from
        .document
        .filter(|_| kept.from.part)
        .ok_or_else(|| EngineError::Invalid("the words come from no part".to_owned()))?;
    let file = roots::turned(kept.file);
    let mut front = mark_new(split(&file).front);
    front = add_property(&front, name, &Holds::Text).unwrap_or(front);
    let said = |value: &str, since: Option<String>| PropertyValue {
        value: Data::text(&value.split_whitespace().collect::<Vec<_>>().join(" ")),
        since,
        source: None,
        of: None,
        who: None,
        planned: None,
        believes: None,
        extra: Vec::new(),
    };
    if unsaid(&front, name) {
        front = put_value(&front, name, &said(existing, None)).ok_or_else(unreadable)?;
    }
    let from = Some(href(kept.root_id, part));
    front = put_value(&front, name, &said(kept.text, from)).ok_or_else(unreadable)?;
    Ok(Composed::Text(with_front(&file, &front), name.to_owned()))
}

/// Whether the property says nothing yet: what the field said was in the text.
fn unsaid(front: &str, name: &str) -> bool {
    read_front(front).is_some_and(|data| {
        properties_of(&data)
            .iter()
            .any(|one| same(&one.name, name) && one.values.is_empty())
    })
}

/// The data sheet's line of the field, with the new words in the place of the old.
fn replace_in_sheet(file: &str, label: &str, old: &str, new: &str) -> String {
    let body = split(file).body;
    let front = &file[..file.len() - body.len()];
    let lower = label.to_lowercase();
    let mut done = false;
    let body: String = body
        .split_inclusive('\n')
        .map(|line| {
            let takes = !done && line.contains(old) && line.to_lowercase().contains(&lower);
            done |= takes;
            if takes {
                line.replacen(old, new, 1)
            } else {
                line.to_owned()
            }
        })
        .collect();
    format!("{front}{body}")
}

/// Writes that someone learns it, or suspects it, here: the header's line and the sentence.
fn learns(kept: &Kept<'_>, who: &str, suspects: bool) -> Result<Composed, EngineError> {
    let label = kept
        .kind
        .and_then(|kind| kind.fields.iter().find(|field| field.key == KNOWN_BY))
        .map(|field| field.label.clone())
        .ok_or_else(|| EngineError::Invalid("the root keeps nobody who knows it".to_owned()))?;
    let who = href(kept.root_id, who);
    let since = kept.from.document.map_or_else(
        || knowers::ALWAYS.to_owned(),
        |branch| href(kept.root_id, branch),
    );
    let header = header(kept.file)?;
    let entries = knowers::entries(&header, KNOWN_BY);
    if entries
        .iter()
        .any(|line| line.who == who && line.since == Some(&since) && line.suspects == suspects)
    {
        return Ok(Composed::Saved(label));
    }
    let rows = header.records(KNOWN_BY, &knowers::columns()).len();
    let certainty = suspects.then(|| SUSPECTS.to_owned());
    let front = header
        .with_block_record(
            KNOWN_BY,
            rows,
            &knowers::columns(),
            &[Some(who), Some(since), certainty],
        )
        .ok_or_else(unreadable)?;
    let file = with_front(kept.file, &front);
    let next = under(
        &Kept {
            file: &file,
            ..*kept
        },
        &label,
        false,
    );
    Ok(match next {
        Composed::Saved(_) => Composed::Text(file, label),
        other => other,
    })
}

/// What a new root made from words holds.
pub(crate) struct NewRoot<'a> {
    pub(crate) kind: &'a RootType,
    pub(crate) name: &'a str,
    pub(crate) alias: Option<&'a str>,
    /// The block kept whole, when the words are its caption.
    pub(crate) block: Option<&'a str>,
    pub(crate) date: &'a str,
}

/// The whole text of a new root: born a draft when its source is one, with that source.
pub(crate) fn new_root(
    root: &NewRoot<'_>,
    from: &Source<'_>,
    config: &AdditionsConfig,
) -> Result<String, EngineError> {
    let mut text = template(root.kind, root.name, root.date);
    // A path that stands where the new file will: a link from it is written the same.
    let stands = format!("roots/{}/new.md", root.kind.folder);
    let mut front = split(&text).front.to_owned();
    if !from.draft {
        front = RootHeader::read(&front)
            .and_then(|header| header.firmed())
            .ok_or_else(unreadable)?;
    }
    if let Some(alias) = root.alias {
        front = RootHeader::read(&front)
            .and_then(|header| header.with_alias(alias))
            .ok_or_else(unreadable)?;
    }
    if let Some(document) = from.document {
        let columns = ["resource".to_owned()];
        front = RootHeader::read(&front)
            .and_then(|header| {
                let rows = header.records("sources", &columns).len();
                header.with_record("sources", rows, &columns, &[Some(href(&stands, document))])
            })
            .ok_or_else(unreadable)?;
    }
    text = with_front(&text, &front);
    if let Some(block) = root.block {
        let note = from.note(&stands, config);
        text = add_fact(
            &text,
            &NewFact {
                heading: &config.quotes_heading,
                text: block,
                whole: true,
                quoted: false,
                note: &note,
            },
        );
    }
    Ok(text)
}

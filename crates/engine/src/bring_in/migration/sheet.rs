//! What the data sheet a root's text opens with («Edad: 18 años») gives the header of its card: the
//! plan reads it from the bible and the writing of the root from the text it is made of.

use vivarium_core::quote;

use crate::kit::payload::{RootField, RootType};
use crate::kit::{self, KitData};
use crate::roots::OWN_FIELDS;

/// The fields of a root's card that the data sheet its text opens with already answers («Edad: 18 años»):
/// one header line for each, so the card shows them. The text itself is kept as it is.
pub(super) fn sheet_lines(kit_id: &str, kind: &str, text: &str) -> Vec<String> {
    let Some(root_type) = kit::kit_data(kit_id).and_then(|data| {
        data.root_types
            .iter()
            .find(|root_type| root_type.id == kind)
    }) else {
        return Vec::new();
    };
    let sheet = vivarium_core::leading_pairs(text);
    root_type
        .fields
        .iter()
        .filter(|field| !field.structured)
        .filter_map(|field| {
            let pair = sheet.iter().find(|pair| named_as(field, &pair.key))?;
            Some(format!("{}: {}", field.key, quote(&pair.value)))
        })
        .collect()
}

/// Whether a field of the kit bears the very name a key of a data sheet gives: the author's own words for a field are kept
/// as hers («Lo que quiere» stays «Lo que quiere»), and only the kit's own name fills the kit's field.
fn named_as(field: &RootField, key: &str) -> bool {
    vivarium_core::normalize_name(&field.label) == vivarium_core::normalize_name(key)
}

/// A root type as a kit defines it: the kit the work was brought in with, else the first kit that knows the type.
fn kind_type(kit: &str, kind: &str) -> Option<&'static RootType> {
    let of = |data: &'static KitData| {
        data.root_types
            .iter()
            .find(|root_type| root_type.id == kind)
    };
    kit::kit_data(kit)
        .and_then(of)
        .or_else(|| kit::registry().iter().find_map(of))
}

/// The front matter a data sheet in a root's text gives it, and the text without what went there: a row a field of
/// the kit answers to goes to that field, and the rest are the author's own fields, each with her words for it. A row
/// that says another thing under a name already given is a field of its own. No row that became a field stays in the
/// text, but an analysis table («| Clave | En Nora |») is text and stays (the author's decision of 20 December 2026:
/// one source for each fact).
pub(super) fn sheet_front(
    kit: &str,
    kind: &str,
    planned: &[String],
    prose: &str,
) -> (Vec<String>, String) {
    let root_type = kind_type(kit, kind);
    let Some(taken) = vivarium_core::take_sheet(prose) else {
        return (Vec::new(), prose.to_owned());
    };
    let fields = root_type.map_or(&[][..], |root_type| root_type.fields.as_slice());
    let mut front: Vec<String> = Vec::new();
    let mut own = Vec::new();
    let mut names = Vec::new();
    for (at, pair) in taken.pairs.iter().enumerate() {
        if taken.pairs[..at].contains(pair) {
            continue;
        }
        let field = fields
            .iter()
            .find(|field| !field.structured && named_as(field, &pair.key));
        if let Some(field) = field {
            names.push(vivarium_core::normalize_name(&field.label));
            let key = format!("{}:", field.key);
            match planned
                .iter()
                .chain(&front)
                .find(|line| line.starts_with(&key))
            {
                None => {
                    front.push(format!("{key} {}", quote(&pair.value)));
                    continue;
                }
                Some(given) if says(given, &key, &pair.value) => continue,
                Some(_) => {}
            }
        }
        let name = free_name(&names, &pair.key);
        names.push(vivarium_core::normalize_name(&name));
        let (name, value) = (quote(&name), quote(&pair.value));
        own.push(format!("  - label: {name}\n    value: {value}"));
    }
    if !own.is_empty() {
        front.push(format!("{}:\n{}", OWN_FIELDS, own.join("\n")));
    }
    (front, taken.body)
}

/// Whether the header line of `key` says this value, as written or without its emphasis.
fn says(line: &str, key: &str, value: &str) -> bool {
    let plain = value.replace(['*', '_'], "");
    [value, plain.trim()]
        .iter()
        .any(|value| line == format!("{key} {}", quote(value)))
}

/// Her word for a field of her own, numbered when the name is taken: two of one name are one property, and the
/// second could not be turned into it.
fn free_name(taken: &[String], key: &str) -> String {
    std::iter::once(key.to_owned())
        .chain((2..=taken.len() + 1).map(|number| format!("{key} ({number})")))
        .find(|name| !taken.contains(&vivarium_core::normalize_name(name)))
        .unwrap_or_else(|| key.to_owned())
}

//! What the author set to never go to the team, taken out of everything the story's reads derive from the
//! roots: who knows what, the threads, the timeline, the decisions about it.

use std::collections::BTreeSet;

use serde_json::Value;

use crate::roots;
use crate::store::Directory;

/// The ids of the roots that never go.
pub(super) fn ids(work: &Directory) -> BTreeSet<String> {
    kept_back(work).map(|source| source.id).collect()
}

/// Their names, for what names a root without its id.
pub(super) fn names(work: &Directory) -> BTreeSet<String> {
    kept_back(work).map(|source| source.name).collect()
}

fn kept_back(work: &Directory) -> impl Iterator<Item = roots::RootSource> {
    let all = roots::root_sources(work).into_iter();
    all.filter(|source| roots::withheld(&source.source))
}

/// Takes out of `value` every item that is about a root in `never`: one that names it by its id.
pub(super) fn take_out(value: &mut Value, never: &BTreeSet<String>) {
    if never.is_empty() {
        return;
    }
    match value {
        Value::Array(items) => {
            items.retain(|item| !is_about(item, never));
            items.iter_mut().for_each(|item| take_out(item, never));
        }
        Value::Object(fields) => {
            for field in fields.values_mut() {
                if field.is_object() && is_about(field, never) {
                    *field = Value::Null;
                } else {
                    take_out(field, never);
                }
            }
        }
        _ => {}
    }
}

/// Whether an item names one of the roots by its id: it is that id, or one of its own fields is.
pub(super) fn is_about(item: &Value, never: &BTreeSet<String>) -> bool {
    let names = |value: &Value| {
        value
            .as_str()
            .is_some_and(|text| never.contains(text.trim_start_matches('/')))
    };
    names(item)
        || item
            .as_object()
            .is_some_and(|fields| fields.values().any(names))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn everything_about_a_root_kept_back_is_taken_out_and_the_rest_stays() {
        let never = BTreeSet::from(["roots/objects/diario.md".to_owned()]);
        let mut value = json!({
            "open": [
                { "id": "roots/objects/diario.md", "opened": "Lo que calla." },
                { "id": "roots/objects/note.md", "seenWith": ["roots/objects/diario.md", "roots/places/pier.md"] },
            ],
            "last": { "root": "/roots/objects/diario.md", "text": "Lo que calla." },
            "text": "El diario se queda en casa.",
        });
        take_out(&mut value, &never);
        assert_eq!(
            value,
            json!({
                "open": [{ "id": "roots/objects/note.md", "seenWith": ["roots/places/pier.md"] }],
                "last": null,
                "text": "El diario se queda en casa.",
            })
        );
    }
}

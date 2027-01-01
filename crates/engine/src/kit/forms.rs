//! The forms a work of a kit may take.

use std::borrow::Cow;
use std::path::Path;

use serde::Deserialize;
use vivarium_core::Kit;

use crate::kit::choice::WorkForm;
use crate::kit::files::KitFiles;
use crate::kit::{file_by_id, file_of};

/// The form the work's `index.md` names, when it names one.
pub(crate) fn work_form(work: &Path) -> Option<String> {
    KitFiles::new(work).form()
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct FormFile {
    #[serde(flatten)]
    pub(super) choice: WorkForm,
    /// The form in a word, for the line of a tree in the library, when the label is longer.
    #[serde(default)]
    pub(super) short: Option<String>,
    pub(super) top_types: Vec<String>,
    pub(super) publishes: bool,
    /// Whether the work comes out in installments, one publication after another: only then has it a calendar.
    #[serde(default)]
    pub(super) installments: bool,
}

/// The form a work of the kit `kit` made of a folder of texts starts with: the kit's default.
pub(crate) fn collection_form(kit: &str) -> Option<String> {
    file_by_id(kit).map(|file| file.default_form.clone())
}

/// The form of the kit `kit` that holds one text and nothing else: the one with a single top type.
pub(crate) fn single_form(kit: &str) -> Option<String> {
    file_by_id(kit)?
        .forms
        .iter()
        .find(|form| form.top_types.len() == 1)
        .map(|form| form.choice.id.clone())
}

/// The name of the form `form` of the kit `kit` as the line of a tree says it.
pub(crate) fn form_name(kit: &str, form: &str) -> Option<String> {
    file_by_id(kit)?
        .forms
        .iter()
        .find(|choice| choice.choice.id == form)
        .map(|found| found.short.as_ref().unwrap_or(&found.choice.label).clone())
}

/// The kit as a form shapes it: the types it suggests at the top, and whether the work publishes
/// node by node. The form never removes a type: every node of the work keeps the type it says.
pub(crate) fn for_form<'a>(kit: &'a Kit, form: &str) -> Cow<'a, Kit> {
    let Some(choice) =
        file_of(kit).and_then(|file| file.forms.iter().find(|choice| choice.choice.id == form))
    else {
        return Cow::Borrowed(kit);
    };
    let mut shaped = kit.clone();
    shaped.top_types.clone_from(&choice.top_types);
    shaped.publishes = choice.publishes;
    if !choice.publishes {
        for kind in &mut shaped.types {
            kind.publishable = false;
        }
    }
    Cow::Owned(shaped)
}

pub(super) fn forms_default_top(forms: &[FormFile], default: &str) -> Vec<String> {
    forms
        .iter()
        .find(|form| form.choice.id == default)
        .map(|form| form.top_types.clone())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_library_says_a_form_in_one_word_where_its_kit_has_one() {
        let said = |kit, form| form_name(kit, form);
        assert_eq!(
            said("long-form-narrative", "serial").as_deref(),
            Some("Serie")
        );
        assert_eq!(
            said("long-form-narrative", "novel").as_deref(),
            Some("Novela")
        );
        let collection = said("short-prose", "collection");
        assert_eq!(collection.as_deref(), Some("Colección de textos"));
    }
}

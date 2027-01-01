//! What a root held open shows on its card: its fields, the author's own ones and the names of what they point at.

use std::path::{Path, PathBuf};

use vivarium_core::{RootHeader, split};

use super::OpenRoot;
use super::paths::reference_path;
use super::summary::{named, summary};
use crate::base::locks::lock;
use crate::kit::payload::{RootField, RootType};
use crate::roots::payload::{RootCell, RootSummary, RootValue, RootView};
use crate::roots::{RootFault, RootMedia};
use crate::store;
use crate::store::layout::{self, DIRECTORY, concept};
use crate::text::blocks::blocks_of;
use crate::tree::Locations;

/// Where a bring-in keeps the originals a work was made of.
const ARCHIVE: &str = "archive";

/// The author's own fields: the rows of her data sheet that no field of the kit answers to, each with the
/// words she gave it, as a list of `label` and `value`.
pub(crate) const OWN_FIELDS: &str = "x-vivarium-fields";
pub(super) const OWN_COLUMNS: [&str; 2] = ["label", "value"];

impl OpenRoot {
    pub(crate) fn view(&self, types: &[RootType]) -> RootView {
        self.view_of(types, crate::roots::seen(self.document.front()))
    }

    fn view_of(&self, types: &[RootType], front: std::borrow::Cow<'_, str>) -> RootView {
        let header = self.header_of(&front);
        let mut summary = summary(&self.id, header.as_ref(), types, self.revision.clone());
        if summary.malformed {
            summary.name = named(&summary.name, self.document.source());
        }
        let fields = header.as_ref().map_or_else(Vec::new, |header| {
            let mut fields = self.fields(&summary, header, types);
            fields.extend(own_fields(header));
            fields
        });
        let replaces = header
            .as_ref()
            .map_or_else(Vec::new, |header| self.replaced(header));
        let unreadable = summary.malformed.then(|| self.text_alone().to_owned());
        let fault = summary.malformed.then(|| self.fault()).flatten();
        let sheet = types
            .iter()
            .find(|kind| kind.id == summary.type_id)
            .is_some_and(|kind| self.sheet_covers(kind));
        RootView {
            summary,
            fields,
            revision: self.revision.clone(),
            given: self.given.clone(),
            blocks: if unreadable.is_none() {
                blocks_of(&self.document)
            } else {
                Vec::new()
            },
            status: header.as_ref().map(|header| header.status().to_owned()),
            alias_editable: header.as_ref().is_some_and(RootHeader::can_append_alias),
            unreadable,
            fault,
            verified_at: header.as_ref().and_then(verified_at),
            sheet,
            replaces,
            media: header.as_ref().map_or_else(Default::default, RootMedia::of),
        }
    }

    /// The originals the root replaces: its sources inside the work's archive, relative to the archive.
    pub(super) fn replaced(&self, header: &RootHeader<'_>) -> Vec<String> {
        header
            .records("sources", &["resource".to_owned()])
            .into_iter()
            .filter_map(|cells| cells.first().copied().flatten())
            .filter_map(|value| reference_path(&self.id, value))
            .filter_map(|path| {
                path.strip_prefix(ARCHIVE)
                    .ok()
                    .and_then(Path::to_str)
                    .filter(|rest| !rest.is_empty())
                    .map(str::to_owned)
            })
            .collect()
    }

    /// Whether the data sheet the text opens with gives at least one field of the kind its value.
    fn sheet_covers(&self, kind: &RootType) -> bool {
        let sheet = vivarium_core::leading_pairs(split(self.document.source()).body);
        kind.fields
            .iter()
            .any(|field| !field.structured && sheet_value(field, &sheet).is_some())
    }

    /// Its text without the header, which cannot be used.
    fn text_alone(&self) -> &str {
        let parts = split(self.document.source());
        if parts.front.is_empty() {
            parts.body
        } else {
            parts.body.trim_start_matches(['\n', '\r'])
        }
    }

    pub(super) fn fault(&self) -> Option<RootFault> {
        if self.invalid_utf8 {
            return Some(RootFault::Unreadable);
        }
        RootHeader::fault(self.document.front()).map(RootFault::from)
    }

    pub(super) fn fields(
        &self,
        summary: &RootSummary,
        header: &RootHeader<'_>,
        types: &[RootType],
    ) -> Vec<RootValue> {
        let Some(kind) = types.iter().find(|kind| kind.id == summary.type_id) else {
            return Vec::new();
        };
        let sheet = vivarium_core::leading_pairs(split(self.document.source()).body);
        kind.fields
            .iter()
            .map(|field| {
                let values = if field.structured {
                    Vec::new()
                } else {
                    header.values(&field.key)
                };
                let said = if values.is_empty() && !field.structured {
                    sheet_value(field, &sheet)
                } else {
                    None
                };
                RootValue {
                    editable: said.is_none()
                        && if field.structured {
                            field.editable && header.can_append(&field.key)
                        } else {
                            header.can_edit_text(&field.key)
                        },
                    from_text: said.is_some(),
                    values: said.map_or(values, |value| vec![value]),
                    records: self.field_records(header, field),
                    field: field.clone(),
                    own: None,
                }
            })
            .collect()
    }

    fn field_records(&self, header: &RootHeader<'_>, field: &RootField) -> Vec<Vec<RootCell>> {
        if !field.structured {
            return Vec::new();
        }
        header
            .records(&field.key, &field.columns)
            .into_iter()
            .enumerate()
            .map(|(index, row)| {
                row.into_iter()
                    .enumerate()
                    .map(|(column, value)| RootCell {
                        value: value.map(str::to_owned),
                        label: value.map_or_else(String::new, |value| {
                            self.reference_name(value)
                                .unwrap_or_else(|| value.to_owned())
                        }),
                        editable: field.editable
                            && header.can_edit_cell(
                                &field.key,
                                index,
                                field.columns.get(column).map(String::as_str),
                            ),
                    })
                    .collect()
            })
            .collect()
    }

    pub(super) fn reference_name(&self, value: &str) -> Option<String> {
        let relative = reference_path(&self.id, value)?;
        if !concept(&relative)
            || !relative.starts_with(DIRECTORY) && !relative.starts_with("branches")
        {
            return None;
        }
        let Some(names) = &self.names else {
            return self.name_at(&relative);
        };
        if let Some(name) = lock(names).get(&relative) {
            return name.clone();
        }
        let name = self.name_at(&relative);
        lock(names).insert(relative, name.clone());
        name
    }

    /// The title the file at `relative` gives itself: the root that now stands for it, or the branch there.
    fn name_at(&self, relative: &Path) -> Option<String> {
        if relative.starts_with(DIRECTORY) {
            return Self::read(&self.work, relative.to_str()?).ok()?.title();
        }
        self.branch_reference_name(relative)
    }

    pub(super) fn title(&self) -> Option<String> {
        self.header()?.text("title").map(str::to_owned)
    }

    fn branch_reference_name(&self, relative: &Path) -> Option<String> {
        let directory = store::Directory::open(&self.work).ok()?;
        let bytes = match directory.read(relative) {
            Ok(bytes) => bytes,
            Err(_) => directory.read(&self.moved_reference(relative)?).ok()?,
        };
        let source = String::from_utf8(bytes).ok()?;
        RootHeader::read(split(&source).front)?
            .text("title")
            .map(str::to_owned)
    }

    fn moved_reference(&self, relative: &Path) -> Option<PathBuf> {
        let id = relative.to_str().filter(|id| layout::valid_id(id))?;
        let directory = store::Directory::open(&self.work).ok()?;
        let locations = Locations::read(&directory).ok()?;
        Some(PathBuf::from(locations.current(id)))
    }
}

/// The day the author confirmed the root, when they did: what the AI proposed and they accepted.
fn verified_at(header: &RootHeader<'_>) -> Option<String> {
    header
        .verified()
        .filter(|(by, _)| *by == "human:author")
        .map(|(_, at)| at.to_owned())
}

/// The columns of the author's own fields, as a structured field says its columns.
pub(super) fn own_columns() -> Vec<String> {
    OWN_COLUMNS.map(str::to_owned).to_vec()
}

/// The author's own fields, after the kit's: one row for each item of her list, named with her words. Each
/// value is edited in its place; a row without a name is not shown.
pub(super) fn own_fields(header: &RootHeader<'_>) -> Vec<RootValue> {
    let columns = own_columns();
    header
        .records(OWN_FIELDS, &columns)
        .into_iter()
        .enumerate()
        .filter_map(|(row, cells)| {
            let label = cells.first().copied().flatten()?.trim();
            let value = cells.get(1).copied().flatten().unwrap_or_default();
            (!label.is_empty()).then(|| RootValue {
                field: RootField {
                    key: OWN_FIELDS.to_owned(),
                    label: label.to_owned(),
                    hint: String::new(),
                    structured: false,
                    editable: true,
                    columns: columns.clone(),
                    column_labels: Vec::new(),
                    references: Vec::new(),
                    separator: None,
                    words: Vec::new(),
                    property: None,
                    old: None,
                    holds: None,
                },
                values: (!value.is_empty())
                    .then(|| value.to_owned())
                    .into_iter()
                    .collect(),
                records: Vec::new(),
                editable: header.can_edit_cell(OWN_FIELDS, row, Some(OWN_COLUMNS[1])),
                from_text: false,
                own: Some(row),
            })
        })
        .collect()
}

/// The pair of the data sheet at the top of the root's text that answers for a field: the one whose key is
/// the field's label or one of its other names.
pub(crate) fn sheet_pair<'a>(
    field: &RootField,
    sheet: &'a [vivarium_core::SheetPair],
) -> Option<&'a vivarium_core::SheetPair> {
    let names: Vec<String> = std::iter::once(&field.label)
        .chain(&field.words)
        .map(|name| vivarium_core::normalize_name(name))
        .collect();
    sheet
        .iter()
        .find(|pair| names.contains(&vivarium_core::normalize_name(&pair.key)))
}

fn sheet_value(field: &RootField, sheet: &[vivarium_core::SheetPair]) -> Option<String> {
    sheet_pair(field, sheet).map(|pair| pair.value.clone())
}

#[cfg(test)]
mod tests {

    use super::*;
    use crate::base::error::EngineError;
    use crate::kit;
    use crate::kit::default_kit;
    use crate::store::Store;
    use std::fs;

    #[test]
    fn a_table_at_the_top_of_the_text_fills_the_empty_fields_without_touching_it()
    -> Result<(), EngineError> {
        let work = tempfile::tempdir()?;
        let types = default_kit()?.root_types;
        let id = "roots/characters/nora-vance.md";
        let path = work.path().join(id);
        let source = "---\ntype: Character\ntitle: Nora Vance\nx-vivarium-role: Quien busca\n---\n\n| Campo | Dato |\n| --- | --- |\n| Edad | 18 años, último curso |\n| Rol | Otra cosa |\n| Qué quiere | Que Iris se quede |\n\nEmpieza la temporada.\n";
        store::create_dir(&work.path().join("roots/characters"))?;
        Store::default().create(&path, source.as_bytes())?;
        let view = OpenRoot::read(work.path(), id)?.view(&types);
        let row = |key: &str| view.fields.iter().find(|row| row.field.key == key);
        let shown =
            |key: &str| row(key).map(|row| (row.values.clone(), row.from_text, row.editable));
        assert_eq!(
            shown("x-vivarium-age"),
            Some((vec!["18 años, último curso".to_owned()], true, false))
        );
        assert_eq!(
            shown("x-vivarium-desire"),
            Some((vec!["Que Iris se quede".to_owned()], true, false))
        );
        // A value the header already has wins, and stays editable.
        assert_eq!(
            shown("x-vivarium-role"),
            Some((vec!["Quien busca".to_owned()], false, true))
        );
        assert!(view.sheet, "the page may fold the sheet away");
        assert_eq!(fs::read_to_string(path)?, source);
        Ok(())
    }

    /// roots-sheet-fields-per-kit: the poetry and short-prose kits give their types the other names a sheet answers to.
    #[test]
    fn a_table_fills_the_fields_of_the_poetry_and_short_prose_kits_by_their_other_names()
    -> Result<(), EngineError> {
        let sheets = [
            (
                "short-prose",
                "Character",
                "characters",
                "x-vivarium-desire",
                "| Rol | Quien busca |\n| Deseo | Volver |",
                "Volver",
            ),
            (
                "poetry",
                "Motif",
                "motifs",
                "x-vivarium-meaning",
                "| Significado | La espera |",
                "La espera",
            ),
        ];
        for (kit, kind, folder, key, rows, expected) in sheets {
            let work = tempfile::tempdir()?;
            let types = kit::registry()
                .iter()
                .find(|data| data.kit.id == kit)
                .map(|data| data.root_types.clone())
                .ok_or_else(|| EngineError::Invalid(kit.to_owned()))?;
            let id = format!("roots/{folder}/uno.md");
            let source = format!(
                "---\ntype: {kind}\ntitle: Uno\n---\n\n| Campo | Dato |\n| --- | --- |\n{}\n\nTexto.\n",
                rows
            );
            store::create_dir(&work.path().join(format!("roots/{folder}")))?;
            Store::default().create(&work.path().join(&id), source.as_bytes())?;
            let view = OpenRoot::read(work.path(), &id)?.view(&types);
            let found = view.fields.iter().find(|row| row.field.key == key);
            assert_eq!(
                found.map(|row| row.values.clone()),
                Some(vec![expected.to_owned()]),
                "{kit}"
            );
        }
        Ok(())
    }
}

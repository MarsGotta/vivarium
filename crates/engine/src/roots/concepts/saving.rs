//! What the author changes on a root, written over the revision it was read at.

use std::path::Path;

use vivarium_core::{Document, RootHeader, convert_root, field, split};

use super::card::{OWN_COLUMNS, OWN_FIELDS, own_columns};
use super::paths::reference_path;
use super::summary::displayed_name;
use super::{OpenRoot, unreadable};
use crate::base::error::EngineError;
use crate::kit::payload::RootType;
use crate::roots::payload::{RootEdits, RootFieldEdit, RootRecordEdit, RootView};
use crate::store::{self, Store};
use crate::text::blocks::edit;

impl OpenRoot {
    /// Writes what the author changed over the revision this holds, and with it, when she confirmed the root on a day, the stamp
    /// that says so. It is one write: her words are never in the file while she is told they are not. A header that cannot take the
    /// stamp goes without it. `converts` turns the old fields into properties when something changes.
    pub(crate) fn save(
        &mut self,
        store: &mut Store,
        types: &[RootType],
        changes: RootEdits,
        (confirmed, converts): (Option<&str>, bool),
    ) -> Result<RootView, EngineError> {
        let text = changes.blocks.is_some();
        let mut composed = self.compose(types, changes)?;
        if let Some(day) = confirmed {
            composed = stamped(composed, day);
        }
        if composed.source() != self.document.source() {
            if converts {
                composed = converted(composed, types);
            }
            store.write(&self.path(), composed.source().as_bytes(), &self.revision)?;
            self.revision = store::hash(composed.source().as_bytes());
        }
        self.document = composed;
        if text {
            self.given.clone_from(&self.revision);
        }
        Ok(self.view(types))
    }

    pub(crate) fn rename(
        &mut self,
        store: &mut Store,
        types: &[RootType],
        base: &str,
        name: &str,
    ) -> Result<RootView, EngineError> {
        let name = name.trim();
        if name.is_empty() || name.chars().any(char::is_control) {
            return Err(EngineError::Invalid("invalid root name".to_owned()));
        }
        let front = self
            .header()
            .and_then(|header| header.renamed(name, displayed_name(&self.id, Some(&header))))
            .ok_or_else(unreadable)?;
        self.write_front(store, base, &front)?;
        Ok(self.view(types))
    }

    /// Rewrites only the header, through the store, when the file is still the one the author saw.
    pub(crate) fn change_front(
        &mut self,
        store: &mut Store,
        types: &[RootType],
        base: &str,
        edit: impl FnOnce(&str) -> Option<String>,
    ) -> Result<RootView, EngineError> {
        if self.invalid_utf8 {
            return Err(unreadable());
        }
        let front = crate::roots::format::edit_front_old(self.document.front(), edit)
            .ok_or_else(unreadable)?;
        self.write_front(store, base, &front)?;
        Ok(self.view(types))
    }

    /// Changes properties or connections, turning the root first when `converts` says so.
    pub(crate) fn change_properties(
        &mut self,
        store: &mut Store,
        types: &[RootType],
        base: &str,
        converts: bool,
        edit: impl FnOnce(&str) -> Option<String>,
    ) -> Result<RootView, EngineError> {
        if self.invalid_utf8 {
            return Err(unreadable());
        }
        if !converts && crate::roots::format::old_fields_said(self.document.source()) {
            let why = "no version could be kept first".to_owned();
            return Err(EngineError::SaveFailed(why));
        }
        let source = crate::roots::turned(self.document.source());
        let front = edit(split(&source).front)
            .ok_or_else(|| EngineError::Invalid("the change does not apply".to_owned()))?;
        self.write_front(store, base, &front)?;
        Ok(self.view(types))
    }

    fn write_front(
        &mut self,
        store: &mut Store,
        base: &str,
        front: &str,
    ) -> Result<(), EngineError> {
        let composed = self.document.clone().with_front(front);
        let work = store::Directory::open(&self.work)?;
        let path = Path::new(&self.id);
        if base != self.revision || store::hash(&work.read(path)?) != base {
            return Err(EngineError::ExternalEditConflict);
        }
        if composed.source() != self.document.source() {
            store.write_inside(&work, path, composed.source().as_bytes(), base)?;
            self.revision = store::hash(composed.source().as_bytes());
        }
        self.document = composed;
        Ok(())
    }

    fn compose(&self, types: &[RootType], changes: RootEdits) -> Result<Document, EngineError> {
        let header = self.header().ok_or_else(unreadable)?;
        let kind = types
            .iter()
            .find(|kind| header.text("type") == Some(kind.id.as_str()));
        let home = store::Directory::open(&self.work).ok();
        let front = self.composed_front(kind, &changes, home.as_ref())?;
        let composed = if let Some(blocks) = changes.blocks {
            self.document
                .compose(&blocks.into_iter().map(edit).collect::<Vec<_>>())?
        } else {
            self.document.clone()
        };
        Ok(match front {
            Some(front) => composed.with_front(&front),
            None => composed,
        })
    }

    /// The front matter with the card's edits, on either format.
    fn composed_front(
        &self,
        kind: Option<&RootType>,
        changes: &RootEdits,
        home: Option<&store::Directory>,
    ) -> Result<Option<String>, EngineError> {
        if !changes.says_of_header() {
            return Ok(None);
        }
        let home = home.map(|work| (work, self.id.as_str()));
        let mut failed = None;
        let front = crate::roots::format::edit_front_old(self.document.front(), |seen| {
            edited_header(seen, kind, changes, home)
                .map_err(|error| failed = Some(error))
                .ok()
                .flatten()
        });
        match failed {
            Some(error) => Err(error),
            None => front.map(Some).ok_or_else(unreadable),
        }
    }
}

/// The document with the author's confirmation, when its header can take it.
fn stamped(document: Document, day: &str) -> Document {
    match RootHeader::read(document.front()).and_then(|header| header.with_verified(day)) {
        Some(front) => document.with_front(&front),
        None => document,
    }
}

/// The document with its old fields turned into properties. What the work keeps in its notebook
/// is left as it is.
fn converted(document: Document, types: &[RootType]) -> Document {
    let front = document.front();
    let kind = field(front, "type").unwrap_or_default();
    if types.iter().any(|one| one.id == kind && one.notebook) {
        return document;
    }
    let turned = convert_root(front, crate::roots::old_fields_of(&kind)).front;
    document.with_front(&turned)
}

fn edited_header(
    front: &str,
    kind: Option<&RootType>,
    changes: &RootEdits,
    home: Option<(&store::Directory, &str)>,
) -> Result<Option<String>, EngineError> {
    if !changes.says_of_header() {
        return Ok(None);
    }
    let mut next = front.to_owned();
    for field in &changes.fields {
        next = edit_text(&next, kind, field)?;
    }
    for record in &changes.records {
        next = edit_record(&next, kind, record, home)?;
    }
    for alias in changes.dropped_aliases() {
        next = edit_alias(&next, |header| header.without_alias(alias))?;
    }
    for alias in changes
        .aliases
        .iter()
        .map(|alias| alias.trim())
        .filter(|alias| !alias.is_empty())
    {
        next = edit_alias(&next, |header| header.with_alias(alias))?;
    }
    Ok(Some(next))
}

/// The header with its list of other names changed.
fn edit_alias(
    front: &str,
    change: impl Fn(&RootHeader<'_>) -> Option<String>,
) -> Result<String, EngineError> {
    RootHeader::read(front)
        .and_then(|header| change(&header))
        .ok_or_else(|| EngineError::Invalid("the alias field is not an editable list".to_owned()))
}

pub(crate) fn edit_text(
    front: &str,
    kind: Option<&RootType>,
    edit: &RootFieldEdit,
) -> Result<String, EngineError> {
    if !kind.is_some_and(|kind| {
        kind.fields
            .iter()
            .any(|field| field.key == edit.key && !field.structured)
    }) {
        return Err(EngineError::Invalid("unknown root field".to_owned()));
    }
    RootHeader::read(front)
        .and_then(|header| header.with_text(&edit.key, &edit.value))
        .ok_or_else(|| {
            EngineError::Invalid("the root field cannot be edited independently".to_owned())
        })
}

fn edit_record(
    front: &str,
    kind: Option<&RootType>,
    edit: &RootRecordEdit,
    home: Option<(&store::Directory, &str)>,
) -> Result<String, EngineError> {
    if edit.key == OWN_FIELDS {
        return RootHeader::read(front)
            .filter(|header| header.can_edit_cell(OWN_FIELDS, edit.row, Some(OWN_COLUMNS[1])))
            .and_then(|header| {
                header.with_record(OWN_FIELDS, edit.row, &own_columns(), &edit.values)
            })
            .ok_or_else(|| {
                EngineError::Invalid("the author's field cannot be edited independently".to_owned())
            });
    }
    let field = kind
        .and_then(|kind| {
            kind.fields
                .iter()
                .find(|field| field.key == edit.key && field.structured && field.editable)
        })
        .ok_or_else(|| EngineError::Invalid("unknown editable root list".to_owned()))?;
    // A cell that names an existing file of the work is written as an OKF link: what a link cannot hold is percent-encoded. Anything
    // else is her own words and is saved exactly as typed.
    let values: Vec<Option<String>> = edit
        .values
        .iter()
        .enumerate()
        .map(
            |(column, value)| match (value, field.references.get(column)) {
                (Some(value), Some(_)) => Some(link_if_file(home, value)),
                (value, _) => value.clone(),
            },
        )
        .collect();
    RootHeader::read(front)
        .and_then(|header| header.with_record(&edit.key, edit.row, &field.columns, &values))
        .ok_or_else(|| {
            EngineError::Invalid("the root list item cannot be edited independently".to_owned())
        })
}

/// The value as an OKF link when it names an existing file of the work, as it was typed otherwise.
fn link_if_file(home: Option<(&store::Directory, &str)>, value: &str) -> String {
    let named = home.is_some_and(|(work, id)| {
        reference_path(id, &vivarium_core::okf_path(value))
            .is_some_and(|path| work.open_regular(&path).is_ok())
    });
    if named {
        vivarium_core::okf_path(value)
    } else {
        value.to_owned()
    }
}

#[cfg(test)]
mod tests {

    use super::*;
    use crate::kit::default_kit;
    use crate::roots::payload::RootFieldEdit;
    use crate::text::payload::Block;
    use crate::text::payload::BlockEdit;
    use crate::text::payload::Run;
    use std::fs;
    use std::path::PathBuf;

    #[test]
    fn one_save_splices_prose_and_fields_and_refuses_a_later_outside_edit()
    -> Result<(), EngineError> {
        let work = tempfile::tempdir()?;
        let types = default_kit()?.root_types;
        let id = "roots/characters/nora-vance.md";
        let path = work.path().join(id);
        let source = include_str!("../../../../../fixtures/roots/characters/nora-vance.md");
        store::create_dir(&work.path().join("roots/characters"))?;
        let mut store = Store::default();
        store.create(&path, source.as_bytes())?;
        let mut root = OpenRoot::read(work.path(), id)?;
        let view = root.view(&types);
        root.save(&mut store, &types, root_edits(view.blocks), (None, false))?;
        let expected = source
            .replace("'Vigila el puerto'", "'Custodia el puerto'")
            .replace("Miró el agua.", "Miró el agua. Volvió.");
        assert_eq!(fs::read_to_string(&path)?, expected);

        let outside = format!("{expected}\nUna edición hecha fuera.\n");
        fs::write(&path, &outside)?;
        let alias = RootEdits {
            aliases: vec!["La vigía".to_owned()],
            ..RootEdits::default()
        };
        assert!(matches!(
            root.save(&mut store, &types, alias, (None, false)),
            Err(EngineError::ExternalEditConflict)
        ));
        assert_eq!(fs::read_to_string(path)?, outside);
        Ok(())
    }

    fn root_edits(blocks: Vec<Block>) -> RootEdits {
        let blocks = blocks
            .into_iter()
            .map(|block| match block {
                Block::Paragraph { id, mut runs } => {
                    if runs.first().is_some_and(|run| run.text == "Miró el agua.") {
                        runs.push(Run {
                            text: " Volvió.".to_owned(),
                            bold: false,
                            italic: false,
                            ..Default::default()
                        });
                    }
                    BlockEdit::Paragraph { id: Some(id), runs }
                }
                other => other.unchanged_edit(),
            })
            .collect();
        RootEdits {
            blocks: Some(blocks),
            fields: vec![RootFieldEdit {
                key: "x-vivarium-role".to_owned(),
                value: "Custodia el puerto".to_owned(),
            }],
            ..RootEdits::default()
        }
    }

    /// roots-cosmetic-edges: a reference cell is written as an OKF link and reads back to the same file.
    /// A secret's front matter with `value` typed in the first cell of «Quién lo sabe», saved over a work that holds an accented file.
    fn saved_cell(value: &str) -> Result<String, EngineError> {
        let work = tempfile::tempdir()?;
        let types = default_kit()?.root_types;
        let kind = types.iter().find(|kind| kind.id == "Secret");
        store::create_dir(&work.path().join("roots/characters"))?;
        fs::write(
            work.path().join("roots/characters/Ñandú Vance.md"),
            "---\ntype: Character\n---\n",
        )?;
        let directory = store::Directory::open(work.path())?;
        let front = "---\ntype: Secret\ntitle: Las cartas\nx-vivarium-known-by: []\n---\n";
        let edit = RootRecordEdit {
            key: "x-vivarium-known-by".to_owned(),
            row: 0,
            values: vec![Some(value.to_owned()), None],
        };
        edit_record(
            front,
            kind,
            &edit,
            Some((&directory, "roots/secrets/las-cartas.md")),
        )
    }

    /// roots-cosmetic-edges: a value that names an existing file of the work is written as an OKF link and reads back to that file.
    #[test]
    fn a_reference_to_an_existing_file_is_written_encoded_and_reads_back() -> Result<(), EngineError>
    {
        let next = saved_cell("/roots/characters/Ñandú Vance.md")?;
        assert!(
            next.contains("/roots/characters/%C3%91and%C3%BA%20Vance.md"),
            "{next}"
        );
        assert_eq!(
            reference_path(
                "roots/secrets/las-cartas.md",
                "/roots/characters/%C3%91and%C3%BA%20Vance.md"
            ),
            Some(PathBuf::from("roots/characters/Ñandú Vance.md"))
        );
        Ok(())
    }

    /// Her own words in a reference cell are kept exactly as typed, accents, spaces and line breaks included.
    #[test]
    fn a_typed_name_in_a_reference_cell_is_saved_exactly() -> Result<(), EngineError> {
        for typed in ["Ñandú Vance", "Ñandú\nVance", "100% (casi)"] {
            let next = saved_cell(typed)?;
            let header =
                RootHeader::read(&next).ok_or_else(|| EngineError::Invalid(next.clone()))?;
            let cells = header.records(
                "x-vivarium-known-by",
                &["who".to_owned(), "since".to_owned()],
            );
            assert_eq!(
                cells.first().and_then(|row| row.first().copied().flatten()),
                Some(typed),
                "{next}"
            );
            assert!(!next.contains("%C3") && !next.contains("%0A"), "{next}");
        }
        Ok(())
    }

    #[test]
    fn the_authors_own_fields_follow_the_kits_and_each_value_is_edited_in_its_place()
    -> Result<(), EngineError> {
        let work = tempfile::tempdir()?;
        let types = default_kit()?.root_types;
        let id = "roots/characters/nora-vance.md";
        let path = work.path().join(id);
        store::create_dir(&work.path().join("roots/characters"))?;
        let mut store = Store::default();
        store.create(&path, OWN_SOURCE.as_bytes())?;
        let mut root = OpenRoot::read(work.path(), id)?;
        let view = root.view(&types);
        let own: Vec<String> = view
            .fields
            .iter()
            .filter(|row| row.editable)
            .filter_map(|row| {
                Some(format!(
                    "{}={}@{}",
                    row.field.label,
                    row.values.join(""),
                    row.own?
                ))
            })
            .collect();
        assert_eq!(
            own,
            ["Barca=La Gaviota@0", "Pelo=Rubio@1"],
            "after the kit's, editable"
        );
        assert_eq!(
            view.replaces,
            ["biblia/01-nora.md"],
            "only what the archive keeps"
        );
        let edit = RootEdits {
            records: vec![RootRecordEdit {
                key: OWN_FIELDS.to_owned(),
                row: 1,
                values: vec![None, Some("Rubio, largo".to_owned())],
            }],
            ..RootEdits::default()
        };
        root.save(&mut store, &types, edit, (None, false))?;
        assert_eq!(
            fs::read_to_string(&path)?,
            OWN_SOURCE.replace("value: \"Rubio\"", "value: \"Rubio, largo\"")
        );
        Ok(())
    }

    /// A character with two fields of her own, an original in the archive and a part it comes from.
    const OWN_SOURCE: &str = "---\ntype: Character\ntitle: Nora Vance\nx-vivarium-age: \"18\"\nx-vivarium-fields:\n  - label: \"Barca\"\n    value: \"La Gaviota\"\n  - label: \"Pelo\"\n    value: \"Rubio\"\nsources:\n  - resource: \"../../archive/biblia/01-nora.md\"\n  - resource: \"../../branches/ep-1/parte-1.md\"\n---\n\nEmpieza.\n";
}

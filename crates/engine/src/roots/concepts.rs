use std::path::{Component, Path, PathBuf};
use std::{fs, io};

use serde::Serialize;
use vivarium_core::{
    Document, RootHeader, alias_in_name, convert_root, field, normalize_name, quote, split,
};

use super::{RootFault, RootMedia};
use crate::engine::{blocks_of, edit, refused};
use crate::error::EngineError;
use crate::payload::{
    RootCatalogue, RootCell, RootContext, RootEdits, RootField, RootFieldEdit, RootRecordEdit,
    RootSummary, RootType, RootValue, RootView,
};
use crate::store::{self, Store};

mod graph;
mod groups;
mod links;
mod order;
mod preparation;
mod relations;
mod retire;
pub(crate) use graph::{RootGraph, TEXT_LINK, link_path, mentioned_ids};
pub(crate) use groups::{create_group, membership, move_to_group, points_to};
pub(crate) use links::{
    DISMISSED_LINKS, HIDDEN_LINKS, LINKS, LinkChange, add_link, change_link, change_relation_end,
    change_relation_label, dismiss_suggestion, hide_text_link, remove_link, repair_link,
};
pub(crate) use order::reorder;
pub(crate) use preparation::preparation_roots;
pub(crate) use relations::{create_relation, relation_pairs, relative};
pub(crate) use retire::stamp_verified;

const DIRECTORY: &str = "roots";
/// Where a bring-in keeps the originals a work was made of.
const ARCHIVE: &str = "archive";
/// The author's own fields: the rows of her data sheet that no field of the kit answers to, each with the
/// words she gave it, as a list of `label` and `value`.
pub(crate) const OWN_FIELDS: &str = "x-vivarium-fields";
const OWN_COLUMNS: [&str; 2] = ["label", "value"];

#[derive(Clone)]
pub(crate) struct OpenRoot {
    work: PathBuf,
    id: String,
    document: Document,
    revision: String,
    invalid_utf8: bool,
    /// Whether the next save that changes something turns the old fields into properties.
    pub(crate) convert_on_save: bool,
}

impl OpenRoot {
    /// The file it is.
    pub(crate) fn path(&self) -> PathBuf {
        self.work.join(&self.id)
    }

    pub(crate) fn id(&self) -> &str {
        &self.id
    }

    pub(crate) fn read(work: &Path, id: &str) -> Result<Self, EngineError> {
        let directory = store::Directory::open(work)?;
        let id = live_id(&directory, id).ok_or_else(|| EngineError::NotFound(id.to_owned()))?;
        let path = root_path(work, &id)?;
        let bytes = directory.read(path.strip_prefix(work).map_err(std::io::Error::other)?)?;
        Ok(Self::holding(work, id, &bytes))
    }

    fn holding(work: &Path, id: String, bytes: &[u8]) -> Self {
        let text = String::from_utf8_lossy(bytes);
        let invalid_utf8 = matches!(text, std::borrow::Cow::Owned(_));
        Self {
            work: work.to_owned(),
            id,
            document: Document::parse(text.into_owned()),
            revision: store::hash(bytes),
            invalid_utf8,
            convert_on_save: false,
        }
    }

    /// The root as it last could be read, when what its file holds now cannot: `good` says so from its place and its bytes.
    pub(crate) fn or_good(self, good: impl Fn(&str, &[u8]) -> Option<Vec<u8>>) -> Self {
        let bytes = store::Directory::open(&self.work)
            .and_then(|work| work.read(Path::new(&self.id)))
            .unwrap_or_default();
        match good(&self.id, &bytes) {
            Some(good) => Self::holding(&self.work, self.id, &good),
            None => self,
        }
    }

    pub(crate) fn revision(&self) -> &str {
        &self.revision
    }

    /// Whether its next save turns its old fields.
    pub(crate) fn converts(&self) -> bool {
        self.convert_on_save
    }

    pub(crate) fn source(&self) -> &str {
        self.document.source()
    }

    /// What the root says, for the search of the work: its summary, the state its header gives and each value of its
    /// card as words. A value the card takes from the text's own data sheet is left to the text.
    pub(crate) fn searched(&self, types: &[RootType]) -> Searched<'_> {
        let front = super::seen(self.document.front());
        let header = self.header_of(&front);
        let mut summary = summary(&self.id, header.as_ref(), types, self.revision.clone());
        if summary.malformed {
            summary.name = named(&summary.name, self.document.source());
        }
        let mut values = Vec::new();
        if let Some(header) = header.as_ref() {
            values = self.fields(&summary, header, types);
            values.extend(own_fields(header));
        }
        Searched {
            fields: values
                .into_iter()
                .filter(|value| !value.from_text)
                .flat_map(|value| self.said(value))
                .collect(),
            status: header.as_ref().map(|header| header.status().to_owned()),
            summary,
            document: &self.document,
        }
    }

    /// The lines of one value of the card: each one with its field's key and label.
    fn said(&self, value: RootValue) -> Vec<(String, String, String)> {
        let separator = value.field.separator.as_deref().unwrap_or(" · ");
        let rows = value.records.iter().map(|row| {
            let cells: Vec<&str> = row.iter().map(|cell| cell.label.as_str()).collect();
            let mut held = cells;
            held.retain(|cell| !cell.is_empty());
            held.join(separator)
        });
        let plain = value
            .values
            .iter()
            .map(|one| self.reference_name(one).unwrap_or_else(|| one.clone()));
        rows.chain(plain)
            .map(|line| (value.field.key.clone(), value.field.label.clone(), line))
            .collect()
    }

    pub(crate) fn view(&self, types: &[RootType]) -> RootView {
        self.view_of(types, super::seen(self.document.front()))
    }

    /// The card as it reads at one branch: each field with what holds there.
    pub(crate) fn view_at(&self, types: &[RootType], telling: &super::Telling<'_>) -> RootView {
        self.view_of(types, telling.seen(&self.id, self.document.front()))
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
        let unreadable = summary.malformed.then(|| {
            let parts = split(self.document.source());
            if parts.front.is_empty() {
                parts.body
            } else {
                parts.body.trim_start_matches(['\n', '\r'])
            }
            .to_owned()
        });
        let fault = summary.malformed.then(|| self.fault()).flatten();
        let sheet = types
            .iter()
            .find(|kind| kind.id == summary.type_id)
            .is_some_and(|kind| self.sheet_covers(kind));
        RootView {
            summary,
            fields,
            revision: self.revision.clone(),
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
            context: header.as_ref().map_or(RootContext::Detected, |header| {
                RootContext::of(header.context())
            }),
            replaces,
            media: header.as_ref().map_or_else(Default::default, RootMedia::of),
        }
    }

    /// The originals the root replaces: its sources inside the work's archive, relative to the archive.
    fn replaced(&self, header: &RootHeader<'_>) -> Vec<String> {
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

    fn fault(&self) -> Option<RootFault> {
        if self.invalid_utf8 {
            return Some(RootFault::Unreadable);
        }
        RootHeader::fault(self.document.front()).map(RootFault::from)
    }

    fn header(&self) -> Option<RootHeader<'_>> {
        (!self.invalid_utf8)
            .then(|| RootHeader::read(self.document.front()))
            .flatten()
    }

    fn header_of<'a>(&self, front: &'a str) -> Option<RootHeader<'a>> {
        (!self.invalid_utf8)
            .then(|| RootHeader::read(front))
            .flatten()
    }

    fn fields(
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

    fn reference_name(&self, value: &str) -> Option<String> {
        let relative = reference_path(&self.id, value)?;
        if !concept(&relative)
            || !relative.starts_with(DIRECTORY) && !relative.starts_with("branches")
        {
            return None;
        }
        if relative.starts_with(DIRECTORY) {
            let resolved = Self::read(&self.work, relative.to_str()?).ok()?;
            return resolved.header()?.text("title").map(str::to_owned);
        }
        self.branch_reference_name(&relative)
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
        let id = relative.to_str().filter(|id| crate::tree::valid_id(id))?;
        let directory = store::Directory::open(&self.work).ok()?;
        let locations = crate::tree::Locations::read(&directory).ok()?;
        Some(PathBuf::from(locations.current(id)))
    }

    pub(crate) fn matches(&self, work: &Path, id: &str) -> bool {
        self.work == work && self.id == id
    }

    /// Writes what the author changed, and with it, when she confirmed the root on a day, the stamp that says so. It is one
    /// write: her words are never in the file while she is told they are not. A header that cannot take the stamp goes without it.
    pub(crate) fn save(
        &mut self,
        store: &mut Store,
        types: &[RootType],
        base: &str,
        changes: RootEdits,
        confirmed: Option<&str>,
    ) -> Result<RootView, EngineError> {
        let path = self.unchanged_path(base)?;
        let mut composed = self.compose(types, changes)?;
        if let Some(day) = confirmed {
            composed = stamped(composed, day);
        }
        if composed.source() != self.document.source() {
            if self.convert_on_save {
                composed = converted(composed, types);
            }
            store
                .write(&path, composed.source().as_bytes(), base)
                .map_err(refused)?;
            self.revision = store::hash(composed.source().as_bytes());
        }
        self.document = composed;
        Ok(self.view(types))
    }

    /// Where the root's file is, when it is still the one the author saw.
    fn unchanged_path(&self, base: &str) -> Result<PathBuf, EngineError> {
        let path = root_path(&self.work, &self.id).map_err(|error| match error {
            EngineError::NotFound(_) => EngineError::ExternalEditConflict,
            other => other,
        })?;
        let bytes = fs::read(&path).map_err(|_| EngineError::ExternalEditConflict)?;
        if self.revision != base || store::hash(&bytes) != base {
            return Err(EngineError::ExternalEditConflict);
        }
        Ok(path)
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
        let front =
            super::format::edit_front_old(self.document.front(), edit).ok_or_else(unreadable)?;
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
        if !converts && super::format::old_fields_said(self.document.source()) {
            let why = "no version could be kept first".to_owned();
            return Err(EngineError::SaveFailed(why));
        }
        let source = super::turned(self.document.source());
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
            store
                .write_inside(&work, path, composed.source().as_bytes(), base)
                .map_err(refused)?;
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
        let front = super::format::edit_front_old(self.document.front(), |seen| {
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
    let turned = convert_root(front, super::old_fields_of(&kind)).front;
    document.with_front(&turned)
}

/// The day the author confirmed the root, when they did: what the AI proposed and they accepted.
fn verified_at(header: &RootHeader<'_>) -> Option<String> {
    header
        .verified()
        .filter(|(by, _)| *by == "human:author")
        .map(|(_, at)| at.to_owned())
}

fn unreadable() -> EngineError {
    EngineError::Invalid("the root has unreadable front matter".to_owned())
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

/// The columns of the author's own fields, as a structured field says its columns.
fn own_columns() -> Vec<String> {
    OWN_COLUMNS.map(str::to_owned).to_vec()
}

/// The author's own fields, after the kit's: one row for each item of her list, named with her words. Each
/// value is edited in its place; a row without a name is not shown.
fn own_fields(header: &RootHeader<'_>) -> Vec<RootValue> {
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

fn summary(
    id: &str,
    header: Option<&RootHeader<'_>>,
    types: &[RootType],
    revision: String,
) -> RootSummary {
    let path = Path::new(id);
    let fallback_type = path.components().nth(1).and_then(|part| {
        types
            .iter()
            .find(|kind| part.as_os_str() == Path::new(&kind.folder).as_os_str())
            .map(|kind| kind.id.as_str())
    });
    let text = |key| header.and_then(|header| header.text(key));
    RootSummary {
        id: id.to_owned(),
        revision,
        type_id: text("type")
            .or(fallback_type)
            .unwrap_or_default()
            .to_owned(),
        name: displayed_name(id, header).to_owned(),
        aliases: header.map_or_else(Vec::new, RootHeader::aliases),
        former_names: header.map_or_else(Vec::new, RootHeader::former_names),
        uncounted_aliases: Vec::new(),
        group_id: groups::membership(path),
        order: header.and_then(RootHeader::order),
        malformed: header.is_none(),
        deprecated: header.is_some_and(|header| header.status() == "deprecated"),
        picture: header.and_then(|header| header.picture().map(str::to_owned)),
    }
}

fn displayed_name<'a>(id: &'a str, header: Option<&'a RootHeader<'_>>) -> &'a str {
    header
        .and_then(|header| header.text("title"))
        .filter(|name| !name.trim().is_empty())
        .or_else(|| Path::new(id).file_stem().and_then(|stem| stem.to_str()))
        .unwrap_or(id)
}

pub(crate) fn reference_path(id: &str, value: &str) -> Option<PathBuf> {
    let decoded = percent_encoding::percent_decode_str(value)
        .decode_utf8()
        .ok()?;
    let path = match decoded.strip_prefix('/') {
        Some(relative) => PathBuf::from(relative),
        None => Path::new(id).parent()?.join(decoded.as_ref()),
    };
    package_path(&path)
}

fn package_path(path: &Path) -> Option<PathBuf> {
    let mut relative = PathBuf::new();
    for part in path.components() {
        match part {
            Component::Normal(name) => relative.push(name),
            Component::CurDir => {}
            Component::ParentDir if relative.pop() => {}
            _ => return None,
        }
    }
    Some(relative)
}

pub(crate) fn concept(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension == "md")
        && path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| !matches!(name, "index.md" | "log.md"))
}

/// The bytes of the root `id` as they are saved, when they are the ones the author saw (`base`).
/// The id names the file itself: a root that was replaced by another is not followed to it.
pub(crate) fn removal(
    work: &store::Directory,
    id: &str,
    base: &str,
) -> Result<Vec<u8>, EngineError> {
    let path = Path::new(id);
    if !is_root_file(path) {
        return Err(EngineError::NotFound(id.to_owned()));
    }
    let bytes = work.read(path)?;
    if store::hash(&bytes) != base {
        return Err(EngineError::ExternalEditConflict);
    }
    Ok(bytes)
}

/// Whether `path` names a root file of the work: what a checked change may delete.
pub(crate) fn is_root_file(path: &Path) -> bool {
    path.starts_with(DIRECTORY) && concept(path) && path.components().all(visible_component)
}

/// Deletes a root: its file, over the bytes the author saw. The folder it was in stays.
pub(crate) fn delete(
    store: &mut Store,
    work: &store::Directory,
    id: &str,
    base: &str,
) -> Result<(), EngineError> {
    let bytes = removal(work, id, base)?;
    let change = store::Change {
        path: PathBuf::from(id),
        before: Some(bytes),
        after: None,
        permissions: None,
    };
    store.reorder(work, &[change]).map_err(refused)
}

fn root_path(work: &Path, id: &str) -> Result<PathBuf, EngineError> {
    let id = Path::new(id);
    let invalid = || EngineError::NotFound(id.display().to_string());
    if !id.starts_with(DIRECTORY) || !concept(id) {
        return Err(invalid());
    }
    let path = checked_path(work, id)?;
    if !path.is_file() {
        return Err(invalid());
    }
    Ok(path)
}

fn checked_path(work: &Path, relative: &Path) -> Result<PathBuf, EngineError> {
    let mut path = work.to_owned();
    for part in relative.components() {
        let Component::Normal(name) = part else {
            return Err(EngineError::Invalid("invalid root path".to_owned()));
        };
        if name.to_str().is_none_or(|name| name.starts_with('.')) {
            return Err(EngineError::Invalid("hidden root path".to_owned()));
        }
        path.push(name);
        match fs::symlink_metadata(&path) {
            Ok(info) if info.is_symlink() => {
                return Err(EngineError::Invalid("linked root path".to_owned()));
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
    }
    Ok(path)
}

fn supersession<'a>(header: &'a RootHeader<'_>) -> Option<&'a str> {
    (header.status() == "deprecated")
        .then(|| header.text("superseded_by"))
        .flatten()
}

pub(crate) fn live_id(directory: &store::Directory, id: &str) -> Option<String> {
    succession(directory, id)?.pop()
}

/// The root `id` and each one that replaced the one before it, up to the live one, which is the last.
fn succession(directory: &store::Directory, id: &str) -> Option<Vec<String>> {
    let mut current = id.to_owned();
    let mut visited = Vec::new();
    while !visited.contains(&current) {
        visited.push(current.clone());
        let path = Path::new(&current);
        if !path.starts_with(DIRECTORY)
            || !concept(path)
            || !path.components().all(visible_component)
        {
            return None;
        }
        let source = directory.read(path).ok()?;
        let target = std::str::from_utf8(&source)
            .ok()
            .and_then(|source| RootHeader::read(split(source).front))
            .and_then(|header| {
                supersession(&header).and_then(|target| reference_path(&current, target))
            });
        match target {
            Some(target) => current = target.to_str()?.to_owned(),
            None => return Some(visited),
        }
    }
    None
}

fn visible_component(component: Component<'_>) -> bool {
    matches!(component, Component::Normal(name) if name.to_str().is_some_and(|name| !name.starts_with('.') && !name.contains('\\')))
}

#[derive(Serialize)]
pub(crate) struct RootSource {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) source: String,
    #[serde(skip)]
    aliases: Vec<String>,
    /// The file with its properties said as the old fields, when it has them.
    #[serde(skip)]
    seen: Option<String>,
}

impl RootSource {
    pub(crate) fn aliases(&self) -> impl Iterator<Item = &str> {
        self.aliases.iter().map(String::as_str)
    }

    /// Turns what is read into what holds at `telling`'s branch.
    pub(crate) fn tell(&mut self, telling: &super::Telling<'_>) {
        let parts = split(&self.source);
        self.seen = Some(format!(
            "{}{}{}",
            parts.bom,
            telling.seen(&self.id, parts.front),
            parts.body
        ));
    }

    /// The text to read from: never the one to write over.
    pub(crate) fn seen(&self) -> &str {
        self.seen.as_deref().unwrap_or(&self.source)
    }

    pub(crate) fn summary(&self, header: &RootHeader<'_>) -> RootSummary {
        summary(
            &self.id,
            Some(header),
            &[],
            store::hash(self.source.as_bytes()),
        )
    }
}

/// A root as the search of the work reads it.
pub(crate) struct Searched<'a> {
    pub(crate) summary: RootSummary,
    pub(crate) status: Option<String>,
    pub(crate) fields: Vec<(String, String, String)>,
    pub(crate) document: &'a Document,
}

/// Every root file of a work for its search, read through the held directory: what the navigator would list,
/// and apart, the ids of the files and folders that cannot be read.
pub(crate) fn search_files(
    work: &store::Directory,
    types: &[RootType],
) -> (Vec<OpenRoot>, Vec<String>) {
    let mut found = (Vec::new(), Vec::new());
    walk_search(work, types, Path::new(DIRECTORY), &mut found);
    found.0.sort_by(|left, right| left.id.cmp(&right.id));
    found
}

fn walk_search(
    work: &store::Directory,
    types: &[RootType],
    folder: &Path,
    found: &mut (Vec<OpenRoot>, Vec<String>),
) {
    let entries = match work.entries(folder) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return,
        Err(_) => {
            found.1.push(folder.to_string_lossy().into_owned());
            return;
        }
    };
    for (name, directory) in entries {
        let path = folder.join(&name);
        if !visible_component(Component::Normal(&name)) {
            continue;
        }
        if directory && !is_assets_folder(&path) {
            walk_search(work, types, &path, found);
        } else if !directory && concept(&path) {
            search_file(work, types, &path, found);
        }
    }
}

fn search_file(
    work: &store::Directory,
    types: &[RootType],
    path: &Path,
    found: &mut (Vec<OpenRoot>, Vec<String>),
) {
    let Some(id) = path.to_str() else {
        return;
    };
    let Ok(bytes) = work.read(path) else {
        found.1.push(id.to_owned());
        return;
    };
    if std::str::from_utf8(&bytes).is_err() {
        found.1.push(id.to_owned());
        return;
    }
    let text = String::from_utf8_lossy(&bytes);
    let header = RootHeader::read(split(&text).front);
    let replaced = header.as_ref().and_then(supersession).is_some();
    let listed = header.is_some()
        || RootHeader::is_candidate(&text)
        || sits_in_a_type_folder(id, &text, types);
    if listed && !replaced {
        found
            .0
            .push(OpenRoot::holding(work.path(), id.to_owned(), &bytes));
    }
}

/// Reads a root through the held work directory and validates its concept header.
/// Whether the author set the root to never go to the team, asked of its file as it is saved. A header
/// that cannot be read cannot say it may go, so it does not.
pub(crate) fn withheld(source: &str) -> bool {
    RootHeader::read(split(source).front).is_none_or(|header| header.context() == "never")
}

/// Whether `id` names a root that does not go to the team, or one that cannot be read to know it may.
/// A root that was replaced is still what it was: it does not go if it, or any that came after, does not.
pub(crate) fn kept_from_team(work: &store::Directory, id: &str) -> bool {
    let id = id.trim_start_matches('/');
    Path::new(id).starts_with(DIRECTORY)
        && succession(work, id).is_none_or(|roots| {
            roots.iter().any(|root| {
                let source = work.read(Path::new(root)).ok();
                source
                    .and_then(|source| String::from_utf8(source).ok())
                    .is_none_or(|source| withheld(&source))
            })
        })
}

pub(crate) fn agent_root(work: &store::Directory, id: &str) -> Option<String> {
    agent_read(work, id).map(|(_, source)| source)
}

/// The root that `id` names now, with its file: the two are resolved at once, so that what the file
/// says relatively is read from where it is.
pub(crate) fn agent_read(work: &store::Directory, id: &str) -> Option<(String, String)> {
    let live = live_id(work, id)?;
    read_root_source(work, &live).map(|root| (live, root.source))
}

fn read_root_source(work: &store::Directory, id: &str) -> Option<RootSource> {
    let path = Path::new(id);
    if !path.starts_with(DIRECTORY) || !concept(path) || !path.components().all(visible_component) {
        return None;
    }
    if path.ancestors().skip(1).any(is_assets_folder) {
        return None;
    }
    let source = String::from_utf8(work.read(path).ok()?).ok()?;
    let header = RootHeader::read(split(&source).front)?;
    if supersession(&header).is_some() {
        return None;
    }
    let root = summary(id, Some(&header), &[], String::new());
    drop(header);
    let seen = match super::seen_file(&source) {
        std::borrow::Cow::Borrowed(_) => None,
        std::borrow::Cow::Owned(seen) => Some(seen),
    };
    work.is_current().then_some(RootSource {
        id: root.id,
        name: root.name,
        source,
        aliases: root.aliases,
        seen,
    })
}

/// The id and the name of every root that does not go to the team, by the rule of [`kept_from_team`]: the
/// replaced ones and the ones that cannot be read are here too, though no list of roots shows them.
pub(crate) fn kept_back(work: &store::Directory) -> Vec<(String, String)> {
    let mut found = Vec::new();
    scan_kept_back(work, Path::new(DIRECTORY), &mut found);
    found
}

fn scan_kept_back(work: &store::Directory, folder: &Path, found: &mut Vec<(String, String)>) {
    for (name, directory) in work.entries(folder).unwrap_or_default() {
        if !visible_component(Component::Normal(&name)) {
            continue;
        }
        let path = folder.join(name);
        if directory {
            scan_kept_back(work, &path, found);
        } else if let Some(id) = path.to_str().filter(|_| concept(&path))
            && kept_from_team(work, id)
        {
            found.push((id.to_owned(), name_of(work, id)));
        }
    }
}

/// What a root file is called, whatever its state.
fn name_of(work: &store::Directory, id: &str) -> String {
    let source = work.read(Path::new(id)).ok();
    let source = source.and_then(|source| String::from_utf8(source).ok());
    let source = source.unwrap_or_default();
    let header = RootHeader::read(split(&source).front);
    summary(id, header.as_ref(), &[], String::new()).name
}

pub(crate) fn root_sources(work: &store::Directory) -> Vec<RootSource> {
    let mut roots = Vec::new();
    scan_root_sources(work, Path::new(DIRECTORY), &mut roots);
    roots.sort_by(|left, right| left.id.cmp(&right.id));
    roots
}

fn scan_root_sources(work: &store::Directory, folder: &Path, roots: &mut Vec<RootSource>) {
    for (name, directory) in work.entries(folder).unwrap_or_default() {
        if !visible_component(Component::Normal(&name)) {
            continue;
        }
        let path = folder.join(name);
        if directory && !is_assets_folder(&path) {
            scan_root_sources(work, &path, roots);
        } else if let Some(id) = path.to_str()
            && let Some(root) = read_root_source(work, id)
        {
            roots.push(root);
        }
    }
}

/// The roots the text can name: what the work keeps in its notebook, such as the decisions an author
/// recorded as roots, is working memory and is not in the catalogue, whatever the places that list roots.
pub(crate) fn catalogue(work: &Path, types: &[RootType]) -> Result<RootCatalogue, EngineError> {
    let named: Vec<RootType> = types
        .iter()
        .filter(|kind| !kind.notebook)
        .cloned()
        .collect();
    let mut roots: Vec<_> = root_files(work)?
        .iter()
        .filter_map(|path| scanned_root(work, path, types))
        .filter(|root| {
            !types
                .iter()
                .any(|kind| kind.notebook && kind.id == root.type_id)
        })
        .collect();
    roots.sort_by_cached_key(|root| (root.name.to_lowercase(), root.id.clone()));
    flag_uncounted_aliases(work, types, &mut roots);
    let groups = groups::catalogue(work, &named)?;
    let used: Vec<&str> = roots
        .iter()
        .map(|root| root.type_id.as_str())
        .chain(groups.iter().map(|group| group.type_id.as_str()))
        .collect();
    let types = crate::templates::offered(work, named, &used);
    Ok(RootCatalogue {
        groups,
        types,
        roots,
    })
}

/// Whether a root is a person, as its kit says (the type's scene role is «present»); none when no type says.
fn is_person(types: &[RootType], root: &RootSummary) -> Option<bool> {
    types
        .iter()
        .find(|kind| kind.id == root.type_id)
        .map(|kind| kind.scene_role.as_deref() == Some("present"))
}

/// How many roots declare each alias, by its folded words.
fn alias_declarations(roots: &[RootSummary]) -> std::collections::BTreeMap<String, usize> {
    let mut declared = std::collections::BTreeMap::new();
    for root in roots.iter().filter(|root| !root.malformed) {
        for key in root
            .aliases
            .iter()
            .map(|alias| normalize_name(alias.trim()))
        {
            *declared.entry(key).or_default() += 1;
        }
    }
    declared
}

/// Marks, on each root that is not a person, the aliases only it declares that are a whole word of a person's name and
/// that the author has not kept in Salud: «Atkinson» for a house, when it is the surname of three people. They count no
/// mentions until she keeps them, and the page says so.
fn flag_uncounted_aliases(work: &Path, types: &[RootType], roots: &mut [RootSummary]) {
    let kept = store::Directory::open(work)
        .map(|directory| crate::index::kept_aliases(&directory))
        .unwrap_or_default();
    let people: Vec<String> = roots
        .iter()
        .filter(|root| !root.malformed && !root.deprecated && is_person(types, root) == Some(true))
        .map(|root| root.name.clone())
        .collect();
    let declared = alias_declarations(roots);
    let ambiguous = |alias: &String| {
        let key = normalize_name(alias.trim());
        !key.is_empty()
            && declared.get(&key) == Some(&1)
            && !kept.contains(&key)
            && people.iter().any(|name| alias_in_name(&key, name))
    };
    for root in roots.iter_mut() {
        if !root.malformed && !root.deprecated && is_person(types, root) == Some(false) {
            root.uncounted_aliases = root
                .aliases
                .iter()
                .filter(|a| ambiguous(a))
                .cloned()
                .collect();
        }
    }
}

pub(crate) fn root_files(work: &Path) -> Result<Vec<PathBuf>, EngineError> {
    let mut files = Vec::new();
    let dir = checked_path(work, Path::new(DIRECTORY))?;
    if dir.exists() {
        scan(&dir, &mut files)?;
    }
    Ok(files)
}

/// Whether a folder is where a file keeps its own files (`<stem>.assets/`): what it holds is never a root.
fn is_assets_folder(folder: &Path) -> bool {
    folder
        .extension()
        .is_some_and(|extension| extension == "assets")
}

/// Whether a name is a hidden one, or no name that can be read.
fn is_hidden(name: &std::ffi::OsStr) -> bool {
    name.to_str().is_none_or(|name| name.starts_with('.'))
}

fn scan(dir: &Path, files: &mut Vec<PathBuf>) -> Result<(), EngineError> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if !is_hidden(&entry.file_name()) {
            scanned_entry(&entry, files)?;
        }
    }
    Ok(())
}

fn scanned_entry(entry: &fs::DirEntry, files: &mut Vec<PathBuf>) -> Result<(), EngineError> {
    let kind = entry.file_type()?;
    let path = entry.path();
    if kind.is_dir() && !is_assets_folder(&path) {
        scan(&path, files)?;
    } else if kind.is_file() && concept(&path) {
        files.push(path);
    }
    Ok(())
}

fn scanned_root(work: &Path, path: &Path, types: &[RootType]) -> Option<RootSummary> {
    let id = path.strip_prefix(work).ok()?.to_str()?;
    let bytes = fs::read(path).ok()?;
    let header = std::str::from_utf8(&bytes)
        .ok()
        .and_then(|source| RootHeader::read(split(source).front));
    if header.as_ref().and_then(supersession).is_some() {
        return None;
    }
    let text = String::from_utf8_lossy(&bytes);
    (header.is_some() || RootHeader::is_candidate(&text) || sits_in_a_type_folder(id, &text, types))
        .then(|| {
            let mut root = summary(id, header.as_ref(), types, store::hash(&bytes));
            if root.malformed {
                root.name = named(&root.name, &text);
            }
            root
        })
}

/// The title a root whose header cannot be used as one still says, read line by line, in place of its file name.
fn named(stem: &str, source: &str) -> String {
    let front = split(source).front;
    let readable = RootHeader::fault(front) == Some(vivarium_core::HeaderFault::MissingType);
    field(front, "title")
        .filter(|title| readable && !title.trim().is_empty())
        .unwrap_or_else(|| stem.to_owned())
}

/// A file with a readable header and no type that the author left in one of the kit's type folders:
/// it is a root that lost its type, so the navigator shows it instead of hiding it.
fn sits_in_a_type_folder(id: &str, text: &str, types: &[RootType]) -> bool {
    let in_folder = Path::new(id).components().nth(1).is_some_and(|part| {
        types
            .iter()
            .any(|kind| part.as_os_str() == Path::new(&kind.folder).as_os_str())
    });
    in_folder
        && !split(text).front.is_empty()
        && RootHeader::fault(split(text).front) == Some(vivarium_core::HeaderFault::MissingType)
}

pub(crate) fn create(
    store: &mut Store,
    work: &Path,
    kind: &RootType,
    group: Option<&str>,
    name: &str,
    date: &str,
) -> Result<OpenRoot, EngineError> {
    let text = template(kind, name.trim(), date);
    create_text(store, work, kind, group, name, text)
}

/// Writes a new root whose whole text is given, at the first free file name for its title.
pub(crate) fn create_text(
    store: &mut Store,
    work: &Path,
    kind: &RootType,
    group: Option<&str>,
    name: &str,
    text: String,
) -> Result<OpenRoot, EngineError> {
    let text = super::born(kind, &text);
    let directory = store::Directory::open(work)?;
    let folder = groups::folder_for(&directory, kind, group)?;
    let mut candidates = candidates(folder, name)?;
    candidates
        .find_map(|id| {
            match store.create_inside(&directory, &id, text.as_bytes(), group.is_none()) {
                Ok(()) => Some(Ok(OpenRoot {
                    work: work.to_owned(),
                    id: id.to_string_lossy().into_owned(),
                    revision: store::hash(text.as_bytes()),
                    document: Document::parse(text.clone()),
                    invalid_utf8: false,
                    convert_on_save: false,
                })),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => None,
                Err(error) => Some(Err(error.into())),
            }
        })
        .unwrap_or_else(no_filename)
}

fn no_filename<T>() -> Result<T, EngineError> {
    Err(EngineError::Invalid(
        "no root filename was available".to_owned(),
    ))
}

fn candidates(dir: PathBuf, name: &str) -> Result<impl Iterator<Item = PathBuf>, EngineError> {
    if name.trim().is_empty() {
        return Err(EngineError::Invalid("a root needs a name".to_owned()));
    }
    let stem = root_slug(name);
    Ok((1..=u32::MAX).map(move |n| {
        if n == 1 {
            dir.join(format!("{stem}.md"))
        } else {
            dir.join(format!("{stem}-{n}.md"))
        }
    }))
}

pub(crate) fn folder_slug(name: &str) -> String {
    let stem = name
        .split(|c: char| !c.is_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
        .to_lowercase();
    stem[..stem.floor_char_boundary(200)]
        .trim_end_matches('-')
        .to_owned()
}

pub(crate) fn root_slug(name: &str) -> String {
    let stem = folder_slug(name);
    match stem.as_str() {
        "" => "root".to_owned(),
        "index" | "log" => format!("root-{stem}"),
        _ => stem,
    }
}

pub(crate) fn proposed_root(
    kind: &RootType,
    name: &str,
    body: &str,
    (date, by): (&str, &str),
) -> String {
    let mut document = root_template(kind, name, date, by, true);
    document.push_str(body);
    if !document.ends_with('\n') {
        document.push('\n');
    }
    document
}

pub(crate) fn template(kind: &RootType, name: &str, date: &str) -> String {
    root_template(kind, name, date, "human:author", false)
}

fn root_template(
    kind: &RootType,
    name: &str,
    date: &str,
    generated_by: &str,
    verified: bool,
) -> String {
    let mut text = format!(
        "---\ntype: {}\ntitle: {}\nx-vivarium-alias: []\nstatus: draft\ngenerated: {{ by: {}, at: {} }}\n",
        quote(&kind.id),
        quote(name),
        quote(generated_by),
        quote(date)
    );
    if verified {
        text.push_str(&format!(
            "verified: {{ by: \"human:author\", at: {} }}\n",
            quote(date)
        ));
    }
    for field in &kind.fields {
        let empty = if field.structured { "[]" } else { "\"\"" };
        text.push_str(&format!("{}: {empty}\n", field.key));
    }
    text.push_str("---\n\n");
    text
}

/// What the data sheet at the top of the root's text says for a field: the pair whose key is the field's
/// label or one of its other names.
pub(crate) fn sheet_value(field: &RootField, sheet: &[vivarium_core::SheetPair]) -> Option<String> {
    let names: Vec<String> = std::iter::once(&field.label)
        .chain(&field.words)
        .map(|name| vivarium_core::normalize_name(name))
        .collect();
    sheet
        .iter()
        .find(|pair| names.contains(&vivarium_core::normalize_name(&pair.key)))
        .map(|pair| pair.value.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::default_kit;
    use crate::payload::{Block, BlockEdit, RootFieldEdit, Run};

    #[test]
    fn one_save_splices_prose_and_fields_and_refuses_a_later_outside_edit()
    -> Result<(), EngineError> {
        let work = tempfile::tempdir()?;
        let types = default_kit()?.root_types;
        let id = "roots/characters/nora-vance.md";
        let path = work.path().join(id);
        let source = include_str!("../../../../fixtures/roots/characters/nora-vance.md");
        store::create_dir(&work.path().join("roots/characters"))?;
        let mut store = Store::default();
        store.create(&path, source.as_bytes())?;
        let mut root = OpenRoot::read(work.path(), id)?;
        let view = root.view(&types);
        let saved = root.save(
            &mut store,
            &types,
            &view.revision,
            root_edits(view.blocks),
            None,
        )?;
        let expected = source
            .replace("'Vigila el puerto'", "'Custodia el puerto'")
            .replace("Miró el agua.", "Miró el agua. Volvió.");
        assert_eq!(fs::read_to_string(&path)?, expected);

        let outside = format!("{expected}\nUna edición hecha fuera.\n");
        fs::write(&path, &outside)?;
        let alias = RootEdits {
            dropped: None,
            confirm: None,
            blocks: None,
            fields: Vec::new(),
            records: Vec::new(),
            aliases: vec!["La vigía".to_owned()],
        };
        assert!(matches!(
            root.save(&mut store, &types, &saved.revision, alias, None),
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
            dropped: None,
            confirm: None,
            blocks: Some(blocks),
            records: Vec::new(),
            fields: vec![RootFieldEdit {
                key: "x-vivarium-role".to_owned(),
                value: "Custodia el puerto".to_owned(),
            }],
            aliases: Vec::new(),
        }
    }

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
            let types = crate::kit::registry()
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
            dropped: None,
            confirm: None,
            blocks: None,
            fields: Vec::new(),
            records: vec![RootRecordEdit {
                key: OWN_FIELDS.to_owned(),
                row: 1,
                values: vec![None, Some("Rubio, largo".to_owned())],
            }],
            aliases: Vec::new(),
        };
        root.save(&mut store, &types, &view.revision, edit, None)?;
        assert_eq!(
            fs::read_to_string(&path)?,
            OWN_SOURCE.replace("value: \"Rubio\"", "value: \"Rubio, largo\"")
        );
        Ok(())
    }

    /// A character with two fields of her own, an original in the archive and a part it comes from.
    const OWN_SOURCE: &str = "---\ntype: Character\ntitle: Nora Vance\nx-vivarium-age: \"18\"\nx-vivarium-fields:\n  - label: \"Barca\"\n    value: \"La Gaviota\"\n  - label: \"Pelo\"\n    value: \"Rubio\"\nsources:\n  - resource: \"../../archive/biblia/01-nora.md\"\n  - resource: \"../../branches/ep-1/parte-1.md\"\n---\n\nEmpieza.\n";

    #[test]
    fn a_template_collision_creates_a_distinct_draft_and_keeps_the_first_file()
    -> Result<(), EngineError> {
        let work = tempfile::tempdir()?;
        let types = default_kit()?.root_types;
        let kind = types
            .iter()
            .find(|kind| kind.id == "Place")
            .ok_or_else(unreadable)?;
        let mut store = Store::default();
        let first = create(
            &mut store,
            work.path(),
            kind,
            None,
            "El puerto",
            "2026-12-10",
        )?;
        let next = create(
            &mut store,
            work.path(),
            kind,
            None,
            "El puerto",
            "2026-12-11",
        )?;
        assert_eq!(first.id, "roots/places/el-puerto.md");
        assert_eq!(next.id, "roots/places/el-puerto-2.md");
        let expected = first.document.source();
        assert_eq!(fs::read_to_string(work.path().join(first.id))?, expected);
        assert!(expected.contains("generated: { by: \"human:author\", at: \"2026-12-10\" }"));
        assert_eq!(next.view(&types).status.as_deref(), Some("draft"));
        Ok(())
    }
}

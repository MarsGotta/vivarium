//! The two formats of a root. The kits say which old field answers to which property; everything
//! that reads old fields reads a converted root through [`seen`], and every writer of old fields
//! writes it through [`through_old`].

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::sync::OnceLock;

use vivarium_core::{
    CONNECTIONS, Holds, Kit, OldField, OldShape, PROPERTIES, PropertyMoment, RootHeader,
    convert_root, edit_old, field, has_old_fields, mark_new, old_view, split,
};

use crate::payload::RootType;
use crate::store::Directory;
use crate::tree::{self, Locations, Node};

/// The fields of one kind of root that become properties.
pub(crate) fn old_fields(kind: &RootType) -> Vec<OldField> {
    // What the work keeps in its notebook is not a root with properties.
    if kind.notebook {
        return Vec::new();
    }
    kind.fields
        .iter()
        .filter(|field| field.key != "sources" && field.old.as_deref() != Some("label"))
        .map(|field| {
            let (shape, holds) = match field.old.as_deref() {
                Some("knowers") => (OldShape::Knowers, Holds::WhoKnows),
                Some("unaware") => (OldShape::Unaware, Holds::WhoKnows),
                Some("members") => (OldShape::Members, Holds::Root),
                Some("uses") => (OldShape::Uses, Holds::TextPerRoot),
                _ => (
                    OldShape::Words,
                    Holds::read(field.holds.as_deref().unwrap_or("text")),
                ),
            };
            OldField {
                key: field.key.clone(),
                name: field
                    .property
                    .clone()
                    .unwrap_or_else(|| field.label.clone()),
                holds,
                shape,
            }
        })
        .collect()
}

/// The old fields of a type in every kit that ships, the first kit's first: a root is read the same
/// whichever work it is in. «Who knows» is said on any root, so every type, known or not, has its
/// two fields too.
pub(crate) fn old_fields_of(type_id: &str) -> &'static [OldField] {
    static FIELDS: OnceLock<BTreeMap<String, Vec<OldField>>> = OnceLock::new();
    let all = FIELDS.get_or_init(fields_by_type);
    all.get(type_id)
        .or_else(|| all.get(""))
        .map_or(&[], Vec::as_slice)
}

/// The fields of each type, and under no name those of a type no kit knows.
fn fields_by_type() -> BTreeMap<String, Vec<OldField>> {
    let mut all: BTreeMap<String, Vec<OldField>> = BTreeMap::from([(String::new(), Vec::new())]);
    let mut shared = Vec::new();
    for kind in crate::kit::registry()
        .iter()
        .flat_map(|kit| &kit.root_types)
    {
        let fields = old_fields(kind);
        let knowing = fields.iter().filter(|field| field.holds == Holds::WhoKnows);
        add_new(&mut shared, knowing);
        add_new(all.entry(kind.id.clone()).or_default(), fields.iter());
    }
    for (kind, fields) in &mut all {
        // The notebook's kinds are not roots with properties: they keep their format.
        if !fields.is_empty() || kind.is_empty() {
            add_new(fields, shared.iter());
        }
    }
    all
}

fn add_new<'a>(known: &mut Vec<OldField>, fields: impl Iterator<Item = &'a OldField>) {
    for field in fields {
        if !known.iter().any(|one| one.key == field.key) {
            known.push(field.clone());
        }
    }
}

/// [`old_fields_of`] the type a whole file says.
pub(crate) fn old_fields_of_file(source: &str) -> &'static [OldField] {
    fields_of(split(source).front)
}

fn fields_of(front: &str) -> &'static [OldField] {
    old_fields_of(&field(front, "type").unwrap_or_default())
}

/// The front matter as whoever reads old fields sees it. One in the old format is itself.
pub(crate) fn seen(front: &str) -> Cow<'_, str> {
    old_view(front, fields_of(front), None)
}

/// A whole file with its front matter [`seen`].
pub(crate) fn seen_file(source: &str) -> Cow<'_, str> {
    let parts = split(source);
    match seen(parts.front) {
        Cow::Borrowed(_) => Cow::Borrowed(source),
        Cow::Owned(front) => Cow::Owned(format!("{}{front}{}", parts.bom, parts.body)),
    }
}

/// Edits a front matter with a writer that only knows the old fields.
pub(crate) fn edit_front_old(
    front: &str,
    edit: impl FnOnce(&str) -> Option<String>,
) -> Option<String> {
    edit_old(front, fields_of(front), edit)
}

/// Whether a file still says something the old way.
pub(crate) fn old_fields_said(source: &str) -> bool {
    has_old_fields(split(source).front, old_fields_of_file(source))
}

/// Whether writing `after` over `before` turns a root to the new format.
pub(crate) fn turns(before: &str, after: &str) -> bool {
    old_fields_said(before) && matches!(seen_file(after), Cow::Owned(_))
}

/// The old keys of a file that cannot be turned into the new format, and so stay as they are.
pub(crate) fn kept_old_keys(source: &str) -> Vec<String> {
    convert_root(split(source).front, old_fields_of_file(source)).kept
}

/// A whole file with its old fields turned to properties.
pub(crate) fn turned(source: &str) -> String {
    let fields = old_fields_of_file(source);
    let parts = split(source);
    if !has_old_fields(parts.front, fields) {
        return source.to_owned();
    }
    let front = convert_root(parts.front, fields).front;
    format!("{}{front}{}", parts.bom, parts.body)
}

/// [`edit_front_old`] for a writer of whole files: what it changes in the text stays as it wrote it.
pub(crate) fn through_old<E>(
    file: &str,
    edit: impl FnOnce(&str) -> Result<String, E>,
    refused: impl FnOnce() -> E,
) -> Result<String, E> {
    let seen = seen_file(file);
    if matches!(seen, Cow::Borrowed(_)) {
        return edit(file);
    }
    let written = edit(&seen)?;
    let after = split(&written);
    let before = split(file);
    let front =
        edit_front_old(before.front, |_| Some(after.front.to_owned())).ok_or_else(refused)?;
    Ok(format!("{}{front}{}", before.bom, after.body))
}

/// Rewrites the paths that properties and connections hold, when a file moved. `rebase` answers
/// only for what is a path: the words of a value are offered to it too.
pub(crate) fn rebase_new(front: &str, rebase: impl Fn(&str) -> Option<String>) -> Option<String> {
    const VALUES: [&str; 7] = ["values", "value", "since", "who", "of", "planned", "in"];
    let front = RootHeader::read(front)?.rewrite_paths(PROPERTIES, &VALUES, &rebase)?;
    RootHeader::read(&front)?.rewrite_paths(CONNECTIONS, &["with", "labels", "since"], &rebase)
}

/// The branches in the order of the telling, and where one of them is asked about. A branch that
/// holds others stands for the last of them.
pub(crate) struct Telling<'a> {
    nodes: Vec<&'a str>,
    locations: &'a Locations,
    at: usize,
}

impl<'a> Telling<'a> {
    pub(crate) fn new(nodes: &'a [Node], locations: &'a Locations, at: usize) -> Self {
        let nodes: Vec<&str> = nodes.iter().map(|node| node.id.as_str()).collect();
        let folder = nodes.get(at).and_then(|id| id.strip_suffix("branch.md"));
        let at = folder
            .and_then(|folder| nodes.iter().rposition(|id| id.starts_with(folder)))
            .unwrap_or(at);
        Self {
            nodes,
            locations,
            at,
        }
    }

    /// Whether something said from `since`, as the root `id` writes it, holds here.
    pub(crate) fn holds(&self, id: &str, since: &str) -> bool {
        since == "always" || self.position(id, since).is_some_and(|at| at <= self.at)
    }

    /// The position of the branch asked about.
    pub(crate) fn at(&self) -> usize {
        self.at
    }

    /// The position of the branch `since` names, as the root `id` writes it.
    pub(crate) fn position(&self, id: &str, since: &str) -> Option<usize> {
        let path = super::concepts::reference_path(id, since)?;
        let now = self.locations.current(path.to_str()?);
        self.nodes.iter().position(|node| *node == now)
    }

    /// A front matter of the root `id` seen as the old fields, with what holds here.
    pub(crate) fn seen<'f>(&self, id: &str, front: &'f str) -> Cow<'f, str> {
        let position = |since: &str| self.position(id, since);
        let moment = PropertyMoment {
            position: &position,
            branch: self.at,
        };
        old_view(front, fields_of(front), Some(&moment))
    }
}

/// A root's file as it reads at `branch`: the old fields with what holds there. A file in the old
/// format, or a branch that is not there, is itself.
pub(crate) fn as_of(work: &Directory, kit: &Kit, id: &str, file: &str, branch: &str) -> String {
    let parts = split(file);
    let told = || {
        let nodes = tree::scan_open(work, kit);
        let at = nodes.iter().position(|node| node.id == branch)?;
        let locations = Locations::read(work).ok()?;
        let telling = Telling::new(&nodes, &locations, at);
        Some(telling.seen(id, parts.front).into_owned())
    };
    if parts.front.is_empty() {
        return file.to_owned();
    }
    let front = told().unwrap_or_else(|| parts.front.to_owned());
    format!("{}{front}{}", parts.bom, parts.body)
}

/// The texts two sides wrote of one file, and what they started from, in the same format: when
/// one side of a root is already in the new one, the other's old fields are turned before they are
/// joined, so that what it said lands on the property and no old key comes back. `path` is inside
/// the space.
pub(crate) fn alike<'a>(
    path: &str,
    [base, ours, theirs]: [Option<&'a str>; 3],
) -> [Option<Cow<'a, str>>; 3] {
    let new =
        |text: Option<&str>| text.is_some_and(|text| matches!(seen_file(text), Cow::Owned(_)));
    let root = path
        .split_once('/')
        .is_some_and(|(_, inside)| super::is_root_file(std::path::Path::new(inside)));
    let turn = root && (new(ours) || new(theirs));
    [base, ours, theirs].map(|text| {
        text.map(|text| match turn {
            true => Cow::Owned(turned(text)),
            false => Cow::Borrowed(text),
        })
    })
}

/// The text of a root just made, in the new format (E134). What the work keeps in its notebook is
/// not a root with properties and stays as it is.
pub(crate) fn born(kind: &RootType, text: &str) -> String {
    if kind.notebook {
        return text.to_owned();
    }
    new_format(text)
}

/// A whole file of a new root in the new format.
pub(crate) fn new_format(text: &str) -> String {
    let turned = turned(text);
    let parts = split(&turned);
    if parts.front.is_empty() {
        return turned;
    }
    format!("{}{}{}", parts.bom, mark_new(parts.front), parts.body)
}

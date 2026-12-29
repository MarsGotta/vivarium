//! The settings of a tree that its species decides: `species.md` is written when the author changes
//! one of them, and the names the work kept in `.vivarium/types.json` and in its outline move into it.

use std::path::Path;

use vivarium_core::{Data, DataStep, key, set, shipped_species, split, valid_type_id};

use super::templates::Held;

type Change = (std::path::PathBuf, Option<String>);
use super::{Engine, EngineEvent, lock};
use crate::error::EngineError;
use crate::species_kit::FREE_KIT;
use crate::store::{self, Directory, Store};
use crate::templates::{SPECIES, SpeciesEdit, SpeciesLevel, SpeciesView};
use crate::work_types;

const NAME_LIMIT: usize = 40;
const EMPTY: &str = "---\ntype: Species\n---\n";

fn invalid(why: &str) -> EngineError {
    EngineError::Invalid(why.to_owned())
}

impl Engine {
    /// Changes settings of the tree, keeping them in `species.md`. The first time, and whenever the
    /// species or the levels change, a version is saved before.
    ///
    /// # Errors
    /// When the work is not there, two levels share a name, or the file cannot be written.
    pub fn set_species(
        &self,
        work_id: &str,
        edit: &SpeciesEdit,
    ) -> Result<SpeciesView, EngineError> {
        let current = self.species(work_id)?;
        let levels = edit
            .levels
            .as_deref()
            .map(|levels| checked(levels, &current.levels))
            .transpose()?;
        let marked = edit.levels.is_some() || edit.species.is_some();
        self.write_species(work_id, &current, edit, levels.as_deref(), marked)?;
        self.species(work_id)
    }

    /// The level of a type the author saved says what the type says.
    pub(super) fn keep_level(
        &self,
        work_id: &str,
        id: &str,
        said: Option<SpeciesLevel>,
    ) -> Result<(), EngineError> {
        let current = self.species(work_id)?;
        let mut levels = current.levels.clone();
        let at = levels.iter().position(|level| level.id == id);
        match (at, said) {
            (Some(at), Some(said)) => levels[at] = said,
            (None, Some(said)) => levels.push(said),
            (Some(at), None) => {
                levels.remove(at);
            }
            (None, None) => {}
        }
        let edit = SpeciesEdit::default();
        self.write_species(work_id, &current, &edit, Some(&levels), false)
    }

    fn write_species(
        &self,
        work_id: &str,
        current: &SpeciesView,
        edit: &SpeciesEdit,
        levels: Option<&[SpeciesLevel]>,
        marked: bool,
    ) -> Result<(), EngineError> {
        let held = self.held(work_id)?;
        let mut state = lock(&self.state);
        let _files = store::review::lock_at(held.directory())?;
        if let Some((new_file, next)) = changed_file(held.directory(), current, edit, levels)? {
            let aside = moved(held.directory(), current, edit)?;
            let change = (Path::new(SPECIES).to_path_buf(), Some(next));
            // A new file is a version of its own: what was before has none.
            if marked || new_file {
                self.keep_before(&held, &change, aside.as_ref())?;
            }
            put(&mut state.store, &held, change, aside)?;
        }
        drop(_files);
        drop(state);
        let _ = self.events.send(EngineEvent::VersionsChanged);
        Ok(())
    }

    /// The version before the species or the levels change, with the Zeed when its questions move.
    fn keep_before(
        &self,
        held: &Held,
        change: &Change,
        aside: Option<&Change>,
    ) -> Result<(), EngineError> {
        // A tree with no species.md yet keeps the version on its index.
        let index = (Path::new("index.md").to_path_buf(), None);
        let changes: Vec<Change> = std::iter::once(change)
            .chain(aside)
            .cloned()
            .chain([index])
            .collect();
        held.keep_as(&changes, &(self.now)(), BEFORE)
    }
}

const ZEED: &str = "zeed.md";
const UNSORTED: &str = "## Sin clasificar";

/// When a fact is firm, as `species.md` says it: how the work comes out decides, and this agrees with it.
pub(super) fn firm_at(released: &str) -> &'static str {
    if released == "installments" {
        "publish"
    } else {
        "approve"
    }
}

/// The Zeed once the questions the new species does not ask go under «Sin clasificar», at the end,
/// with their words as they were. None when there is nothing to move.
fn unasked(
    directory: &Directory,
    asked: &[String],
    species: &str,
) -> Result<Option<Change>, EngineError> {
    let Ok(bytes) = directory.read(Path::new(ZEED)) else {
        return Ok(None);
    };
    let source = String::from_utf8(bytes).map_err(|_| invalid("zeed.md is not text"))?;
    let kept = shipped_species(species).zeed;
    let gone = |heading: &str| {
        let is = |name: &String| name.eq_ignore_ascii_case(heading);
        asked.iter().any(is) && !kept.iter().any(is)
    };
    Ok(moved_under(&source, gone).map(|text| (ZEED.into(), Some(text))))
}

/// `source` with the sections `gone` picks put at its end, one heading deeper, under «Sin clasificar».
fn moved_under(source: &str, gone: impl Fn(&str) -> bool) -> Option<String> {
    let (mut stays, mut goes, mut unsorted) = (String::new(), String::new(), false);
    let mut moving = false;
    for line in source.split_inclusive('\n') {
        if let Some(heading) = line.strip_prefix("## ") {
            unsorted |= line.trim_end() == UNSORTED;
            moving = gone(heading.trim());
        }
        if !moving {
            stays.push_str(line);
        } else if line.starts_with("## ") {
            goes.push('#');
            goes.push_str(line);
        } else {
            goes.push_str(line);
        }
    }
    if goes.is_empty() {
        return None;
    }
    let heading = if unsorted {
        String::new()
    } else {
        format!("{UNSORTED}\n\n")
    };
    Some(format!(
        "{}\n\n{heading}{}\n",
        stays.trim_end(),
        goes.trim_end()
    ))
}

/// The name of the version kept before the species or the levels change.
const BEFORE: &str = "Antes de cambiar de especie";

fn read(directory: &Directory) -> Result<Option<String>, EngineError> {
    let bytes = directory.read(Path::new(SPECIES)).ok();
    bytes
        .map(|bytes| String::from_utf8(bytes).map_err(|_| invalid("species.md is not text")))
        .transpose()
}

/// The `species.md` a new free work starts with: how the author divides it and how it comes out.
pub(super) fn starting(form: &str, levels: &[SpeciesLevel]) -> Result<String, EngineError> {
    let species = shipped_species(FREE_KIT);
    let view = SpeciesView {
        id: species.id,
        title: species.title,
        levels: Vec::new(),
        numbers: species.numbers,
        outline_name: species.outline_name,
        material_name: species.material_name,
        released: form.to_owned(),
        firm_at: firm_at(form).to_owned(),
        goes_out: species.goes_out,
        dash: species.dash,
        zeed: species.zeed,
        tone: species.tone,
        readings: species.readings,
        own: false,
    };
    let levels = checked(levels, &[])?;
    written(None, &view, &SpeciesEdit::default(), Some(&levels))
}

/// What the species file says now, when the edit changes it, and whether there was none.
fn changed_file(
    directory: &Directory,
    current: &SpeciesView,
    edit: &SpeciesEdit,
    levels: Option<&[SpeciesLevel]>,
) -> Result<Option<(bool, String)>, EngineError> {
    let before = read(directory)?;
    let next = written(before.as_deref(), current, edit, levels)?;
    Ok((before.as_deref() != Some(next.as_str())).then(|| (before.is_none(), next)))
}

/// The Zeed rewritten when another species no longer asks some of its questions.
fn moved(
    directory: &Directory,
    current: &SpeciesView,
    edit: &SpeciesEdit,
) -> Result<Option<Change>, EngineError> {
    match edit.species.as_deref() {
        Some(species) => unasked(directory, &current.zeed, species),
        None => Ok(None),
    }
}

/// Writes the species file, and the Zeed when its questions moved.
fn put(
    store: &mut Store,
    held: &Held,
    change: Change,
    aside: Option<Change>,
) -> Result<(), EngineError> {
    stored(store, held, change)?;
    match aside {
        Some((path, text)) => held.write(store, &path, text),
        None => Ok(()),
    }
}

/// Writes the species file; the name of the outline is its own from now on.
fn stored(
    store: &mut Store,
    held: &Held,
    (path, text): (std::path::PathBuf, Option<String>),
) -> Result<(), EngineError> {
    held.write(store, &path, text)?;
    work_types::forget_outline_name(store, held.directory())
}

/// The levels as they will be written: named, each name once, and each with an id of its own.
fn checked(
    levels: &[SpeciesLevel],
    before: &[SpeciesLevel],
) -> Result<Vec<SpeciesLevel>, EngineError> {
    let mut checked: Vec<SpeciesLevel> = Vec::new();
    for level in levels {
        let mut level = named(level)?;
        let same =
            |one: &SpeciesLevel| one.singular.to_lowercase() == level.singular.to_lowercase();
        if checked.iter().any(same) {
            return Err(invalid("there is a level with that name already"));
        }
        if level.id.is_empty() || checked.iter().any(|one| one.id == level.id) {
            level.id = free_id(levels, before, &checked);
        }
        if !valid_type_id(&level.id) {
            return Err(invalid("the level's identifier is not valid"));
        }
        checked.push(level);
    }
    Ok(checked)
}

fn named(level: &SpeciesLevel) -> Result<SpeciesLevel, EngineError> {
    let clean = |word: &str| word.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut level = level.clone();
    level.singular = clean(&level.singular);
    level.plural = clean(&level.plural);
    if level.singular.is_empty() || level.singular.chars().count() > NAME_LIMIT {
        return Err(invalid("the name of a level is empty or too long"));
    }
    if level.plural.is_empty() {
        level.plural.clone_from(&level.singular);
    }
    if level.gender != "feminine" {
        "masculine".clone_into(&mut level.gender);
    }
    Ok(level)
}

/// `n1`, `n2`…: the first that no level has, before or after.
fn free_id(next: &[SpeciesLevel], before: &[SpeciesLevel], named: &[SpeciesLevel]) -> String {
    let taken = |id: &str| {
        let mut all = next.iter().chain(before).chain(named);
        all.any(|level| level.id == id)
    };
    let mut number = 1;
    while taken(&format!("n{number}")) {
        number += 1;
    }
    format!("n{number}")
}

/// The whole file after the edit: a new one says everything the tree decides today.
fn written(
    before: Option<&str>,
    current: &SpeciesView,
    edit: &SpeciesEdit,
    levels: Option<&[SpeciesLevel]>,
) -> Result<String, EngineError> {
    let mut entries = match before {
        Some(_) => Vec::new(),
        None => everything(current),
    };
    if let Some(species) = edit.species.as_deref().filter(|id| *id != current.id) {
        entries.extend(of_species(species));
    }
    entries.extend(chosen(edit));
    // When what a fact is firm at may have moved, it is written again with how the work comes out.
    if edit.species.is_some() || edit.released.is_some() {
        let released = edit.released.as_deref().unwrap_or(&current.released);
        entries.push(("x-vivarium-firm-at", Data::text(firm_at(released))));
    }
    if let Some(levels) = levels {
        entries.push(("x-vivarium-levels", level_list(levels)));
    }
    let source = before.unwrap_or(EMPTY);
    let parts = split(source);
    let front = entries
        .iter()
        .try_fold(parts.front.to_owned(), |front, (name, value)| {
            let path: [DataStep; 1] = [key(name)];
            set(&front, &path, value)
        })
        .ok_or_else(|| invalid("species.md cannot be edited"))?;
    Ok(format!("{}{front}{}", parts.bom, parts.body))
}

type Entry = (&'static str, Data);

fn words(list: &[String]) -> Data {
    Data::List(list.iter().map(|word| Data::text(word)).collect())
}

fn level_list(levels: &[SpeciesLevel]) -> Data {
    let entry = |name: &str, value: Data| (name.to_owned(), value);
    let level = |level: &SpeciesLevel| {
        Data::Map(vec![
            entry("id", Data::text(&level.id)),
            entry("singular", Data::text(&level.singular)),
            entry("plural", Data::text(&level.plural)),
            entry("gender", Data::text(&level.gender)),
            entry("numbered", Data::Bool(level.numbered)),
        ])
    };
    Data::List(levels.iter().map(level).collect())
}

fn everything(view: &SpeciesView) -> Vec<Entry> {
    vec![
        ("title", Data::text(&view.title)),
        ("x-vivarium-species", Data::text(&view.id)),
        ("x-vivarium-levels", level_list(&view.levels)),
        ("x-vivarium-numbers", Data::text(&view.numbers)),
        ("x-vivarium-outline-name", Data::text(&view.outline_name)),
        ("x-vivarium-material-name", Data::text(&view.material_name)),
        ("x-vivarium-released", Data::text(&view.released)),
        ("x-vivarium-firm-at", Data::text(&view.firm_at)),
        ("x-vivarium-goes-out", Data::text(&view.goes_out)),
        ("x-vivarium-dash", Data::text(&view.dash)),
        ("x-vivarium-zeed", words(&view.zeed)),
        ("x-vivarium-tone", words(&view.tone)),
        ("x-vivarium-readings", words(&view.readings)),
    ]
}

/// What another species brings: how the tree is divided and comes out stays as the author has it.
fn of_species(id: &str) -> Vec<Entry> {
    let species = shipped_species(id);
    vec![
        ("title", Data::text(&species.title)),
        ("x-vivarium-species", Data::text(&species.id)),
        ("x-vivarium-dash", Data::text(&species.dash)),
        ("x-vivarium-zeed", words(&species.zeed)),
        ("x-vivarium-tone", words(&species.tone)),
        ("x-vivarium-readings", words(&species.readings)),
    ]
}

fn chosen(edit: &SpeciesEdit) -> Vec<Entry> {
    let said = [
        ("x-vivarium-numbers", &edit.numbers),
        ("x-vivarium-outline-name", &edit.outline_name),
        ("x-vivarium-material-name", &edit.material_name),
        ("x-vivarium-released", &edit.released),
        ("x-vivarium-goes-out", &edit.goes_out),
        ("x-vivarium-dash", &edit.dash),
    ];
    said.into_iter()
        .filter_map(|(name, word)| Some((name, Data::text(word.as_deref()?))))
        .collect()
}

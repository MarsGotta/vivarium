//! What a work's own files say of its kit: `index.md`, `species.md` and `.vivarium/types.json`. It is the one reader of
//! `species.md`, and one value reads each file at most once, when asked: a command makes one and drops it, so the files
//! stay the only truth.

use std::borrow::Cow;
use std::cell::OnceCell;
use std::path::{Path, PathBuf};

use vivarium_core::{Kit, Species, read_front, split, yaml_text};

use crate::base::reads;
use crate::kit::species::{SPECIES, read_species, shaped};
use crate::kit::{KitData, WORK_TYPES, by_front, changed, file_of, for_form, with_work_types};

pub(crate) struct KitFiles {
    work: PathBuf,
    index: OnceCell<Option<String>>,
    species: OnceCell<Option<String>>,
}

impl KitFiles {
    pub(crate) fn new(work: &Path) -> Self {
        Self {
            work: work.to_owned(),
            index: OnceCell::new(),
            species: OnceCell::new(),
        }
    }

    /// The front matter of the work's `index.md`.
    pub(crate) fn index_front(&self) -> Option<&str> {
        let source = self
            .index
            .get_or_init(|| reads::read_to_string(self.work.join("index.md")).ok());
        source.as_deref().map(|source| split(source).front)
    }

    fn species_source(&self) -> Option<&str> {
        let source = self
            .species
            .get_or_init(|| reads::read_to_string(self.work.join(SPECIES)).ok());
        source.as_deref()
    }

    /// The work's own species file, read.
    pub(crate) fn species(&self) -> Option<Species> {
        self.species_source().map(read_species)
    }

    /// A word the work's `species.md` says of itself, when it has one.
    pub(crate) fn species_word(&self, key: &str) -> Option<String> {
        let front = read_front(split(self.species_source()?).front)?;
        let word = front.get(key)?.word()?;
        let word = word.trim();
        (!word.is_empty()).then(|| word.to_owned())
    }

    /// The form the work's `index.md` names, when it names one.
    pub(crate) fn form(&self) -> Option<String> {
        yaml_text(self.index_front()?, "x-vivarium-form").map(|form| form.trim().to_owned())
    }

    /// The kit of the work, when its `index.md` names one Vivarium knows.
    ///
    /// The one place where a work gets its kit: a work with a `species.md` that names another species
    /// is read with that species' criteria, readings, templates and pages, and keeps its own branches.
    pub(crate) fn data(&self) -> Option<&'static KitData> {
        let named = by_front(self.index_front()?)?;
        let species = self.species().map(|species| species.id);
        let turned = species.and_then(|species| {
            changed()
                .iter()
                .find(|(from, data)| *from == named.kit.id && data.kit.id == species)
        });
        Some(turned.map_or(named, |(_, data)| data))
    }

    /// `kit` as the work uses it: its form's preset, the types the work added or changed, and its species.
    pub(crate) fn shape<'k>(&self, kit: &'k Kit) -> Cow<'k, Kit> {
        let form = self
            .index_front()
            .and_then(|front| yaml_text(front, "x-vivarium-form"));
        let shaped_by_form = form.map_or(Cow::Borrowed(kit), |form| for_form(kit, &form));
        let typed = match reads::read(self.work.join(WORK_TYPES)) {
            Ok(bytes) => Cow::Owned(with_work_types(&shaped_by_form, &bytes)),
            Err(_) => shaped_by_form,
        };
        match self.species() {
            Some(species) => Cow::Owned(shaped(typed.into_owned(), &species)),
            None => typed,
        }
    }

    /// Whether the work comes out in installments: what its `species.md` says, or else the form it was made with.
    pub(crate) fn installments(&self, kit: &Kit) -> bool {
        if let Some(said) = self.species_word("x-vivarium-released") {
            return said == "installments";
        }
        let Some(file) = file_of(kit) else {
            return false;
        };
        let form = self.form().unwrap_or_else(|| file.default_form.clone());
        file.forms
            .iter()
            .any(|choice| choice.choice.id == form && choice.installments)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn a_work_kit_is_resolved_from_one_reading_of_each_file()
    -> Result<(), Box<dyn std::error::Error>> {
        let folder = tempfile::tempdir()?;
        let work = folder.path();
        fs::create_dir_all(work.join(".vivarium"))?;
        fs::write(
            work.join("index.md"),
            "---\nx-vivarium-kit: long-form-narrative\nx-vivarium-form: serial\n---\n",
        )?;
        fs::write(
            work.join(SPECIES),
            "---\nx-vivarium-species: long-form-narrative\n---\n",
        )?;
        fs::write(work.join(WORK_TYPES), "{\"types\":[]}")?;
        let (installments, reads) = reads::under(work, || {
            let files = KitFiles::new(work);
            let kit = files.data().map(|data| files.shape(&data.kit));
            kit.map(|kit| files.installments(&kit))
        });
        assert_eq!(installments, Some(true));
        let once = |name: &str| (name.to_owned(), 1);
        assert_eq!(reads, [once(WORK_TYPES), once("index.md"), once(SPECIES)]);
        Ok(())
    }

    #[test]
    fn a_word_of_the_species_is_the_one_the_whole_species_reads()
    -> Result<(), Box<dyn std::error::Error>> {
        let folder = tempfile::tempdir()?;
        let source = "---\ntype: Species\nx-vivarium-material-name: 1984\n---\n";
        fs::write(folder.path().join(SPECIES), source)?;
        let files = KitFiles::new(folder.path());
        let whole = files.species().map(|species| species.material_name);
        assert_eq!(files.species_word("x-vivarium-material-name"), whole);
        Ok(())
    }
}

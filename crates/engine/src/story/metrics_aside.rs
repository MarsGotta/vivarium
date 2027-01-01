//! What the author set aside in Métricas: the questions she said are fine, the parts whose even pace is on purpose, the
//! words that are not to be counted and whose a name two roots share is. It is her choice, not a cache: one small file in the
//! work's `.vivarium/`, written through the store. A missing or damaged file reads as nothing set aside.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::base::error::EngineError;
use crate::store::{self, Directory, Store};

/// Where the file is, inside the work. It travels to the phone (`cloud/hidden.rs`).
pub(crate) const AT: &str = ".vivarium/metrics-set-aside.json";

/// A question set aside, with the fact it was about: it comes back only when the fact is another one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Answered {
    pub(crate) key: String,
    pub(crate) fact: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Aside {
    pub(crate) questions: Vec<Answered>,
    /// The parts whose stretch of even pace is on purpose.
    pub(crate) level: Vec<String>,
    /// The words and phrases not to count.
    pub(crate) words: Vec<String>,
    /// The root a shared name is, by the name as it is compared.
    pub(crate) names: BTreeMap<String, String>,
}

impl Aside {
    pub(crate) fn answered(&self, key: &str, fact: &str) -> bool {
        self.questions
            .iter()
            .any(|found| found.key == key && found.fact == fact)
    }
}

/// One thing the author sets aside, or takes back.
#[derive(Debug, Clone, Deserialize, TS)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum AsideChange {
    /// «Está bien así».
    Question { key: String, fact: String },
    /// Takes one «Está bien así» back.
    ShowQuestion { key: String },
    /// «Volver a mostrar».
    ShowQuestions,
    /// «Es a propósito», for a part.
    Level { part: String, on: bool },
    /// «No contar esta palabra», or counting it again.
    Word { word: String, on: bool },
    /// Whose a shared name is; none to ask again.
    Name { name: String, root: Option<String> },
}

impl Aside {
    fn change(&mut self, change: AsideChange) {
        match change {
            AsideChange::Question { key, fact } => {
                self.questions.retain(|found| found.key != key);
                self.questions.push(Answered { key, fact });
            }
            AsideChange::ShowQuestion { key } => self.questions.retain(|found| found.key != key),
            AsideChange::ShowQuestions => self.questions.clear(),
            AsideChange::Level { part, on } => set(&mut self.level, part, on),
            AsideChange::Word { word, on } => set(&mut self.words, word, on),
            AsideChange::Name { name, root: None } => {
                self.names.remove(&name);
            }
            AsideChange::Name {
                name,
                root: Some(root),
            } => {
                self.names.insert(name, root);
            }
        }
    }
}

fn set(list: &mut Vec<String>, entry: String, on: bool) {
    list.retain(|found| *found != entry);
    if on {
        list.push(entry);
    }
}

fn relative() -> PathBuf {
    PathBuf::from(AT)
}

/// What the author set aside; nothing when the file is not there or cannot be read.
pub(crate) fn read(work: &Directory) -> Aside {
    store::review::read_sidecar(work, relative())
        .and_then(|file| file.decode())
        .ok()
        .flatten()
        .unwrap_or_default()
}

/// Sets one thing aside, or takes it back.
pub(crate) fn change(
    store: &mut Store,
    work: &Directory,
    change: AsideChange,
) -> Result<(), EngineError> {
    let _files = store::review::lock_at(work)?;
    let mut file = store::review::read_sidecar(work, relative())?;
    let before: Aside = file.decode().ok().flatten().unwrap_or_default();
    let mut after = before.clone();
    after.change(change);
    if after == before {
        return Ok(());
    }
    file.save(store, &after)?;
    store.versioned_paths(work.path(), &[&relative()]);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn work() -> Result<(tempfile::TempDir, Directory), Box<dyn std::error::Error>> {
        let folder = tempfile::tempdir()?;
        let directory = Directory::open(folder.path())?;
        Ok((folder, directory))
    }

    fn question(fact: &str) -> AsideChange {
        AsideChange::Question {
            key: "absent:ada".to_owned(),
            fact: fact.to_owned(),
        }
    }

    #[test]
    fn what_is_set_aside_is_kept_in_one_file_and_taken_back()
    -> Result<(), Box<dyn std::error::Error>> {
        let (folder, work) = work()?;
        let mut store = Store::default();
        assert_eq!(
            read(&work),
            Aside::default(),
            "no file is nothing set aside"
        );
        change(&mut store, &work, question("part-5"))?;
        change(
            &mut store,
            &work,
            AsideChange::Word {
                word: "mirar".to_owned(),
                on: true,
            },
        )?;
        assert!(folder.path().join(AT).is_file());
        assert!(read(&work).answered("absent:ada", "part-5"));
        assert!(
            !read(&work).answered("absent:ada", "part-9"),
            "another fact asks again"
        );
        change(&mut store, &work, AsideChange::ShowQuestions)?;
        assert!(read(&work).questions.is_empty());
        assert_eq!(read(&work).words, ["mirar"]);
        Ok(())
    }

    #[test]
    fn a_damaged_file_reads_as_nothing_and_is_written_anew()
    -> Result<(), Box<dyn std::error::Error>> {
        let (folder, work) = work()?;
        std::fs::create_dir_all(folder.path().join(".vivarium"))?;
        std::fs::write(folder.path().join(AT), "{ not json")?;
        assert_eq!(read(&work), Aside::default());
        change(&mut Store::default(), &work, question("part-5"))?;
        assert_eq!(read(&work).questions.len(), 1);
        Ok(())
    }
}

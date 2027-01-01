//! What a kind of writing calls its things comes from its kit, as data: the code is the same for a novel, a guide and a book of
//! poems. Much of it was written for a novel, so the words it still says are counted by domain, and the counts only go down.

use crate::source::{Source, sources_of};
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::path::Path;

/// In any letter case, alone or inside a name. A letter of a text is called `letter`.
const WORDS: [&str; 7] = [
    "chapter",
    "character",
    "episode",
    "secret",
    "capítulo",
    "capitulo",
    "personaje",
];

/// The crates of the app and, for each domain of each one, how many times its code or its strings still say one of the words,
/// what it only asks for in a `use` left out. A domain that is not here says none.
const STILL: [(&str, &[(&str, usize)]); 4] = [
    (
        "crates/core",
        &[
            ("bring_in", 20),
            ("canon", 22),
            ("changes", 2),
            ("kit", 1),
            ("story", 59),
        ],
    ),
    (
        "crates/engine",
        &[
            ("base", 8),
            ("bring_in", 251),
            ("kit", 7),
            ("language", 10),
            ("material", 8),
            ("story", 247),
            ("team", 134),
            ("voice", 19),
        ],
    ),
    ("crates/mobile", &[]),
    ("src-tauri", &[]),
];

/// What a file says itself. A name it only asks for in a `use` is counted where it is made, so that a file can be split.
fn own(said: &str) -> String {
    let mut asking = false;
    let mut kept = String::with_capacity(said.len());
    for line in said.lines() {
        let before = line.trim_start().split_once("use ").map(|(was, _)| was);
        asking |= before.is_some_and(|was| was.is_empty() || was.starts_with("pub"));
        if !asking {
            kept.push_str(line);
            kept.push('\n');
        }
        asking &= !line.trim_end().ends_with(';');
    }
    kept.to_lowercase()
}

fn uses(file: &Source) -> usize {
    let said = own(&file.said);
    WORDS.iter().map(|word| said.matches(word).count()).sum()
}

/// What each domain of a crate says now, the ones that say nothing left out.
fn counted(files: &[Source]) -> BTreeMap<&str, usize> {
    let mut found = BTreeMap::new();
    for file in files {
        if let (Some(domain), uses @ 1..) = (file.module.first(), uses(file)) {
            *found.entry(domain.as_str()).or_insert(0) += uses;
        }
    }
    found
}

#[test]
fn no_domain_says_more_words_of_one_kind_of_writing_than_it_did() -> Result<(), Box<dyn Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut changed = Vec::new();
    for (home, known) in STILL {
        let files = sources_of(&root.join(home).join("src"))?;
        assert!(!files.is_empty(), "there is code to read in {home}");
        let now = counted(&files);
        let known: BTreeMap<&str, usize> = known.iter().copied().collect();
        let domains: BTreeSet<&str> = now.keys().chain(known.keys()).copied().collect();
        for domain in domains {
            let (was, is) = (
                known.get(domain).copied().unwrap_or(0),
                now.get(domain).copied().unwrap_or(0),
            );
            if was != is {
                changed.push(format!("{home} {domain}: {was} -> {is}"));
            }
        }
    }
    assert!(
        changed.is_empty(),
        "where a count rose, take the word from the kit instead; where it fell, write the new number in STILL: {changed:#?}"
    );
    Ok(())
}

#[test]
fn a_word_counts_in_a_name_and_in_a_string_and_not_in_a_comment_a_test_or_a_use() {
    let (module, code) = (vec!["story".to_owned()], String::new());
    let asked = "pub(crate) use super::{\n    chapters, episodes,\n};\nuse crate::secret;\n";
    let said = format!("{asked}struct CharacterFunction; fn a() {{ is(\"Capítulos\"); }}");
    assert_eq!(uses(&Source { module, code, said }), 2);
}

//! The core is pure: it has no files, processes, network, environment, threads or clock. What it needs of them is given to it.
//! And it is a folder for each subject, where none knows one that comes after it.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

/// What would make a result depend on something that was not given.
const OUTSIDE: [&str; 10] = [
    "std::env",
    "std::fs",
    "std::io",
    "std::net",
    "std::os",
    "std::process",
    "std::thread",
    "std::time",
    "SystemTime",
    // Whose clock it is: `Instant`, `Local`, `Utc`.
    "::now(",
];

/// The files of the core, without the ones that only test it.
fn files(folder: &Path, found: &mut Vec<PathBuf>) -> Result<(), Box<dyn Error>> {
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_dir() {
            files(&path, found)?;
        } else if path.extension().is_some_and(|kind| kind == "rs")
            && path.file_stem().is_some_and(|name| name != "tests")
        {
            found.push(path);
        }
    }
    Ok(())
}

/// The lines of a file that are not only for its tests, each with its number. No brace has to be counted: rustfmt, which the
/// form gate holds, closes an item at the indentation where it opens.
fn shipped(source: &str) -> Vec<(usize, &str)> {
    let mut lines = (1..).zip(source.lines());
    let mut kept = Vec::new();
    while let Some((at, line)) = lines.next() {
        match line.split_once("#[cfg(test)]") {
            Some((indent, "")) if indent.trim().is_empty() => skip_item(indent, &mut lines),
            _ => kept.push((at, line)),
        }
    }
    kept
}

fn skip_item<'a>(indent: &str, lines: &mut impl Iterator<Item = (usize, &'a str)>) {
    // A comma ends a field or an arm, which closes at no line of its own.
    let ends = |line: &str| line.ends_with([';', '}', ',']);
    let mut item = lines
        .map(|(_, line)| line)
        .skip_while(|line| line.trim_start().starts_with("#["));
    if item.next().is_some_and(|first| !ends(first)) {
        item.find(|line| {
            let closes = |rest: &str| rest.starts_with(['}', ')', ']']) && ends(rest);
            line.strip_prefix(indent).is_some_and(closes)
        });
    }
}

/// The names from outside that a file of the core says, each with its line.
fn reaches(source: &str) -> Vec<(usize, &'static str)> {
    shipped(source)
        .into_iter()
        .filter_map(|(at, line)| {
            let said = line.split("//").next().unwrap_or_default();
            let name = OUTSIDE.iter().find(|name| said.contains(*name))?;
            Some((at, *name))
        })
        .collect()
}

/// The subjects of the core, from the one every other may know to the one nobody else knows, as `lib.rs` declares them.
const SUBJECTS: [&str; 16] = [
    "base",
    "front",
    "kit",
    "tree",
    "text",
    "join",
    "roots",
    "notebook",
    "canon",
    "language",
    "voice",
    "publishing",
    "story",
    "documents",
    "bring_in",
    "changes",
];

/// The name every path of a line says right after the root of the crate, reached as `crate::` or by as many `super::` as the
/// file is deep.
fn at_the_root(line: &str, depth: usize) -> Vec<&str> {
    let code = line.split("//").next().unwrap_or_default();
    let up = "super::".repeat(depth);
    let mut names = Vec::new();
    for root in ["crate::", up.as_str()] {
        for (at, _) in code.match_indices(root) {
            let rest = &code[at + root.len()..];
            let mut words = rest.split(|letter: char| !(letter.is_alphanumeric() || letter == '_'));
            names.push(words.next().unwrap_or_default());
        }
    }
    names
}

/// What a file of a module takes from the root that is not its own subject or one before it, each with its line. A name the
/// root only lends, or several subjects in one braces, say no subject and are told too.
fn ahead<'a>(source: &'a str, module: &[&str]) -> Vec<(usize, &'a str)> {
    let rank = |name: &str| SUBJECTS.iter().position(|subject| *subject == name);
    let own = module.first().and_then(|name| rank(name));
    let mut found = Vec::new();
    for (at, line) in shipped(source) {
        for name in at_the_root(line, module.len()) {
            if rank(name).is_none_or(|theirs| Some(theirs) > own) {
                found.push((at, name));
            }
        }
    }
    found
}

#[test]
fn no_subject_of_the_core_knows_one_that_comes_after_it() -> Result<(), Box<dyn Error>> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut paths = Vec::new();
    files(&src, &mut paths)?;
    let mut found = Vec::new();
    for path in paths {
        let module = path.strip_prefix(&src)?.with_extension("");
        let module: Vec<&str> = module.iter().filter_map(|part| part.to_str()).collect();
        if module == ["lib"] || module.iter().any(|part| part.ends_with("_tests")) {
            continue;
        }
        if !SUBJECTS.contains(&module[0]) {
            found.push(format!("{}: is in no subject", path.display()));
        }
        for (line, name) in ahead(&fs::read_to_string(&path)?, &module) {
            found.push(format!("{}:{line}: {name}", path.display()));
        }
    }
    assert!(
        found.is_empty(),
        "a subject takes only from those before it, and says which one: {found:#?}"
    );
    Ok(())
}

#[test]
fn a_path_to_a_later_subject_is_told_however_it_is_written() {
    let source = "use crate::base::lines::lines;
use super::super::story::dated;
use super::sibling;
pub(crate) fn at() -> crate::Kit {
    crate::changes::of(); // crate::voice is only said
}
use crate::{base, kit};
";
    assert_eq!(
        ahead(source, &["text", "blocks"]),
        [(2, "story"), (4, "Kit"), (5, "changes"), (7, "")]
    );
}

#[test]
fn the_core_reads_nothing_it_was_not_given() -> Result<(), Box<dyn Error>> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut paths = Vec::new();
    files(&src, &mut paths)?;
    assert!(!paths.is_empty(), "there is a core to read");
    let mut found = Vec::new();
    for path in paths {
        for (line, name) in reaches(&fs::read_to_string(&path)?) {
            found.push(format!("{}:{line}: {name}", path.display()));
        }
    }
    assert!(found.is_empty(), "the core is pure: {found:#?}");
    Ok(())
}

#[test]
fn what_follows_an_item_of_the_tests_is_read() {
    let source = "#[cfg(test)]
mod guide_tests;

#[cfg(test)]
pub(crate) fn counted(
    of: u32,
) -> u32 {
    std::env::var(\"ONLY_A_TEST\");
    of
}

mod holder {
    #[cfg(test)]
    use std::fs;

    struct Probed {
        #[cfg(test)]
        probe: std::fs::File,
    }

    fn at() {
        chrono::Utc::now();
    }
}
";
    assert_eq!(reaches(source), [(22, "::now(")]);
}

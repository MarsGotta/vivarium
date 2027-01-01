//! The engine is a folder for each domain, and a domain knows only the ones that stand before it in [`ORDER`]. What a domain
//! knows (`<domain>.rs`, `<domain>/`) stands apart from the engine's calls (`<domain>/api`), which take the lock, write through
//! the store and tell the windows. These tests read the source and fail when a file names what stands above it.

use crate::source::{Source, bare, sources};
use std::collections::BTreeSet;
use std::error::Error;

/// From the domain every other may know to the one nobody else knows.
const ORDER: [&str; 20] = [
    "base",
    "store",
    "kit",
    "tree",
    "text",
    "roots",
    "writing",
    "notebook",
    "material",
    "language",
    "voice",
    "publishing",
    "documents",
    "story",
    "team",
    "search",
    "library",
    "bring_in",
    "cloud",
    "phone",
];

/// The files that are of no domain: they put the domains together.
const TOGETHER: [&str; 3] = ["bindings", "engine", "lib"];

impl Source {
    fn domain(&self) -> &str {
        &self.module[0]
    }

    fn holds_calls(&self) -> bool {
        self.module.get(1).is_some_and(|part| part == "api")
    }

    /// Every path of the crate the code names, from its root.
    fn names(&self) -> BTreeSet<String> {
        let mut found = BTreeSet::new();
        for (at, _) in self.code.match_indices("crate::") {
            if !self.code[..at].ends_with(is_word) {
                follow(&self.code[at + "crate::".len()..], "", &mut found);
            }
        }
        for (at, _) in self.code.match_indices("super::super::") {
            if !self.code[..at].ends_with("::") {
                self.take_above(&self.code[at..], &mut found);
            }
        }
        found
    }

    /// A path that begins by going up, read from the root when it leaves the domain.
    fn take_above(&self, mut rest: &str, found: &mut BTreeSet<String>) {
        let mut up = 0;
        while let Some(next) = rest.strip_prefix("super::") {
            (rest, up) = (next, up + 1);
        }
        if up >= self.module.len() {
            follow(rest, "", found);
        }
    }
}

fn is_word(letter: char) -> bool {
    letter.is_alphanumeric() || letter == '_'
}

/// Reads one path, or a group of them between braces, notes each one whole and returns what comes after.
fn follow<'code>(rest: &'code str, before: &str, found: &mut BTreeSet<String>) -> &'code str {
    let rest = rest.trim_start();
    if let Some(mut inside) = rest.strip_prefix('{') {
        loop {
            inside = follow(inside, before, found).trim_start();
            let Some(next) = inside.strip_prefix(',') else {
                return inside.strip_prefix('}').unwrap_or(inside);
            };
            inside = next;
        }
    }
    let (name, after) = rest.split_at(rest.find(|one| !is_word(one)).unwrap_or(rest.len()));
    if name.is_empty() {
        return after; // after the comma that ends a group
    }
    let path = format!("{before}{name}");
    if let Some(next) = after.strip_prefix("::") {
        return follow(next, &format!("{path}::"), found);
    }
    found.insert(path);
    let alias = after.trim_start().strip_prefix("as ").unwrap_or(after);
    alias.trim_start_matches(is_word)
}

fn place(domain: &str) -> Option<usize> {
    ORDER.iter().position(|one| *one == domain)
}

#[test]
fn every_file_is_of_a_domain() -> Result<(), Box<dyn Error>> {
    let strays: Vec<String> = sources()?
        .iter()
        .filter(|file| place(file.domain()).is_none() && !TOGETHER.contains(&file.domain()))
        .map(Source::name)
        .collect();
    assert!(strays.is_empty(), "of no domain: {strays:#?}");
    Ok(())
}

/// Whether something a domain knows may name `path`: not the engine, nor the calls of any domain, nor a domain above its own.
/// A name taken from the root of the crate does not say whose it is, so it is not let through either.
fn may_name(own: usize, path: &str) -> bool {
    let mut parts = path.split("::");
    let there = parts.next().and_then(place);
    there.is_some_and(|there| there <= own) && parts.next() != Some("api")
}

#[test]
fn what_a_domain_knows_names_nothing_above_it() -> Result<(), Box<dyn Error>> {
    let mut found = BTreeSet::new();
    for file in sources()?.iter().filter(|file| !file.holds_calls()) {
        let Some(own) = place(file.domain()) else {
            continue;
        };
        let up = file.names().into_iter().filter(|path| !may_name(own, path));
        found.extend(up.map(|path| format!("{} -> {path}", file.name())));
    }
    assert!(found.is_empty(), "they name what is above them: {found:#?}");
    Ok(())
}

#[test]
fn a_path_is_read_whole_with_its_groups_and_its_names() {
    let file = Source {
        module: ["roots", "page"].map(str::to_owned).to_vec(),
        code: bare(
            "use crate::{tree::{self, Node as Branch,}, store}; // crate::phone::link\n\
             fn a() { super::super::voice::said(\"crate::team::ai\"); super::format::b(); }\n\
             #[cfg(test)]\nmod tests { use crate::cloud::api; }",
        ),
        said: String::new(),
    };
    let expected = ["store", "tree::Node", "tree::self", "voice::said"].map(str::to_owned);
    assert_eq!(file.names(), BTreeSet::from(expected));
}

#[test]
fn a_domain_may_name_the_ones_before_it_and_no_call() {
    let own = place("roots").unwrap_or_default();
    assert!(may_name(own, "store::Directory") && may_name(own, "roots::format::born"));
    for path in [
        "voice::said",
        "tree::api::levels",
        "engine::Engine",
        "EngineError",
    ] {
        assert!(!may_name(own, path), "{path}");
    }
}

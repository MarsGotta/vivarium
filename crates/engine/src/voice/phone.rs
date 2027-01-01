//! The phone edits the current voice as a line for each trait. A line that did not change keeps its
//! trait whole; a changed one renames or rewrites the head of the trait it stands for and keeps the
//! rest of it.

use std::path::Path;

use vivarium_core::{
    Trait, insert_chunk, move_trait, new_file, remove_trait, replace_trait, trait_items, trait_line,
};

use super::{ensure_index, file, put, read, record};
use crate::base::error::EngineError;
use crate::kit::VoiceKind;
use crate::store::{Directory, Store};

/// Replaces the traits of the current voice with the lines the author wrote.
pub(crate) fn edit_current(
    store: &mut Store,
    root: &Path,
    kind: &VoiceKind,
    text: &str,
    date: &str,
) -> Result<(), EngineError> {
    let space = Directory::open(root)?;
    let path = file("current", &kind.id);
    let source = read(&space, &path)?.unwrap_or_else(|| new_file("current", &kind.name));
    let wanted: Vec<String> = text
        .lines()
        .map(|line| line.trim().trim_start_matches("- ").trim().to_owned())
        .filter(|line| !line.is_empty())
        .collect();
    let old: Vec<Trait> = trait_items(&source)
        .into_iter()
        .map(|found| found.item)
        .collect();
    let matched = matches(&old, &wanted);
    let next = rebuilt(&source, &old, &wanted, &matched);
    if next == source {
        return Ok(());
    }
    ensure_index(store, &space)?;
    put(store, &space, &path, &next)?;
    log_lines(store, &space, date, &old, &wanted, &matched)
}

/// A line for each trait the lines add, rewrite or leave out.
fn log_lines(
    store: &mut Store,
    space: &Directory,
    date: &str,
    old: &[Trait],
    wanted: &[String],
    matched: &[Option<usize>],
) -> Result<(), EngineError> {
    for (at, line) in wanted.iter().enumerate() {
        if matched[at].is_none_or(|from| trait_line(&old[from]) != *line) {
            record(store, space, date, "added", &headed(line, None).name)?;
        }
    }
    for (from, item) in old.iter().enumerate() {
        if !matched.contains(&Some(from)) {
            record(store, space, date, "removed", &item.name)?;
        }
    }
    Ok(())
}

/// For each wanted line, the trait it stands for: the one with the same line, else with the same
/// name, else the one in its place that no other line took.
fn matches(old: &[Trait], wanted: &[String]) -> Vec<Option<usize>> {
    let mut taken = vec![false; old.len()];
    let mut out = vec![None; wanted.len()];
    let passes: [&dyn Fn(usize, usize) -> bool; 3] = [
        &|at, from| trait_line(&old[from]) == wanted[at],
        &|at, from| old[from].name == headed(&wanted[at], None).name,
        &|at, from| at == from,
    ];
    for same in passes {
        for (at, found) in out.iter_mut().enumerate() {
            if found.is_none() {
                *found = (0..old.len()).find(|from| !taken[*from] && same(at, *from));
                if let Some(from) = *found {
                    taken[from] = true;
                }
            }
        }
    }
    out
}

/// The trait a line says, over what `old` held besides its head.
fn headed(line: &str, old: Option<&Trait>) -> Trait {
    let bare = trait_items(&format!("- {line}")).into_iter().next();
    let said = bare.map(|found| found.item).unwrap_or_default();
    let Some(old) = old else {
        return said;
    };
    let mut item = old.clone();
    item.name.clone_from(&said.name);
    let rest = old.how.split_once("\n\n").map(|(_, rest)| rest);
    item.how = match rest {
        Some(rest) if !said.how.is_empty() => format!("{}\n\n{rest}", said.how),
        Some(rest) => rest.to_owned(),
        None => said.how,
    };
    item
}

/// The file with the traits the lines ask for, in their order; what no line stands for leaves.
fn rebuilt(source: &str, old: &[Trait], wanted: &[String], matched: &[Option<usize>]) -> String {
    let mut out = source.to_owned();
    for (at, line) in wanted.iter().enumerate() {
        if let Some(from) = matched[at].filter(|from| trait_line(&old[*from]) != *line) {
            out = replace_trait(&out, from, &headed(line, Some(&old[from]))).unwrap_or(out);
        }
    }
    let mut order: Vec<usize> = (0..old.len()).collect();
    for from in (0..old.len())
        .rev()
        .filter(|from| !matched.contains(&Some(*from)))
    {
        out = remove_trait(&out, from).unwrap_or(out);
        order.remove(from);
    }
    for (at, line) in wanted.iter().enumerate() {
        let now = matched[at].and_then(|from| order.iter().position(|seen| *seen == from));
        match now {
            Some(now) => {
                out = move_trait(&out, now, at).unwrap_or(out);
                let moved = order.remove(now);
                order.insert(at, moved);
            }
            None => {
                out = insert_chunk(
                    &out,
                    at,
                    &vivarium_core::render_trait(&headed(line, None), "\n"),
                );
                order.insert(at, usize::MAX);
            }
        }
    }
    out
}

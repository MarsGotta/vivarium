//! The interface names what it asks and what it is refused in its own words. Both are held to what the app answers and the
//! engine says: a name or a code with no other end would fail only when the author reached it.

use std::collections::BTreeSet;
use std::error::Error;
use std::fs;
use std::path::PathBuf;

use super::names;

fn engine_of_the_interface() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../ui/src/engine")
}

/// The names a file hands to `call`, `sendFile`, `sendFiles` and `invoke`, without those only a debug build answers.
fn handed(source: &str) -> impl Iterator<Item = &str> {
    ["call", "sendFile", "sendFiles", "invoke"]
        .into_iter()
        .flat_map(|word| source.match_indices(word))
        .map(|(at, word)| &source[at + word.len()..])
        .filter(|rest| rest.starts_with(['<', '(']))
        .filter_map(|rest| {
            rest.lines()
                .next()?
                .split_once("('")?
                .1
                .split_once('\'')
                .map(|(name, _)| name)
        })
        .filter(|name| !name.starts_with("debug_"))
}

/// The names the interface calls: the typed client's, and the one `call.ts` hands to Tauri itself.
fn called() -> std::io::Result<BTreeSet<String>> {
    let mut files = vec![engine_of_the_interface().join("call.ts")];
    for entry in fs::read_dir(engine_of_the_interface().join("client"))? {
        files.push(entry?.path());
    }
    let mut called = BTreeSet::new();
    for file in files {
        if !file.to_string_lossy().ends_with(".spec.ts") {
            called.extend(handed(&fs::read_to_string(file)?).map(str::to_owned));
        }
    }
    Ok(called)
}

#[test]
fn the_interface_calls_the_commands_the_app_answers() -> Result<(), Box<dyn Error>> {
    let called = called()?;
    let answered: BTreeSet<String> = names().into_iter().map(str::to_owned).collect();
    let unanswered: Vec<&String> = called.difference(&answered).collect();
    let uncalled: Vec<&String> = answered.difference(&called).collect();
    assert!(
        unanswered.is_empty() && uncalled.is_empty(),
        "called and not answered: {unanswered:?}; answered and never called: {uncalled:?}"
    );
    Ok(())
}

/// The words between `quote` marks from `opening` to the next `;`.
fn listed<'a>(source: &'a str, opening: &str, quote: char) -> BTreeSet<&'a str> {
    let after = source.split_once(opening).map_or("", |(_, after)| after);
    let list = after.split(';').next().unwrap_or_default();
    list.split(quote).skip(1).step_by(2).collect()
}

#[test]
fn the_interface_knows_every_code_the_engine_refuses_with() -> Result<(), Box<dyn Error>> {
    let file = fs::read_to_string(engine_of_the_interface().join("error.ts"))?;
    let types = vivarium_engine::bindings();
    let said = listed(&types, "export type ErrorCode =", '"');
    assert!(!said.is_empty(), "the engine says no code");
    assert_eq!(listed(&file, "const ERROR_CODES", '\''), said);
    Ok(())
}

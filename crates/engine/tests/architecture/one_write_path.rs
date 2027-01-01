//! Every write to the author's folder goes through the engine's `store`, and only the store opens its cache. What other files write is
//! the app's own or of one run, and each is here with what it writes.

use crate::source::{Source, sources};
use std::collections::BTreeSet;
use std::error::Error;

/// What changes something on the disk.
const WRITES: [&str; 12] = [
    "fs::write(",
    "fs::rename(",
    "fs::copy(",
    "fs::remove_",
    "fs::create_dir",
    "fs::hard_link(",
    "fs::set_permissions(",
    "File::create",
    "OpenOptions",
    "set_modified(",
    "fs::symlink(",
    "Connection::open",
];

/// The files outside the store that write, and what each writes.
const THEIR_OWN: [(&str, &str); 20] = [
    (
        "base/trouble_log/files",
        "the record of errors, in the folder of logs",
    ),
    (
        "cloud/download",
        "the marks of a space that is still coming, under `.git`",
    ),
    (
        "cloud/empty_phone",
        "the history the phone puts aside, in the phone's folder",
    ),
    (
        "cloud/image",
        "what the last version of the copy was made from, under `.git`",
    ),
    (
        "cloud/landing",
        "what a join is about to write, under `.git`",
    ),
    (
        "cloud/unwritten",
        "the files the disk did not take, under `.git`",
    ),
    (
        "language/dictation",
        "the models of dictation, in the folder of the app",
    ),
    (
        "phone/ai",
        "what the phone has seen, in the folder of the app",
    ),
    (
        "phone/api/rounds",
        "the pieces of a sync on their way in, in the folder of the app",
    ),
    (
        "phone/api/rounds/deciding",
        "the base of a file two devices changed, with those pieces",
    ),
    (
        "phone/link",
        "the phones that are paired, in the folder of the app",
    ),
    (
        "phone/link/identity",
        "the Mac's own key, in the folder of the app",
    ),
    (
        "phone/rounds/inbox",
        "the pieces of a sync on their way in, in the folder of the app",
    ),
    (
        "phone/rounds/mac",
        "the folder of the note of a sync under way, in the folder of the app",
    ),
    (
        "team/assistants/claude",
        "what one run is given and what it says, in its own folder",
    ),
    (
        "team/assistants/claude/chat",
        "what one conversation is given, in its own folder",
    ),
    (
        "team/assistants/claude/live/process",
        "what one conversation is given, in its own folder",
    ),
    (
        "team/assistants/process",
        "the folders of the runs, when it clears one that was left behind",
    ),
    (
        "team/assistants/claude/prompt",
        "the instructions of one run, in the cache",
    ),
    (
        "team/assistants/codex",
        "the shape of the answer of one run, in its own folder",
    ),
];

#[test]
fn only_the_store_writes_in_the_folder_of_the_author() -> Result<(), Box<dyn Error>> {
    let writes = |code: &str| WRITES.iter().any(|call| code.contains(call));
    let found: BTreeSet<String> = sources()?
        .iter()
        .filter(|file| file.module.first().is_some_and(|domain| domain != "store"))
        .filter(|file| writes(&file.code))
        .map(Source::name)
        .collect();
    let known: BTreeSet<String> = THEIR_OWN
        .iter()
        .map(|(file, _)| (*file).to_owned())
        .collect();
    let new: Vec<&String> = found.difference(&known).collect();
    let gone: Vec<&String> = known.difference(&found).collect();
    assert!(
        new.is_empty(),
        "write through the store, or say what they write here: {new:#?}"
    );
    assert!(gone.is_empty(), "they write no more: {gone:#?}");
    Ok(())
}

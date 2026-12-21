//! A command for the editor's byte-stability test (`mobile/__tests__/editor-roundtrip.test.ts`): it reaches the bridge's two pure
//! functions from Node, one file at a time, and reads or writes nothing of its own.
//!
//! `editor_blocks blocks <file>` prints the blocks of a Markdown file as JSON; `editor_blocks compose <file> <edits.json>` prints the
//! Markdown the edits compose. Both read a file the caller names and write only to standard output.

use std::io::Write;
use std::process::ExitCode;

use vivarium_mobile::{compose_markdown, markdown_blocks};

fn run(args: &[String]) -> Result<Vec<u8>, String> {
    let [mode, file, rest @ ..] = args else {
        return Err("usage: editor_blocks blocks <file> | compose <file> <edits.json>".to_owned());
    };
    let markdown = std::fs::read(file).map_err(|error| error.to_string())?;
    match (mode.as_str(), rest) {
        ("blocks", []) => markdown_blocks(markdown, false)
            .map(String::into_bytes)
            .map_err(|error| error.to_string()),
        ("compose", [edits]) => {
            let json = std::fs::read_to_string(edits).map_err(|error| error.to_string())?;
            compose_markdown(markdown, false, json).map_err(|error| error.to_string())
        }
        _ => Err("usage: editor_blocks blocks <file> | compose <file> <edits.json>".to_owned()),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(output) => {
            if std::io::stdout().write_all(&output).is_err() {
                return ExitCode::FAILURE;
            }
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

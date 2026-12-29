//! Gathers the reasons the engine and the core give as literals when they refuse something, so that
//! the record of errors can tell one of the program's own sentences from any other text.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::{env, fs, io};

/// What a refusal with a reason is written with.
const REFUSALS: [&str; 2] = ["Invalid(", "NotFound("];

fn main() -> io::Result<()> {
    let mut reasons = BTreeSet::new();
    for folder in ["src", "../core/src"] {
        println!("cargo:rerun-if-changed={folder}");
        gather(Path::new(folder), &mut reasons)?;
    }
    let list: String = reasons
        .iter()
        .map(|reason| format!("    \"{reason}\",\n"))
        .collect();
    let out = PathBuf::from(env::var_os("OUT_DIR").ok_or(io::ErrorKind::NotFound)?);
    fs::write(out.join("reasons.rs"), format!("&[\n{list}]\n"))
}

/// Reads every source under `folder` but those of tests.
fn gather(folder: &Path, reasons: &mut BTreeSet<String>) -> io::Result<()> {
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        let test = path
            .file_name()
            .is_some_and(|name| name.to_string_lossy().contains("test"));
        if test {
            continue;
        }
        if path.is_dir() {
            gather(&path, reasons)?;
        } else if path.extension().is_some_and(|end| end == "rs") {
            literals(&fs::read_to_string(path)?, reasons);
        }
    }
    Ok(())
}

/// The literals a refusal is given. One with an escape is left out: it stays omitted from the record.
fn literals(source: &str, reasons: &mut BTreeSet<String>) {
    for refusal in REFUSALS {
        for after in source.split(refusal).skip(1) {
            let literal = after.trim_start().strip_prefix('"');
            let reason = literal.and_then(|rest| rest.split_once('"'));
            if let Some((reason, _)) = reason
                && !reason.contains(['\\', '{', '\n'])
            {
                reasons.insert(reason.to_owned());
            }
        }
    }
}

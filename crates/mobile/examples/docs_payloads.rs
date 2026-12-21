//! Writes what the bridge reads for the work's documents and the practice guide, for the invented fixture space, as JSON files, so that
//! the app's tests map real payloads and not hand-written ones.
//!
//! `docs_payloads <space-copy> <out-folder>` opens the folder (a copy of `fixtures/mobile-space`, which the engine may index) and writes
//! one file for each view into the other. Nothing else is written.

use std::path::Path;
use std::process::ExitCode;

use vivarium_mobile::Space;

fn run(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let [space, out] = args else {
        return Err("usage: docs_payloads <space-copy> <out-folder>".into());
    };
    let space = Space::open(space.clone())?;
    let out = Path::new(out);
    std::fs::create_dir_all(out)?;
    let work = "tidewater".to_owned();
    let today = "2026-12-15".to_owned();
    for (name, document) in [
        ("zeed", "zeed.md"),
        ("tone", "tone.md"),
        ("outline", "outline.md"),
    ] {
        std::fs::write(
            out.join(format!("doc-{name}-tidewater.json")),
            space.document_view(work.clone(), document.to_owned(), today.clone())?,
        )?;
    }
    std::fs::write(out.join("doc-guide.json"), space.guide_view()?)?;
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

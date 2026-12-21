//! Prints the review payloads of the fixture's open part as JSON, for the Jest tests: `cargo run -p vivarium-mobile --example review_payloads -- <space> <out-dir>`.
use std::{fs, path::Path};

use vivarium_mobile::{Reviewed, Space};

const WORK: &str = "tidewater";
const PART: &str = "branches/ep4-the-storm/ch-08-nora/part-1.md";
const CHECK_PART: &str = "branches/ep4-the-storm/ch-08-nora/part-2.md";

fn done(reviewed: Reviewed) -> Result<String, String> {
    match reviewed {
        Reviewed::Done { json } => Ok(json),
        other => Err(format!("not done: {other:?}")),
    }
}

fn write(
    out: &str,
    name: &str,
    text: Result<String, String>,
) -> Result<(), Box<dyn std::error::Error>> {
    fs::write(Path::new(out).join(name), text?)?;
    Ok(())
}

/// The part the checks read: the engine checks the one that is open.
fn write_checks(space: &Space, out: &str) -> Result<(), Box<dyn std::error::Error>> {
    space.open_part(WORK.to_owned(), CHECK_PART.to_owned())?;
    write(
        out,
        "norm.json",
        done(space.check_norm(
            WORK.to_owned(),
            CHECK_PART.to_owned(),
            "2026-12-15".to_owned(),
        )),
    )?;
    write(
        out,
        "unknown-names.json",
        done(space.unknown_names(WORK.to_owned(), CHECK_PART.to_owned(), Vec::new())),
    )?;
    write(
        out,
        "story-warnings.json",
        done(space.story_warnings(WORK.to_owned(), CHECK_PART.to_owned())),
    )
}

fn write_publishing(space: &Space, out: &str) -> Result<(), Box<dyn std::error::Error>> {
    space.open_part(WORK.to_owned(), PART.to_owned())?;
    write(
        out,
        "publish-info.json",
        done(space.publish_info(WORK.to_owned(), PART.to_owned())),
    )?;
    write(
        out,
        "close.json",
        done(space.cycle_close(WORK.to_owned(), PART.to_owned())),
    )?;
    write(out, "roots.json", Ok(space.roots(WORK.to_owned())?))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let space = args.next().ok_or("a space folder")?;
    let out = args.next().ok_or("an output folder")?;
    let space = Space::open(space)?;
    let view = space.open_part(WORK.to_owned(), PART.to_owned())?;
    fs::create_dir_all(&out)?;
    write(
        &out,
        "comments.json",
        done(space.part_comments(WORK.to_owned(), PART.to_owned(), view.revision.clone())),
    )?;
    write_checks(&space, &out)?;
    write_publishing(&space, &out)
}

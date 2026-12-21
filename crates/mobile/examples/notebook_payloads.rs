//! Writes what the bridge reads for the Cuaderno and the pages of Tú, for the invented fixture space, as JSON files, so that the app's
//! tests map real payloads and not hand-written ones.
//!
//! `notebook_payloads <space-copy> <out-folder> <now> <zone>` opens the folder (a copy of `fixtures/mobile-space`, which the engine may
//! index) and writes one file for each read into the other. Nothing else is written.

use std::path::Path;
use std::process::ExitCode;

use vivarium_mobile::{MobileError, Space};

fn write(
    out: &Path,
    name: &str,
    json: Result<String, MobileError>,
) -> Result<(), Box<dyn std::error::Error>> {
    std::fs::write(out.join(name), json?)?;
    Ok(())
}

fn write_where_we_are(
    space: &Space,
    out: &Path,
    now: &str,
    zone: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let work = "tidewater".to_owned();
    write(
        out,
        "where-tidewater.json",
        space.where_we_are_view(work, now.parse()?, zone.parse()?),
    )
}

fn write_work(space: &Space, out: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let work = "tidewater".to_owned();
    write(out, "tree-tidewater.json", space.work_tree(work.clone()))?;
    write(out, "notebook-tidewater.json", space.notebook(work.clone()))?;
    write(
        out,
        "retired-tidewater.json",
        space.retired_everywhere(work.clone()),
    )?;
    write(
        out,
        "calendar-tidewater.json",
        space.work_calendar(work.clone()),
    )
}

fn write_measures(space: &Space, out: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let work = "tidewater".to_owned();
    write(
        out,
        "metrics-tidewater.json",
        space.work_metrics(work.clone()),
    )?;
    write(out, "health-tidewater.json", space.project_health(work))?;
    write(out, "voice.json", space.voice())
}

fn run(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let [space, out, now, zone] = args else {
        return Err("usage: notebook_payloads <space-copy> <out-folder> <now> <zone>".into());
    };
    let space = Space::open(space.clone())?;
    let out = Path::new(out);
    std::fs::create_dir_all(out)?;
    write_work(&space, out)?;
    write_where_we_are(&space, out, now, zone)?;
    write_measures(&space, out)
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

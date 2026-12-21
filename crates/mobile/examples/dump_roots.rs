//! A command that writes the roots payloads of one work as JSON files, for the app's Jest tests (`mobile/__tests__/payloads/`).
//!
//! `dump_roots <space> <work> <out-dir>` opens the space the caller names, reads every payload the Raíces screens use and writes one
//! file for each into the output folder. It changes nothing in the space.

use std::path::Path;
use std::process::ExitCode;

use vivarium_mobile::{MobileError, Space};

fn write(out: &Path, name: &str, json: &str) -> Result<(), String> {
    std::fs::write(out.join(name), json).map_err(|error| error.to_string())
}

fn fail(error: MobileError) -> String {
    error.to_string()
}

fn parsed(text: &str) -> Result<serde_json::Value, String> {
    serde_json::from_str(text).map_err(|error| error.to_string())
}

type Views = serde_json::Map<String, serde_json::Value>;

/// What the screens of a root read, by the id of the root.
#[derive(Default)]
struct PerRoot {
    views: Views,
    relations: Views,
    scenes: Views,
    mentions: Views,
}

fn put(into: &mut Views, id: &str, json: Result<String, MobileError>) -> Result<(), String> {
    let text = json.map_err(fail)?;
    into.insert(id.to_owned(), parsed(&text)?);
    Ok(())
}

impl PerRoot {
    fn read(&mut self, space: &Space, work: &str, root: &serde_json::Value) -> Result<(), String> {
        let Some(id) = root["id"].as_str() else {
            return Ok(());
        };
        let (work, id_owned) = (work.to_owned(), id.to_owned());
        put(
            &mut self.views,
            id,
            space.root(work.clone(), id_owned.clone()),
        )?;
        put(
            &mut self.relations,
            id,
            space.root_relations(work.clone(), id_owned.clone()),
        )?;
        put(
            &mut self.mentions,
            id,
            space.root_mentions(work.clone(), id_owned.clone()),
        )?;
        if root["typeId"] == "Relationship" {
            put(&mut self.scenes, id, space.relation_scenes(work, id_owned))?;
        }
        Ok(())
    }
}

fn write_per_root(space: &Space, work: &str, out: &Path, catalogue: &str) -> Result<(), String> {
    let roots = parsed(catalogue)?["roots"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let mut maps = PerRoot::default();
    for root in &roots {
        maps.read(space, work, root)?;
    }
    for (name, map) in [
        ("root-views.json", maps.views),
        ("root-relations.json", maps.relations),
        ("relation-scenes.json", maps.scenes),
        ("root-mentions.json", maps.mentions),
    ] {
        let text = serde_json::to_string_pretty(&map).map_err(|error| error.to_string())?;
        write(out, name, &text)?;
    }
    Ok(())
}

fn write_map_and_timeline(space: &Space, work: &str, out: &Path) -> Result<(), String> {
    write(
        out,
        "map-all.json",
        &space.work_map(work.to_owned(), None, None).map_err(fail)?,
    )?;
    write(
        out,
        "timeline.json",
        &space
            .work_timeline(work.to_owned(), None, None)
            .map_err(fail)?,
    )
}

fn write_canon(space: &Space, work: &str, out: &Path) -> Result<(), String> {
    let documents = space.canon_documents(work.to_owned()).map_err(fail)?;
    write(out, "canon-documents.json", &documents)?;
    let mut canon = serde_json::Map::new();
    for document in parsed(&documents)?.as_array().cloned().unwrap_or_default() {
        let Some(id) = document["id"].as_str() else {
            continue;
        };
        let text = space
            .canon_document(work.to_owned(), id.to_owned())
            .map_err(fail)?;
        canon.insert(id.to_owned(), parsed(&text)?);
    }
    let text = serde_json::to_string_pretty(&canon).map_err(|error| error.to_string())?;
    write(out, "canon-documents-view.json", &text)
}

fn run(args: &[String]) -> Result<(), String> {
    let [folder, work, out] = args else {
        return Err("usage: dump_roots <space> <work> <out-dir>".to_owned());
    };
    let out = Path::new(out);
    std::fs::create_dir_all(out).map_err(|error| error.to_string())?;
    let space = Space::open(folder.clone()).map_err(|error| error.to_string())?;
    let catalogue = space.roots(work.clone()).map_err(fail)?;
    write(out, "roots.json", &catalogue)?;
    write_per_root(&space, work, out, &catalogue)?;
    write_map_and_timeline(&space, work, out)?;
    write_canon(&space, work, out)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

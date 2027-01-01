//! What the Biblioteca and the pages of a work read, for the invented space of the phone.

use serde_json::json;
use vivarium_mobile::Space;

use super::{Made, copy_fixture, sample};

/// The space's folder is named after its author, and the sample holds where the phone would keep it.
const AUTHOR: &str = "Lía Montero";

pub(super) fn samples() -> Made {
    let dir = tempfile::tempdir()?;
    let root = dir.path().join(AUTHOR);
    copy_fixture("mobile-space", &root)?;
    let space = Space::open(root.to_string_lossy().into_owned())?;
    let mut status = sample("space-status.json", space.space_status())?;
    status.1["path"] = json!(format!("/Documents/{AUTHOR}"));
    let mut all = vec![status];
    all.extend(trees(&space)?);
    all.extend(pages(&space)?);
    Ok(all)
}

/// The tree of each work; the pages of a document and of the notebook read the same one.
fn trees(space: &Space) -> Made {
    Ok(vec![
        sample("work-tidewater.json", space.work_tree(tidewater()))?,
        sample("work-cuentos.json", space.work_tree(cuentos()))?,
        sample("work-docs.json", space.work_tree(tidewater()))?,
        sample("work-notebook.json", space.work_tree(tidewater()))?,
    ])
}

/// What it reads to resume each work, what was delivered and where the work is.
fn pages(space: &Space) -> Made {
    Ok(vec![
        sample("resume-tidewater.json", space.resume(tidewater()))?,
        sample("resume-cuentos.json", space.resume(cuentos()))?,
        sample("deliveries-tidewater.json", space.deliveries(tidewater()))?,
        sample("where-docs.json", space.where_we_are_view(tidewater()))?,
    ])
}

fn tidewater() -> String {
    "tidewater".to_owned()
}

fn cuentos() -> String {
    "cuentos-de-casa".to_owned()
}

#[cfg(test)]
mod canon;
#[cfg(test)]
mod material;

use std::error::Error;
use std::path::Path;

use vivarium_core::{CanonFormat, import_canon};

use crate::engine::Engine;

/// Puts into a work the canon document of a transcript, its original kept as it came, both through the store as the engine
/// writes what is brought in. `name` is the transcript's file name, in lower case and with no spaces. Gives the document's id.
pub(crate) fn canon_of(
    engine: &Engine,
    work_id: &str,
    name: &str,
    transcript: &str,
) -> Result<String, Box<dyn Error>> {
    let stem = name.split('.').next().unwrap_or(name);
    let original = format!("canon/originals/{name}");
    let format = CanonFormat::of(name).ok_or("not a transcript")?;
    let title = stem.replace('-', " ");
    let made = import_canon(transcript, format, &title, Some(&original));
    let mut hold = engine.hold(work_id)?;
    let (state, work) = hold.parts();
    let files = [
        (original, transcript),
        (format!("canon/{stem}.md"), made.markdown.as_str()),
    ];
    for (path, text) in files {
        state
            .store
            .create_inside(work, Path::new(&path), text.as_bytes(), true)?;
    }
    Ok(format!("{stem}.md"))
}

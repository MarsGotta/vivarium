//! The work's documents and the practice guide, for the invented space of the phone.

use vivarium_mobile::Space;

use super::{Made, fixture, path_of, sample};

pub(super) fn samples() -> Made {
    let dir = fixture("mobile-space")?;
    let space = Space::open(path_of(&dir))?;
    let work = || "tidewater".to_owned();
    let mut made = Vec::new();
    for (name, document) in [
        ("zeed", "zeed.md"),
        ("tone", "tone.md"),
        ("outline", "outline.md"),
    ] {
        let view = space.document_view(work(), document.to_owned());
        made.push(sample(&format!("doc-{name}-tidewater.json"), view)?);
    }
    made.push(sample("doc-guide.json", space.guide_view())?);
    Ok(made)
}

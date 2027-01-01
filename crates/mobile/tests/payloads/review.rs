//! What the review of an open part reads, for the invented space of the phone.

use vivarium_mobile::{MobileError, Reviewed, Space};

use super::{Made, fixture, path_of, sample};

const PART: &str = "branches/ep4-the-storm/ch-08-nora/part-1.md";
const CHECK_PART: &str = "branches/ep4-the-storm/ch-08-nora/part-2.md";

fn done(reviewed: Reviewed) -> Result<String, MobileError> {
    match reviewed {
        Reviewed::Done { json } => Ok(json),
        other => Err(MobileError::Failed {
            detail: format!("not done: {other:?}"),
        }),
    }
}

/// The part the checks read: the engine checks the one that is open.
fn checks(space: &Space) -> Made {
    let (work, part) = (|| "tidewater".to_owned(), || CHECK_PART.to_owned());
    space.open_part(work(), part())?;
    let names = space.unknown_names(work(), part(), Vec::new());
    Ok(vec![
        sample("review/norm.json", done(space.check_norm(work(), part())))?,
        sample("review/unknown-names.json", done(names))?,
        sample(
            "review/story-warnings.json",
            done(space.story_warnings(work(), part())),
        )?,
    ])
}

fn publishing(space: &Space) -> Made {
    let (work, part) = (|| "tidewater".to_owned(), || PART.to_owned());
    space.open_part(work(), part())?;
    Ok(vec![
        sample(
            "review/publish-info.json",
            done(space.publish_info(work(), part())),
        )?,
        sample("review/close.json", done(space.cycle_close(work(), part())))?,
        sample("review/roots.json", space.roots(work()))?,
    ])
}

pub(super) fn samples() -> Made {
    let dir = fixture("mobile-space")?;
    let space = Space::open(path_of(&dir))?;
    let view = space.open_part("tidewater".to_owned(), PART.to_owned())?;
    let comments = space.part_comments("tidewater".to_owned(), PART.to_owned(), view.revision);
    let mut made = vec![sample("review/comments.json", done(comments))?];
    made.extend(checks(&space)?);
    made.extend(publishing(&space)?);
    Ok(made)
}

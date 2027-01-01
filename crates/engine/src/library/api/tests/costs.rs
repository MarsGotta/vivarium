//! What the questions of the library cost, in files read and processes started.

use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::mpsc;

use crate::base::reads;
use crate::engine::Engine;
use crate::library::payload::SpaceStatus;
use crate::team::api::tests::tool_server::{PART_2, Test, WORK, opened};
use crate::writing::api::tests::support::{
    Space, first_version, type_in, while_git_waits, write_space,
};

#[test]
fn a_work_as_it_is_opened_is_not_summarized_to_learn_its_title() -> Test {
    let run = opened()?;
    let work = fs::canonicalize(run.space.path())?.join(WORK);
    let directory = crate::store::Directory::open(&work)?;
    let (view, cost) = reads::of(|| run.engine.work_view(WORK, &work, &directory, true));
    assert!(!view.title.is_empty());
    // Once for the tree and once to find what is archived.
    assert_eq!(cost.reads_of(PART_2), 2);
    Ok(())
}

/// Where the library says she goes on in the work, and when she last wrote there.
fn followed(engine: &Engine) -> Option<(Option<String>, u32)> {
    let SpaceStatus::Space { works, .. } = engine.space_status() else {
        return None;
    };
    let followed = works.into_iter().next()?.followed?;
    Some((followed.title, followed.at))
}

/// Writes `title` and `text` in a part and keeps them in a version made at `at`, in seconds since 1970.
fn versioned(
    space: &Path,
    (part, title, text): (&str, &str, &str),
    message: &str,
    at: u32,
) -> Test {
    let front = format!("---\ntype: Branch\nx-vivarium-level: part\ntitle: {title}\n---\n\n");
    fs::write(space.join("work/branches").join(part), front + text)?;
    let out = Command::new("git")
        .args([
            "-c",
            "user.name=Author",
            "-c",
            "user.email=author@example.invalid",
        ])
        .args(["commit", "-qam", message])
        .env("GIT_AUTHOR_DATE", format!("@{at} +0000"))
        .env("GIT_COMMITTER_DATE", format!("@{at} +0000"))
        .current_dir(space)
        .output()?;
    let said = String::from_utf8_lossy(&out.stdout) + String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{said}");
    Ok(())
}

/// The library asks every second and a half. A work that was brought in is dated by its versions, which are read once for
/// each version there is and not once for each question.
#[test]
fn the_library_asked_again_of_unchanged_works_starts_no_process() -> Test {
    // No work is open: nothing of the engine's writes in the repository while the test does.
    let folder = tempfile::tempdir()?;
    let space = folder.path();
    write_space(space)?;
    first_version(space)?;
    let (events, _inbox) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-09T12:00:00Z".to_owned())?;
    engine.open_space(space);
    let brought = "Tidewater traído a Vivarium";
    // After the space's first version, whose date is that of the run.
    let [first, second, third] = [2_000_000_100, 2_000_000_200, 2_000_000_300];
    let other = ("other.md", "La otra", "Otra, traída.\n");
    versioned(space, other, brought, first)?;
    let one = ("part-1.md", "La una", "Una, escrita.\n");
    versioned(space, one, "Automática", second)?;
    assert_eq!(followed(&engine), Some((Some("La una".to_owned()), second)));

    let (again, cost) = reads::of(|| followed(&engine));
    assert_eq!(again, Some((Some("La una".to_owned()), second)));
    assert_eq!(cost.processes, 0);

    let other = ("other.md", "La otra", "Otra, escrita.\n");
    versioned(space, other, "Automática", third)?;
    assert_eq!(followed(&engine), Some((Some("La otra".to_owned()), third)));
    Ok(())
}

/// Listing the library reads every tree and may ask git: a save does not wait behind it.
#[test]
fn a_save_does_not_wait_for_the_library_being_listed() -> Test {
    let space = Space::open("library-unheld", true)?;
    let (listing, saving) = (space.engine.weak(), space.engine.weak());
    let (status, saved) = while_git_waits(
        (&space.root, "log"),
        move || listing.engine().map(|engine| engine.space_status()),
        move || {
            saving
                .engine()
                .map(|engine| type_in(&engine, "Otra línea."))
        },
    )?;
    assert!(matches!(saved, Some(Ok(()))));
    assert!(matches!(status, Some(SpaceStatus::Space { works, .. }) if works.len() == 1));
    Ok(())
}

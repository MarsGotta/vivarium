//! What an independent review of bringing in found: undo must never lose what the author edited or the original
//! it could not restore, the splitter must not take the author's text for notes, an archive that is already
//! there must not stop the conversion halfway, names compare after Unicode normalisation, and no write goes
//! through a link.

use std::fs;
use std::path::Path;

use crate::bring_in::api::tests::migration_labels::wait_until_done;
use crate::bring_in::api::tests::migration_real::{
    self, FOLDER, Test, converted, files, git, plain_folder, started, text,
};
use crate::bring_in::migration::MigrationProblem;
use crate::store::creation;

fn plant(space: &Path, relative: &str, bytes: &[u8]) -> Test {
    let path = space.join(relative);
    fs::create_dir_all(path.parent().ok_or("no parent")?)?;
    fs::write(path, bytes)?;
    git(space, &["add", "-A"])?;
    git(space, &["commit", "-q", "-m", "Planted"])?;
    Ok(())
}

#[test]
fn undo_keeps_a_converted_file_the_author_edited_and_the_original_that_could_not_come_back() -> Test
{
    let (_dir, space, engine) = started()?;
    let before = files(&space)?;
    converted(&engine, &space)?;
    let index = space.join("faro/index.md");
    let root = space.join("faro/roots/characters/ines-moreno.md");
    fs::write(&index, "---\nokf_version: \"0.3\"\ntitle: Editado\n---\n")?;
    let edited_root = "Lo escribió la autora después.\n";
    fs::write(&root, edited_root)?;
    let kept = engine.undo_migration(FOLDER)?;
    // Both edits stay as the author left them, and the originals they came from are not deleted.
    let mut kept = kept;
    kept.sort();
    let expected = [
        "faro/archive/legacy-index.md",
        "faro/index.md",
        "faro/roots/characters/ines-moreno.md",
    ];
    assert_eq!(kept, expected);
    assert_eq!(fs::read_to_string(&root)?, edited_root);
    assert!(fs::read_to_string(&index)?.contains("Editado"));
    let after = files(&space)?;
    assert_eq!(
        after.get("faro/archive/legacy-index.md"),
        before.get("faro/index.md"),
        "the original index was deleted"
    );
    Ok(())
}

#[test]
fn undo_puts_the_original_of_an_edited_file_back_where_it_was() -> Test {
    let (_dir, space, engine) = started()?;
    let before = files(&space)?;
    converted(&engine, &space)?;
    let root = space.join("faro/roots/characters/ines-moreno.md");
    fs::write(&root, "Editado.\n")?;
    engine.undo_migration(FOLDER)?;
    let after = files(&space)?;
    let profile = "faro/biblia/04-ines-moreno.md";
    assert_eq!(after.get(profile), before.get(profile));
    Ok(())
}

#[test]
fn undo_never_deletes_a_file_it_did_not_write() -> Test {
    let (_dir, space, engine) = started()?;
    converted(&engine, &space)?;
    let stray = space.join("faro/roots/places/escrito-por-la-autora.md");
    fs::write(&stray, "mío")?;
    let kept = engine.undo_migration(FOLDER)?;
    assert!(stray.exists(), "{kept:?}");
    Ok(())
}

#[test]
fn an_archive_already_in_the_folder_does_not_stop_the_conversion_and_nothing_is_overwritten() -> Test
{
    let (_dir, space, engine) = started()?;
    let old = b"Un archivo viejo que ya estaba en el archivo.\n";
    plant(&space, "faro/archive/biblia/01-punto-de-partida.md", old)?;
    plant(&space, "faro/archive/index.md.keep", b"x")?;
    let before = files(&space)?;
    converted(&engine, &space)?;
    assert_eq!(engine.migration(FOLDER)?.problem, None);
    let after = files(&space)?;
    assert_eq!(after["faro/archive/biblia/01-punto-de-partida.md"], old);
    assert_eq!(
        after["faro/archive/biblia/01-punto-de-partida-2.md"],
        before["faro/biblia/01-punto-de-partida.md"]
    );
    engine.undo_migration(FOLDER)?;
    assert_eq!(files(&space)?, before);
    Ok(())
}

#[test]
fn a_name_in_decomposed_form_is_not_left_behind() -> Test {
    let (_dir, space, engine) = started()?;
    let name = "biblia/10-ma\u{301}scaras.md";
    plant(
        &space,
        &format!("faro/{name}"),
        "# Máscaras\n\nUna ficha.\n".as_bytes(),
    )?;
    let view = engine.migration(FOLDER)?;
    assert_eq!(view.inventory.bible, 9 + 6 + 1);
    converted(&engine, &space)?;
    let after = files(&space)?;
    assert!(
        after
            .keys()
            .any(|path| path.starts_with("faro/archive/biblia/10-ma"))
    );
    assert!(!after.keys().any(|path| path.starts_with("faro/biblia/10-")));
    Ok(())
}

#[test]
fn a_legacy_file_with_the_name_of_something_the_conversion_makes_does_not_stop_it() -> Test {
    let (_dir, space, engine) = started()?;
    plant(&space, "faro/where-we-are.md", b"Lo de antes.\n")?;
    plant(&space, "faro/outline.md", b"Una escaleta vieja.\n")?;
    converted(&engine, &space)?;
    assert_eq!(engine.migration(FOLDER)?.problem, None);
    let after = files(&space)?;
    assert_eq!(after["faro/archive/outline.md"], b"Una escaleta vieja.\n");
    assert!(text(&after, "faro/outline.md")?.contains("type: Outline"));
    Ok(())
}

#[test]
fn a_folder_that_is_a_link_stops_the_conversion_before_anything_moves() -> Test {
    let (_dir, space, engine) = started()?;
    let outside = tempfile::tempdir()?;
    std::os::unix::fs::symlink(outside.path(), space.join("faro/roots"))?;
    git(&space, &["add", "-A"])?;
    git(&space, &["commit", "-q", "-m", "A link"])?;
    migration_real::prepare(&engine, &space)?;
    let problem = engine.apply_migration(FOLDER)?;
    assert_eq!(problem, Some(MigrationProblem::Conflict));
    assert!(space.join("faro/biblia/01-punto-de-partida.md").exists());
    assert!(!space.join("faro/archive").exists());
    assert_eq!(fs::read_dir(outside.path())?.count(), 0);
    Ok(())
}

#[test]
fn two_chapters_with_one_number_keep_two_folders() -> Test {
    let (_dir, space, engine) = started()?;
    let doubled =
        "# Episodio 9 · Doble\n\n## Capítulo 3 · Inés\n\nUno.\n\n## Capítulo 3 · Inés\n\nOtro.\n";
    plant(&space, "faro/manuscrito/ep9-doble.md", doubled.as_bytes())?;
    converted(&engine, &space)?;
    let after = files(&space)?;
    assert!(after.contains_key("faro/branches/ep9-doble/ch-03-ines/branch.md"));
    assert!(after.contains_key("faro/branches/ep9-doble/ch-03-ines-2/branch.md"));
    wait_until_done(&engine, FOLDER)
}

#[test]
fn a_first_version_that_failed_is_recorded_on_the_next_try() -> Test {
    let (_dir, space, _engine) = plain_folder()?;
    git(&space, &["init", "-q", "-b", "main"])?;
    fs::write(
        space.join("vivarium.yml"),
        "vivarium: 1\nkind: author-space\n",
    )?;
    creation::begin_space(&space)?;
    assert_eq!(git(&space, &["rev-list", "--count", "HEAD"])?.trim(), "1");
    Ok(())
}

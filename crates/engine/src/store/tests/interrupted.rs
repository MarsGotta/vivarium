//! What a save or a new file that was cut short left behind, put back when the folder is opened.

use super::*;

/// Writes `text` to `path` and gives the file the time its bytes were written at, as a save
/// that moves a file aside leaves it: the file keeps its own modification time.
fn write_at(path: &Path, text: &str, seconds: u64) -> io::Result<()> {
    fs::write(path, text)?;
    File::options()
        .write(true)
        .open(path)?
        .set_modified(UNIX_EPOCH + Duration::from_secs(seconds))
}

#[test]
fn interrupted_save_restores_the_original_bytes_in_a_nested_folder() -> io::Result<()> {
    let work = tempfile::tempdir()?;
    let dir = work.path().join("branches/episode");
    fs::create_dir_all(&dir)?;
    let target = dir.join("part-2.md");
    let backup = dir.join(".part-2.md.vivarium-old-123-0");
    let pending = dir.join(".part-2.md.vivarium-tmp-123-1");
    let original = "\u{feff}La marea subía.\r\nSin viento.";
    fs::write(&backup, original)?;
    fs::write(&pending, "Unfinished save")?;

    restore_interrupted_saves(work.path());
    restore_interrupted_saves(work.path());

    assert_eq!(fs::read(&target)?, original.as_bytes());
    assert!(!backup.exists());
    assert_eq!(fs::read_to_string(pending)?, "Unfinished save");
    Ok(())
}

#[test]
fn interrupted_leaves_update_restores_the_original_sidecar() -> io::Result<()> {
    let work = tempfile::tempdir()?;
    let dir = work.path().join(".vivarium/leaves/branches");
    fs::create_dir_all(&dir)?;
    let backup = dir.join(".part-2.md.json.vivarium-old-123-0");
    let original = r#"{"version":1,"comments":[{"id":"note"}]}"#;
    fs::write(&backup, original)?;

    restore_interrupted_saves(work.path());

    assert_eq!(fs::read_to_string(dir.join("part-2.md.json"))?, original);
    assert!(!backup.exists());
    Ok(())
}

/// Leaves the file at `path` as a save that was cut does: under the name it was moved aside to, and nowhere else.
fn cut(folder: &Path, path: &str) -> io::Result<()> {
    let file = folder.join(path);
    let name = file.file_name().unwrap_or_default().to_string_lossy();
    let aside = file.with_file_name(format!(".{name}.vivarium-old-123-0"));
    fs::create_dir_all(file.parent().unwrap_or(folder))?;
    fs::write(aside, path)
}

#[test]
fn what_vivarium_keeps_of_a_work_is_put_back_wherever_it_is() -> io::Result<()> {
    let work = tempfile::tempdir()?;
    let kept = [
        ".vivarium/mention-dismissals.json",
        ".vivarium/presence.json",
        ".vivarium/publication.json",
        ".vivarium/canon/proposals.json",
        ".vivarium/agent/memory/memory.md",
        ".archive/old/note.md",
    ];
    for path in kept {
        cut(work.path(), path)?;
    }

    restore_interrupted_saves(work.path());

    for path in kept {
        let file = work.path().join(path);
        assert_eq!(fs::read_to_string(&file)?, path);
        let left = leftovers(file.parent().unwrap_or(work.path()))?;
        assert!(!left.iter().any(|name| aside_target(name).is_some()));
    }
    Ok(())
}

#[test]
fn interrupted_save_uses_content_time_even_after_the_older_backup_changes_permissions()
-> io::Result<()> {
    let work = tempfile::tempdir()?;
    let target = work.path().join("part-2.md");
    let older = work.path().join(".part-2.md.vivarium-old-123-0");
    let newer = work.path().join(".part-2.md.vivarium-old-456-7");
    // A save that put its text in place and stopped before removing its backup leaves the older
    // one behind; the next save moves the text that was in place aside, and stops.
    write_at(&older, "The text before the last save", 1_000)?;
    write_at(&newer, "The last saved revision", 2_000)?;
    fs::set_permissions(&older, fs::Permissions::from_mode(0o400))?;

    restore_interrupted_saves(work.path());

    assert_eq!(fs::read_to_string(&target)?, "The last saved revision");
    assert!(!newer.exists());
    assert_eq!(
        fs::read_to_string(&older)?,
        "The text before the last save",
        "the older backup is kept where it is"
    );
    Ok(())
}

#[test]
fn interrupted_save_resolves_case_variants_as_the_volume_does() -> io::Result<()> {
    let work = tempfile::tempdir()?;
    let dir = work.path();
    let older = dir.join(".Part-2.md.vivarium-old-123-0");
    let newer = dir.join(".part-2.md.vivarium-old-456-7");
    write_at(&older, "The text before the last save", 1_000)?;
    write_at(&newer, "The last saved revision", 2_000)?;
    let case_insensitive = dir.join(".part-2.md.vivarium-old-123-0").try_exists()?;

    restore_interrupted_saves(dir);

    assert_eq!(
        fs::read_to_string(dir.join("part-2.md"))?,
        "The last saved revision"
    );
    assert!(!newer.exists());
    let earlier = if case_insensitive {
        older
    } else {
        assert!(!older.exists());
        dir.join("Part-2.md")
    };
    assert_eq!(
        fs::read_to_string(earlier)?,
        "The text before the last save"
    );
    Ok(())
}

#[test]
fn interrupted_save_keeps_an_existing_file_and_its_backup() -> io::Result<()> {
    let work = tempfile::tempdir()?;
    let target = work.path().join("part-2.md");
    let backup = work.path().join(".part-2.md.vivarium-old-123-0");
    fs::write(&target, "Outside edit")?;
    fs::write(&backup, "Earlier version")?;

    restore_interrupted_saves(work.path());

    assert_eq!(fs::read_to_string(target)?, "Outside edit");
    assert_eq!(fs::read_to_string(backup)?, "Earlier version");
    Ok(())
}

#[test]
fn interrupted_save_keeps_every_backup_of_a_file_that_is_there() -> io::Result<()> {
    let work = tempfile::tempdir()?;
    let target = work.path().join("part-2.md");
    let older = work.path().join(".part-2.md.vivarium-old-123-0");
    let newer = work.path().join(".part-2.md.vivarium-old-456-7");
    fs::write(&target, "Outside edit")?;
    write_at(&older, "The text before the last save", 1_000)?;
    write_at(&newer, "The last saved revision", 2_000)?;

    restore_interrupted_saves(work.path());

    assert_eq!(fs::read_to_string(&target)?, "Outside edit");
    assert_eq!(fs::read_to_string(&older)?, "The text before the last save");
    assert_eq!(fs::read_to_string(&newer)?, "The last saved revision");
    Ok(())
}

#[test]
fn interrupted_save_does_not_follow_symbolic_links() -> io::Result<()> {
    let work = tempfile::tempdir()?;
    let outside = tempfile::tempdir()?;
    let target = outside.path().join("part-2.md");
    let backup = outside.path().join(".part-2.md.vivarium-old-123-0");
    let link = work.path().join(".part-2.md.vivarium-old-123-0");
    symlink(outside.path(), work.path().join("linked"))?;
    fs::write(&backup, "Other work")?;
    symlink(&backup, &link)?;

    restore_interrupted_saves(work.path());

    assert!(!target.exists());
    assert!(!work.path().join("part-2.md").exists());
    assert_eq!(fs::read_link(link)?, backup);
    assert_eq!(fs::read_to_string(backup)?, "Other work");
    Ok(())
}

#[test]
fn a_folder_that_cannot_be_read_does_not_keep_the_rest_from_being_restored() -> io::Result<()> {
    let work = tempfile::tempdir()?;
    let target = work.path().join("part-2.md");
    let backup = work.path().join(".part-2.md.vivarium-old-123-0");
    fs::write(&backup, "La marea subía.")?;
    let reference = work.path().join("reference");
    fs::create_dir(&reference)?;
    fs::write(reference.join("notes.md"), "Notas")?;
    fs::set_permissions(&reference, fs::Permissions::from_mode(0o000))?;

    restore_interrupted_saves(work.path());

    fs::set_permissions(&reference, fs::Permissions::from_mode(0o755))?;
    assert_eq!(fs::read_to_string(&target)?, "La marea subía.");
    assert_eq!(fs::read_to_string(reference.join("notes.md"))?, "Notas");
    Ok(())
}

#[test]
fn recovery_leaves_files_that_only_look_like_backups() -> io::Result<()> {
    let work = tempfile::tempdir()?;
    for name in [
        ".notes.vivarium-old-copy",
        ".notes.vivarium-old-",
        ".notes.vivarium-old-12",
        ".notes.vivarium-old-1-x",
        "..vivarium-old-1-2",
    ] {
        fs::write(work.path().join(name), "Not made by a save")?;
    }
    let shared = work.path().join("shared.md");
    fs::write(&shared, "Another name for the same bytes")?;
    fs::hard_link(&shared, work.path().join(".part-2.md.vivarium-old-1-2"))?;

    restore_interrupted_saves(work.path());

    assert!(!work.path().join("notes").exists());
    assert!(!work.path().join("part-2.md").exists());
    assert!(work.path().join(".notes.vivarium-old-copy").exists());
    assert!(work.path().join(".part-2.md.vivarium-old-1-2").exists());
    Ok(())
}

#[test]
fn recovery_does_not_enter_a_hidden_folder_that_is_a_link() -> io::Result<()> {
    let work = tempfile::tempdir()?;
    let outside = tempfile::tempdir()?;
    let sidecars = outside.path().join("leaves-elsewhere");
    fs::create_dir(&sidecars)?;
    let backup = sidecars.join(".part-2.md.json.vivarium-old-123-0");
    fs::write(&backup, "Other work")?;
    fs::create_dir(work.path().join(".vivarium"))?;
    symlink(&sidecars, work.path().join(".vivarium/leaves"))?;
    symlink(outside.path(), work.path().join("linked"))?;

    restore_interrupted_saves(work.path());

    assert!(backup.exists());
    assert!(!sidecars.join("part-2.md.json").exists());
    Ok(())
}

#[test]
fn recovery_does_not_follow_a_work_folder_swapped_for_a_link() -> io::Result<()> {
    let outside = tempfile::tempdir()?;
    let backup = outside.path().join(".part-2.md.vivarium-old-123-0");
    fs::write(&backup, "Other work")?;
    let parent = tempfile::tempdir()?;
    let work = parent.path().join("work");
    symlink(outside.path(), &work)?;

    restore_interrupted_saves(&work);

    assert!(backup.exists());
    assert!(!outside.path().join("part-2.md").exists());
    Ok(())
}

#[test]
fn a_new_file_never_has_two_names_and_a_crash_leftover_is_cleaned_up() -> io::Result<()> {
    let work = tempfile::tempdir()?;
    let directory = Directory::open(work.path())?;
    let path = Path::new("close/part.md.json");
    Store::default().create_inside(&directory, path, b"{\"id\":\"close-1\"}", true)?;
    assert_eq!(leftovers(&work.path().join("close"))?, ["part.md.json"]);
    assert_eq!(directory.read(path)?, b"{\"id\":\"close-1\"}");

    // What an older store left when it stopped between linking and removing the scratch name.
    let file = work.path().join("close/part.md.json");
    fs::hard_link(
        &file,
        work.path().join("close/.part.md.json.vivarium-tmp-12-3"),
    )?;
    assert!(directory.read(path).is_err());

    restore_interrupted_saves(work.path());
    assert_eq!(directory.read(path)?, b"{\"id\":\"close-1\"}");
    assert_eq!(leftovers(&work.path().join("close"))?, ["part.md.json"]);
    Ok(())
}

#[test]
fn a_second_name_is_dropped_in_hidden_folders_too() -> io::Result<()> {
    let work = tempfile::tempdir()?;
    for folder in [".archive/old", ".vivarium/agent/journal", ".vivarium/other"] {
        fs::create_dir_all(work.path().join(folder))?;
        let file = work.path().join(folder).join("note.md");
        fs::write(&file, "Kept")?;
        fs::hard_link(
            &file,
            work.path().join(folder).join(".note.md.vivarium-tmp-12-3"),
        )?;
    }

    restore_interrupted_saves(work.path());

    for folder in [".archive/old", ".vivarium/agent/journal", ".vivarium/other"] {
        assert_eq!(
            leftovers(&work.path().join(folder))?,
            ["note.md"],
            "{folder}"
        );
    }
    Ok(())
}

#[test]
fn a_second_name_is_dropped_at_the_space_level_too() -> io::Result<()> {
    let space = tempfile::tempdir()?;
    fs::create_dir_all(space.path().join(".vivarium"))?;
    for folder in ["", ".vivarium"] {
        let file = space.path().join(folder).join("settings.json");
        fs::write(&file, "{}")?;
        fs::hard_link(
            &file,
            space
                .path()
                .join(folder)
                .join(".settings.json.vivarium-tmp-9-1"),
        )?;
    }

    restore_space_files(space.path());

    assert_eq!(leftovers(space.path())?, [".vivarium", "settings.json"]);
    assert_eq!(
        leftovers(&space.path().join(".vivarium"))?,
        ["settings.json"]
    );
    Ok(())
}

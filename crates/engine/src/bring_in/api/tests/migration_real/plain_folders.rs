//! A folder that is no space yet.

use super::*;

#[test]
fn a_plain_folder_is_not_touched_until_the_author_allows_a_space_and_versions() -> Test {
    let (_dir, space, engine) = plain_folder()?;
    let before = files(&space)?;
    assert!(matches!(
        engine.space_status(),
        SpaceStatus::NotASpace { .. }
    ));
    assert!(!space.join("vivarium.yml").exists() && !space.join(".git").exists());
    assert!(engine.migration_offers().is_empty());
    engine.create_space_here()?;
    assert!(matches!(engine.space_status(), SpaceStatus::Space { .. }));
    assert_eq!(
        fs::read_to_string(space.join("vivarium.yml"))?,
        "vivarium: 1\nkind: author-space\n"
    );
    // The first version holds the marker and nothing the author wrote.
    assert_eq!(git(&space, &["rev-list", "--count", "HEAD"])?.trim(), "1");
    assert_eq!(
        git(&space, &["ls-tree", "-r", "--name-only", "HEAD"])?.trim(),
        "vivarium.yml"
    );
    let mut now = files(&space)?;
    now.remove("vivarium.yml");
    assert_eq!(now, before, "a file the author wrote changed");
    // The folder can be brought in now, and the conversion keeps versions.
    assert_eq!(engine.migration_offers().len(), 1);
    Ok(())
}

#[test]
fn a_space_cannot_be_started_where_one_already_is() -> Test {
    let (_dir, _space, engine) = started()?;
    assert!(engine.create_space_here().is_err());
    Ok(())
}

#[test]
fn a_folder_inside_a_repository_is_not_made_a_space() -> Test {
    let (_dir, space, engine) = plain_folder()?;
    let inner = space.join("faro");
    git(&space, &["init", "-q", "-b", "main"])?;
    engine.open_space(&inner);
    assert!(engine.create_space_here().is_err());
    assert!(!inner.join("vivarium.yml").exists());
    Ok(())
}

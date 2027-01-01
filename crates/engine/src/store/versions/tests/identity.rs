//! Whose name a version goes under, and what of the author's setup does not run.

use super::*;

#[test]
fn the_authors_hooks_do_not_run() -> Tested {
    let space = Space::new("hooks")?.with_repository()?;
    let marker = space.file(".git/ran-the-hook");
    let hook = space.file(".git/hooks/post-index-change");
    fs::write(&hook, format!("#!/bin/sh\ntouch '{}'\n", marker.display()))?;
    fs::set_permissions(&hook, fs::Permissions::from_mode(0o755))?;
    space.write("work/part.md", "Texto.\n")?;

    recorded(record(&space.0, &[space.file("work/part.md")]))?;

    assert!(
        !marker.exists(),
        "a hook of the author's ran while a version was recorded"
    );
    Ok(())
}

/// The identity git's own configuration names in the space, when it names both a name and an address.
fn configured_identity(space: &Space) -> Result<Option<String>, Box<dyn std::error::Error>> {
    let name = space.ask(&["config", "--get", "user.name"]);
    let email = space.ask(&["config", "--get", "user.email"]);
    let pair = match (name, email) {
        (Ok(name), Ok(email)) if !name.is_empty() && !email.is_empty() => {
            Some(format!("{} <{}>", name.trim(), email.trim()))
        }
        _ => None,
    };
    Ok(pair)
}

#[test]
fn a_version_is_recorded_under_the_identity_of_the_spaces_configuration() -> Tested {
    let space = Space::new("identity")?;
    space.run(&["init", "-q"])?;
    space.run(&["config", "user.name", "Lía Montero"])?;
    space.run(&["config", "user.email", "lia@example.invalid"])?;
    space.write("work/part.md", "Con nombre.\n")?;
    recorded(record(&space.0, &[space.file("work/part.md")]))?;

    assert_eq!(
        space
            .ask(&["log", "-1", "--format=%an <%ae> | %cn <%ce>"])?
            .trim(),
        "Lía Montero <lia@example.invalid> | Lía Montero <lia@example.invalid>"
    );
    Ok(())
}

#[test]
fn a_version_is_recorded_as_vivarium_when_no_configuration_names_anyone() -> Tested {
    let space = Space::new("unnamed")?;
    space.run(&["init", "-q"])?;
    space.write("work/part.md", "Sin nombre.\n")?;
    recorded(record(&space.0, &[space.file("work/part.md")]))?;

    // Git's configuration is whatever this Mac offers beyond the space's own, which names nobody here.
    let expected =
        configured_identity(&space)?.unwrap_or_else(|| "Vivarium <vivarium@localhost>".to_owned());
    assert_eq!(
        space
            .ask(&["log", "-1", "--format=%an <%ae> | %cn <%ce>"])?
            .trim(),
        format!("{expected} | {expected}")
    );
    Ok(())
}

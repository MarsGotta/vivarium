//! The front matter a converted file ends with.

use super::*;

/// Gives a file of the fixture a front matter of its own, as the author's real files have, and keeps the
/// space clean for git.
fn with_front(space: &Path, rel: &str, front: &str) -> Test {
    let path = space.join(rel);
    let text = fs::read_to_string(&path)?;
    let body = vivarium_core::split(&text).body.to_owned();
    fs::write(path, format!("{front}{body}"))?;
    Ok(())
}

/// The fixture with front matter of its own on the files the author's real folder has it on, brought in.
fn converted_with_fronts() -> Result<BTreeMap<String, Vec<u8>>, Box<dyn Error>> {
    let (_dir, space, engine) = started()?;
    give_fronts(&space)?;
    propose(&engine, &space)?;
    decide_with_a_seed(&engine)?;
    engine.apply_migration(FOLDER)?;
    wait_until_done(&engine, FOLDER)?;
    assert_eq!(engine.migration(FOLDER)?.problem, None);
    files(&space)
}

fn decide_with_a_seed(engine: &Engine) -> Test {
    decide(engine)?;
    engine.set_migration_kind(
        FOLDER,
        "bible:biblia/01-punto-de-partida.md",
        BibleKind::Seed,
    )?;
    engine.set_migration_title(FOLDER, "Las luces del muelle")?;
    accept_all(engine)
}

fn give_fronts(space: &Path) -> Test {
    for (rel, front) in [
        (
            "faro/tono.md",
            "---\ntype: Tono\ntitle: \"Tono\"\nowner: ana\n---\n",
        ),
        (
            "faro/biblia/01-punto-de-partida.md",
            "---\ntype: Semilla\ndescription: \"Dónde empieza\"\n---\n",
        ),
        // A second front matter: the first is the skill's, the second is a file brought in before.
        (
            "skills/voz-faro/SKILL.md",
            "---\nname: voz-faro\n---\n\n---\ntype: Skill\nmood: seco\n---\n",
        ),
        (
            "escritura/guia-narrativa.md",
            "---\ntitle: Guía narrativa\n---\n\n---\nowner: ana\n---\n",
        ),
    ] {
        with_front(space, rel, front)?;
    }
    git(space, &["add", "-A"])?;
    git(space, &["commit", "-q", "-m", "Files with front matter"])?;
    Ok(())
}

/// gdd:real-16
#[test]
fn a_file_with_a_front_matter_of_its_own_makes_one_front_matter_not_two() -> Test {
    let after = converted_with_fronts()?;
    for path in [
        "faro/outline.md",
        "faro/tone.md",
        "faro/zeed.md",
        "voice/current/narrative.md",
    ] {
        let made = text(&after, path)?;
        let parts = vivarium_core::split(&made);
        assert!(!parts.front.is_empty(), "{path} has no front matter");
        assert!(
            vivarium_core::extra_front(parts.body).is_none(),
            "{path} holds a second front matter:\n{made}"
        );
        assert_eq!(made.matches("\n---\n").count(), 1, "{path}:\n{made}");
    }
    holds(
        &after,
        "practice/narrative-guide.md",
        &["## Ahora"],
        &["owner: ana", "---"],
    )
}

/// gdd:real-16
#[test]
fn vivariums_keys_come_first_and_the_sources_other_keys_follow() -> Test {
    let after = converted_with_fronts()?;
    holds(
        &after,
        "faro/outline.md",
        &["type: Outline\ntitle: \"Escaleta\"\n---\n"],
        &["Escaleta\ntitle", "type: Escaleta"],
    )?;
    holds(
        &after,
        "faro/tone.md",
        &["type: Tone\ntitle: \"Tono\"\nowner: ana\n---\n"],
        &["type: Tono"],
    )?;
    holds(
        &after,
        "faro/zeed.md",
        &["type: Zeed\ndescription: \"Dónde empieza\"\n---\n"],
        &["Semilla"],
    )?;
    holds(
        &after,
        "voice/current/narrative.md",
        &["type: Voice\n", "mood: seco\n", "Tercera persona cercana"],
        &["type: Skill"],
    )?;
    // The originals stay as they were.
    assert!(text(&after, "faro/archive/biblia/03-escaleta.md")?.contains("type: Escaleta"));
    Ok(())
}

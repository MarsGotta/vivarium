//! Where the voice, the guide and what she learned go.

use super::*;

#[test]
fn where_we_are_the_voice_and_the_practice_guide_have_their_places() -> Test {
    let after = converted_files()?;
    let here = "faro/where-we-are.md";
    holds(
        &after,
        here,
        &[
            "type: State",
            "Los tres primeros capítulos están publicados.",
        ],
        &["Cómo usar este documento"],
    )?;
    holds(&after, "voice/index.md", &["type: Voice"], &[])?;
    holds(
        &after,
        "voice/current/narrative.md",
        &["Tercera persona cercana, frases cortas"],
        &[],
    )?;
    assert!(after.contains_key("voice/log.md"));
    holds(
        &after,
        "practice/narrative-guide.md",
        &["## Ahora\n\nEl subtexto en los diálogos"],
        &[],
    )
}

/// The fixture folder with a table of what the author learned beside their guide, as a git space.
fn started_with_learnings() -> Result<(tempfile::TempDir, PathBuf, Engine), Box<dyn Error>> {
    let dir = tempfile::tempdir()?;
    let space = fs::canonicalize(dir.path())?;
    copy(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/legacy-serial-space"),
        &space,
    )?;
    fs::write(
        space.join("escritura/aprendizajes.md"),
        "# Aprendizajes\n\n| Fecha | Escena | Aprendizaje | Antes | Después |\n|---|---|---|---|---|\n| 2026-11-20 | intimidad | Sin diálogo críptico | «Eso lo sabes» | «Ya sabes lo de Teo» |\n| 2026-11-22 | pelea | Golpes cortos |  |  |\n",
    )?;
    fs::write(space.join("vivarium.yml"), "vivarium: 1\n")?;
    git(&space, &["init", "-q", "-b", "main"])?;
    git(&space, &["add", "-A"])?;
    git(&space, &["commit", "-q", "-m", "Prepared space"])?;
    let (events, _inbox) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-11T10:00:00+01:00".to_owned())?;
    engine.open_space(&space);
    Ok((dir, space, engine))
}

#[test]
fn a_log_of_what_the_author_learned_becomes_proposed_rules_and_going_back_removes_them() -> Test {
    let (_dir, space, engine) = started_with_learnings()?;
    let before = files(&space)?;
    converted(&engine, &space)?;
    let after = files(&space)?;
    let made = text(&after, "voice/preferences.md")?;
    for word in [
        "type: Preferences",
        "## Sin diálogo críptico",
        "Estado: propuesta",
        "Escena: intimidad",
        "Antes: «Eso lo sabes»",
        "## Golpes cortos",
    ] {
        assert!(made.contains(word), "{word}");
    }
    let rules = vivarium_core::preferences(&made);
    assert_eq!(rules.len(), 2);
    assert!(
        rules.iter().all(|rule| rule.proposed),
        "none is a rule until the author says so"
    );
    assert!(vivarium_core::rules_for(&made, None).is_empty());
    assert_eq!(
        after.get("escritura/aprendizajes.md"),
        before.get("escritura/aprendizajes.md")
    );
    engine.undo_migration(FOLDER)?;
    assert!(!space.join("voice/preferences.md").exists());
    Ok(())
}

#[test]
fn the_voice_and_the_guide_move_to_the_archive_and_the_other_skills_and_the_social_files_stay()
-> Test {
    let before = files(&started()?.1)?;
    let after = converted_files()?;
    for kept in ["skills/oficio-faro/SKILL.md", "redes/calendario.md"] {
        assert_eq!(after.get(kept), before.get(kept), "{kept}");
    }
    // One source: the originals are in the archive, byte for byte, and no longer in `skills/` nor `escritura/`.
    for moved in ["escritura/guia-narrativa.md", "skills/voz-faro/SKILL.md"] {
        assert_eq!(after.get(&format!("archive/{moved}")), before.get(moved));
        assert!(!after.contains_key(moved), "{moved} is still offered");
    }
    Ok(())
}

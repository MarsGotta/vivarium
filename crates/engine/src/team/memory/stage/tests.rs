use std::fs;
use std::path::Path;

use super::*;
use crate::store::Directory;
use crate::team::memory::assemble;
use crate::team::memory::tray::{Stored, TrayKind, TrayOperation};

fn space() -> Result<(tempfile::TempDir, Layers), Box<dyn std::error::Error>> {
    let space = tempfile::tempdir()?;
    fs::create_dir_all(space.path().join("tidewater"))?;
    let work = Directory::open(&space.path().join("tidewater"))?;
    let layers = Layers::open(&work)?;
    Ok((space, layers))
}

fn put(root: &Path, relative: &str, text: &str) -> Result<(), Box<dyn std::error::Error>> {
    let file = root.join(relative);
    fs::create_dir_all(file.parent().ok_or("no parent")?)?;
    fs::write(file, text)?;
    Ok(())
}

fn proposal(target: Target, operation: TrayOperation, text: &str) -> New {
    New {
        layer: AgentLayer::Space,
        target,
        operation,
        text: text.to_owned(),
        title: Some("Ritmo".to_owned()),
        kind: Some("preference".to_owned()),
        valid_from: None,
        root: None,
    }
}

fn origin() -> Provenance {
    Provenance {
        id: "p1".to_owned(),
        source: "tidewater/.vivarium/conversations/c.json#t".to_owned(),
        from_archive: false,
        by: "ai:claude".to_owned(),
        at: "2026-12-12T10:00:00Z".to_owned(),
    }
}

fn staged(layers: &Layers, new: New, waiting: &[Stored]) -> Result<Stored, Refusal> {
    let caps = Caps::default();
    stage(
        &Context {
            layers,
            caps: &caps,
            waiting,
        },
        new,
        origin(),
    )
}

#[test]
fn a_new_memory_is_pinned_to_nothing_and_an_update_to_the_hash_of_the_file_it_changes()
-> Result<(), Box<dyn std::error::Error>> {
    let (space, layers) = space()?;
    let target = || Target::Memory("ritmo".to_owned());
    let added = staged(
        &layers,
        proposal(target(), TrayOperation::Add, "Cierra con un gesto."),
        &[],
    )?;
    assert_eq!(
        (added.base.clone(), added.label.as_str()),
        (None, "preference")
    );
    put(
        space.path(),
        ".vivarium/agent/memory/ritmo.md",
        "---\ntype: preference\nstatus: accepted\n---\nCierra con un gesto.\n",
    )?;
    let update = staged(
        &layers,
        proposal(target(), TrayOperation::Update, "Cierra con una imagen."),
        &[],
    )?;
    assert_eq!(
        update.base,
        Some(store::hash(
            b"---\ntype: preference\nstatus: accepted\n---\nCierra con un gesto.\n"
        ))
    );
    assert_eq!(
        staged(
            &layers,
            proposal(target(), TrayOperation::Add, "Otra."),
            &[]
        ),
        Err(Refusal::Exists)
    );
    assert_eq!(
        staged(
            &layers,
            proposal(target(), TrayOperation::Update, "Cierra con un gesto."),
            &[]
        ),
        Err(Refusal::Unchanged)
    );
    Ok(())
}

#[test]
fn what_cannot_be_shown_is_refused_with_its_reason() -> Result<(), Box<dyn std::error::Error>> {
    let (_space, layers) = space()?;
    let memory = || Target::Memory("ritmo".to_owned());
    let long = "x".repeat(2_501);
    let cases = [
        (proposal(memory(), TrayOperation::Add, "  "), Refusal::Empty),
        (
            proposal(memory(), TrayOperation::Add, &long),
            Refusal::TooLong(2_500),
        ),
        (
            proposal(memory(), TrayOperation::Add, "---\ntype: x\n---\nY"),
            Refusal::Front,
        ),
        (
            proposal(memory(), TrayOperation::Invalidate, "Ya no vale."),
            Refusal::Missing,
        ),
        (
            proposal(Target::Identity, TrayOperation::Invalidate, "No."),
            Refusal::NotAllowed,
        ),
        (
            proposal(Target::Work, TrayOperation::Add, "Notas."),
            Refusal::Layer,
        ),
        (
            proposal(
                Target::Skill("voz".to_owned()),
                TrayOperation::Update,
                "Sin cabecera.",
            ),
            Refusal::Skill,
        ),
    ];
    for (new, wanted) in cases {
        assert_eq!(staged(&layers, new, &[]), Err(wanted));
    }
    let mut untitled = proposal(memory(), TrayOperation::Add, "Algo.");
    untitled.title = None;
    assert_eq!(staged(&layers, untitled, &[]), Err(Refusal::Memory));
    let mut odd = proposal(memory(), TrayOperation::Add, "Algo.");
    odd.kind = Some("mood".to_owned());
    assert_eq!(staged(&layers, odd, &[]), Err(Refusal::Memory));
    Ok(())
}

#[test]
fn invisible_characters_are_stripped_and_an_exact_copy_that_waits_is_dropped()
-> Result<(), Box<dyn std::error::Error>> {
    let (_space, layers) = space()?;
    let target = || Target::Memory("ritmo".to_owned());
    let first = staged(
        &layers,
        proposal(
            target(),
            TrayOperation::Add,
            "Cierra\u{200b} con\u{202e} un gesto.",
        ),
        &[],
    )?;
    assert_eq!(first.text, "Cierra con un gesto.");
    let again = staged(
        &layers,
        proposal(target(), TrayOperation::Add, "Cierra con un gesto."),
        std::slice::from_ref(&first),
    );
    assert_eq!(again, Err(Refusal::Waiting));
    assert!(Refusal::Waiting.dropped() && !Refusal::Empty.dropped());
    Ok(())
}

#[test]
fn the_caps_come_from_the_settings_and_the_index_may_not_pass_its_own()
-> Result<(), Box<dyn std::error::Error>> {
    let (space, layers) = space()?;
    put(
        space.path(),
        ".vivarium/agent/settings.json",
        r#"{"version":1,"caps":{"author":120,"memoryIndex":200}}"#,
    )?;
    put(
        space.path(),
        ".vivarium/agent/memory.md",
        &format!("# Memoria\n\n- [{}](memory/viejo.md)\n", "v".repeat(150)),
    )?;
    let caps = assemble::caps_of(&layers);
    let context = Context {
        layers: &layers,
        caps: &caps,
        waiting: &[],
    };
    let author = proposal(Target::Author, TrayOperation::Add, &"a".repeat(121));
    assert_eq!(
        stage(&context, author, origin()),
        Err(Refusal::TooLong(120))
    );
    let more = proposal(
        Target::Memory("nuevo".to_owned()),
        TrayOperation::Add,
        "Algo breve.",
    );
    assert_eq!(
        stage(&context, more, origin()),
        Err(Refusal::IndexFull(200))
    );
    Ok(())
}

#[test]
fn a_skill_names_its_layer_folder_and_needs_a_description() -> Result<(), Box<dyn std::error::Error>>
{
    let (space, layers) = space()?;
    let skill = |layer| New {
        layer,
        target: Target::Skill("continuidad".to_owned()),
        operation: TrayOperation::Update,
        text: "---\nname: continuidad\ndescription: Cuándo revisar la continuidad.\n---\nPasos.\n"
            .to_owned(),
        title: None,
        kind: None,
        valid_from: None,
        root: None,
    };
    let added = staged(&layers, skill(AgentLayer::Space), &[])?;
    assert_eq!(
        (added.operation, added.kind, added.base),
        (TrayOperation::Add, TrayKind::Skill, None)
    );
    put(
        space.path(),
        "skills/continuidad/SKILL.md",
        "---\ndescription: Antes.\n---\nAntes.\n",
    )?;
    let changed = staged(&layers, skill(AgentLayer::Space), &[])?;
    assert_eq!(changed.operation, TrayOperation::Update);
    assert!(changed.base.is_some());
    let work = staged(&layers, skill(AgentLayer::Work), &[])?;
    assert_eq!(
        work.operation,
        TrayOperation::Add,
        "the work's own skills are another folder"
    );
    Ok(())
}

#[test]
fn a_target_is_one_of_four_words_or_a_plain_name() {
    for good in ["identity", "author", "work", "memory/ritmo", "skill/voz-1"] {
        assert!(Target::parse(good).is_some(), "{good}");
    }
    for bad in [
        "memory/../x",
        "memory/",
        "memory/A",
        "skill/a/b",
        "/etc/passwd",
        "identity.md",
        "memory/x.md",
    ] {
        assert!(Target::parse(bad).is_none(), "{bad}");
    }
}

#[test]
fn a_tray_that_is_full_takes_no_more() -> Result<(), Box<dyn std::error::Error>> {
    let (_space, layers) = space()?;
    let first = staged(
        &layers,
        proposal(Target::Memory("uno".to_owned()), TrayOperation::Add, "Uno."),
        &[],
    )?;
    let full = vec![first; 40];
    let more = proposal(Target::Memory("dos".to_owned()), TrayOperation::Add, "Dos.");
    assert_eq!(staged(&layers, more, &full), Err(Refusal::Full));
    Ok(())
}

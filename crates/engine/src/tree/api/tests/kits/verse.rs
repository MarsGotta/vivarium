//! A poem and a text in lines: read, saved and searched line by line.

use super::*;

#[test]
fn a_poem_opens_line_by_line_with_its_indentation() -> Test {
    let (_dir, engine, id, file) = poem_work()?;
    let view = engine.open_branch(&id, &file)?;
    assert!(view.level.verse && view.level.publishable);
    assert_eq!(
        lines(&view.blocks),
        [
            "El agua vuelve\nsin pedir permiso\n    a la arena.",
            "Sola.",
            "Otra estrofa,\ncon su eco."
        ]
    );
    Ok(())
}

/// The HTML a poem goes out in, saved as a part and as the whole work.
fn saved_pages(engine: &Engine, id: &str, file: &str) -> Result<Vec<String>, Box<dyn Error>> {
    let out = tempfile::tempdir()?;
    engine.choose_outputs_folder(id, out.path())?;
    let view = engine.open_branch(id, file)?;
    let part = engine.write_outputs(id, file, &view.revision)?;
    let everything = BookChoice {
        all: true,
        front: false,
        index: false,
        tables: true,
        sources: false,
    };
    let book = engine.save_book(id, &everything)?;
    let names = part.files.iter().chain(&book.files);
    let pages = names.filter(|name| name.ends_with(".html"));
    pages
        .map(|name| Ok(fs::read_to_string(out.path().join(name))?))
        .collect()
}

#[test]
fn a_poem_goes_out_line_by_line_with_its_indentation() -> Test {
    let (dir, engine, id, file) = poem_work()?;
    let path = dir.path().join(&id).join(&file);
    fs::write(&path, POEM.replace("\nEl agua", "\n    El *agua*"))?;
    engine.open_work(&id)?;
    let mut copied = String::new();
    engine.copy_part(&id, &file, |_, html| {
        copied = html.to_owned();
        Ok(())
    })?;
    assert!(copied.contains("    El <em>agua</em>"), "{copied}");
    let pages = saved_pages(&engine, &id, &file)?;
    assert_eq!(pages.len(), 2);
    for page in pages {
        assert!(
            page.contains(">    El <em>agua</em> vuelve</div>")
                && page.contains(">    a la arena.</div>"),
            "{page}"
        );
    }
    Ok(())
}

#[test]
fn saving_a_poem_with_no_edit_leaves_its_bytes_and_one_edited_line_changes_only_that_line() -> Test
{
    let (dir, engine, id, file) = poem_work()?;
    let path = dir.path().join(&id).join(&file);
    let view = engine.open_branch(&id, &file)?;
    let same: Vec<BlockEdit> = view
        .blocks
        .iter()
        .map(|block| match block {
            Block::Paragraph { id, runs } => BlockEdit::Paragraph {
                id: Some(id.clone()),
                runs: runs.clone(),
            },
            _ => unreachable!("a poem holds only paragraphs"),
        })
        .collect();
    let receipt = engine.save_branch(&id, &file, same, &view.revision, false, None)?;
    assert_eq!(fs::read_to_string(&path)?, POEM);
    let Block::Paragraph { id: first, .. } = &view.blocks[0] else {
        return Err("no first stanza".into());
    };
    let edits = vec![
        paragraph(first, "El agua vuelve\nsin pedir perdón\n    a la arena."),
        paragraph("b1", "Sola."),
        paragraph("b2", "Otra estrofa,\ncon su eco."),
    ];
    let again = engine.open_branch(&id, &file)?;
    engine.save_branch(&id, &file, edits, &receipt.revision, false, None)?;
    assert_eq!(
        fs::read_to_string(&path)?,
        POEM.replace("sin pedir permiso  ", "sin pedir perdón  ")
    );
    assert_eq!(again.revision, receipt.revision);
    Ok(())
}

#[test]
fn a_line_added_while_writing_is_a_single_newline_and_a_stanza_is_a_blank_line() -> Test {
    let (dir, engine, id, file) = poem_work()?;
    let path = dir.path().join(&id).join(&file);
    let view = engine.open_branch(&id, &file)?;
    let ids: Vec<String> = view
        .blocks
        .iter()
        .filter_map(|block| match block {
            Block::Paragraph { id, .. } => Some(id.clone()),
            _ => None,
        })
        .collect();
    let edits = vec![
        paragraph(
            &ids[0],
            "El agua vuelve\nsin pedir permiso\n    a la arena.",
        ),
        paragraph(&ids[1], "Sola.\nMuy sola."),
        paragraph(&ids[2], "Otra estrofa,\ncon su eco."),
        paragraph("nueva", "Una estrofa nueva,\n  con sangría\ny cierre"),
    ];
    engine.save_branch(&id, &file, edits, &view.revision, false, None)?;
    let written = fs::read_to_string(&path)?;
    assert_eq!(
        written,
        POEM.replace("Sola.\n", "Sola.\nMuy sola.\n")
            + "\nUna estrofa nueva,\n  con sangría\ny cierre\n"
    );
    assert!(!written.contains("sola.  \n") && !written.contains("\\\n"));
    let reopened = engine.open_branch(&id, &file)?;
    assert_eq!(lines(&reopened.blocks)[1], "Sola.\nMuy sola.");
    assert_eq!(
        lines(&reopened.blocks)[3],
        "Una estrofa nueva,\n  con sangría\ny cierre"
    );
    Ok(())
}

const LINES: &str = "---\ntype: Branch\nx-vivarium-level: texto-en-lineas\nstatus: draft\ntitle: La orilla\n---\n\nEl agua vuelve\nsin pedir permiso\n\nNora espera\nen la orilla\n";

/// A short text in lines, which has scenes and is read line by line.
fn lined_work() -> Result<(tempfile::TempDir, Engine, String, String), Box<dyn Error>> {
    let (dir, engine, id) = created("short-prose", "collection", "Cartas", &[])?;
    engine.open_work(&id)?;
    let section = engine.add_branch(&id, None, Some("seccion"))?.id;
    let file = engine
        .add_branch(&id, Some(&section), Some("texto-en-lineas"))?
        .id;
    fs::write(dir.path().join(&id).join(&file), LINES)?;
    engine.open_work(&id)?;
    Ok((dir, engine, id, file))
}

#[test]
fn a_text_in_lines_keeps_its_lines_after_a_change_of_its_scenes() -> Test {
    let (dir, engine, id, file) = lined_work()?;
    let path = dir.path().join(&id).join(&file);
    let view = engine.open_branch(&id, &file)?;
    let first = view.blocks.first().ok_or("no block")?.id().to_owned();
    engine.scene_action(
        &id,
        &file,
        &view.revision,
        SceneAction::SplitAfter { block: first },
    )?;

    // The text the engine holds after the change, which the next one is made from, is still read in lines.
    let held = engine
        .state()
        .open
        .as_ref()
        .map(|open| open.document().is_verse());
    assert_eq!(held, Some(true));

    let again = engine.open_branch(&id, &file)?;
    let stanzas = |blocks: &[Block]| -> Vec<String> {
        let mut shown = lines(blocks);
        shown.retain(|line| !line.contains("<!--"));
        shown
    };
    assert_eq!(
        stanzas(&again.blocks),
        [
            "El agua vuelve\nsin pedir permiso",
            "Nora espera\nen la orilla"
        ]
    );

    let mut edits: Vec<BlockEdit> = again
        .blocks
        .into_iter()
        .map(Block::unchanged_edit)
        .collect();
    let last = edits.len() - 1;
    let BlockEdit::Paragraph {
        id: Some(block), ..
    } = edits[last].clone()
    else {
        return Err("the last block is not a stanza".into());
    };
    edits[last] = paragraph(&block, "Nora espera\nen la orilla\ntoda la noche");
    engine.save_branch(&id, &file, edits, &again.revision, false, None)?;
    assert!(
        fs::read_to_string(&path)?.ends_with("\nNora espera\nen la orilla\ntoda la noche\n"),
        "{}",
        fs::read_to_string(&path)?
    );
    Ok(())
}

#[test]
fn an_open_text_whose_type_changes_is_read_as_its_new_type_reads() -> Test {
    let (_dir, engine, id, file) = lined_work()?;
    let in_lines = engine.open_branch(&id, &file)?;
    engine.set_branch_type(&id, &file, Some("seccion"))?;
    let in_paragraphs = engine.open_branch(&id, &file)?;
    assert_ne!(lines(&in_paragraphs.blocks), lines(&in_lines.blocks));
    engine.set_branch_type(&id, &file, Some("texto-en-lineas"))?;
    let again = engine.open_branch(&id, &file)?;
    assert_eq!(lines(&again.blocks), lines(&in_lines.blocks));
    Ok(())
}

#[test]
fn the_norm_leaves_the_two_spaces_that_end_a_verse_alone() -> Test {
    let (_dir, engine, id, file) = poem_work()?;
    engine.open_branch(&id, &file)?;
    let report = engine.check_norm(&id, &file)?;
    assert!(report.slips.is_empty(), "{:?}", report.slips);
    Ok(())
}

/// A work of `kit` with the roots given and a text of type `kind` that names them in a stanza whose lines end in two
/// spaces, written once the work was open: nothing has read it yet.
fn unread_stanza(
    (kit, kind): (&str, &str),
    roots: &[(&str, &str)],
) -> Result<(tempfile::TempDir, Engine, String, String), Box<dyn Error>> {
    let (dir, engine, id) = created(kit, "collection", "Orillas", roots)?;
    engine.open_work(&id)?;
    let file = engine.add_branch(&id, None, Some(kind))?.id;
    let names: Vec<&str> = roots.iter().map(|(_, name)| *name).collect();
    let front = format!("---\ntype: Branch\nx-vivarium-level: {kind}\nstatus: draft\n---\n");
    let stanza = format!("\n{} y la orilla  \nsin pedir permiso.\n", names.join(", "));
    fs::write(dir.path().join(&id).join(&file), front + &stanza)?;
    Ok((dir, engine, id, file))
}

/// The id of the root called `name`.
fn root_called(engine: &Engine, id: &str, name: &str) -> Result<String, Box<dyn Error>> {
    let roots = engine.list_roots(id)?.roots;
    let found = roots.into_iter().find(|root| root.name == name);
    Ok(found.ok_or("no root")?.id)
}

/// How often Métricas says that the work names `name`.
fn counted(engine: &Engine, id: &str, name: &str) -> Result<usize, Box<dyn Error>> {
    let rows = engine.work_metrics(id, None)?.roots;
    let found = rows.iter().find(|row| row.name == name);
    Ok(found.ok_or("no row")?.count)
}

/// How many appearances the page of the root called `name` lists.
fn listed(engine: &Engine, id: &str, name: &str) -> Result<usize, Box<dyn Error>> {
    let root = root_called(engine, id, name)?;
    Ok(engine.root_mentions(id, &root, None)?.rows.len())
}

#[test]
fn a_poem_names_its_roots_whatever_screen_reads_it_first() -> Test {
    let poem = || unread_stanza(("poetry", "poema"), &[("Motif", "El agua")]);
    let (_dir, engine, id, _) = poem()?;
    assert_eq!(counted(&engine, &id, "El agua")?, 1);
    assert_eq!(listed(&engine, &id, "El agua")?, 1);
    let (_dir, engine, id, _) = poem()?;
    assert_eq!(listed(&engine, &id, "El agua")?, 1);
    assert_eq!(counted(&engine, &id, "El agua")?, 1);
    Ok(())
}

#[test]
fn a_text_is_read_again_when_its_type_becomes_verse() -> Test {
    let (_dir, engine, id, _) = unread_stanza(("short-prose", "texto"), &[("Character", "Nora")])?;
    assert_eq!(
        listed(&engine, &id, "Nora")?,
        0,
        "in prose it is no paragraph"
    );
    assert_eq!(counted(&engine, &id, "Nora")?, 0);
    becomes_verse(&engine, &id, "texto")?;
    assert_eq!(listed(&engine, &id, "Nora")?, 1);
    assert_eq!(counted(&engine, &id, "Nora")?, 1);
    Ok(())
}

/// Two scenes in lines, with the first line of a stanza indented as a poem may have it: read as prose, each stanza would be cut in
/// two and every block after it would have another number.
const IN_LINES: &str = "    Nora mira el mar\ny no dice nada.\n\n    El agua vuelve\nsin pedir permiso.\n\n***\n\nIris enciende la luz de La cocina.\n";

/// A short text in lines with its cast, and [`IN_LINES`] in it.
fn text_in_lines() -> Result<(tempfile::TempDir, Engine, String, String), Box<dyn Error>> {
    let cast = [
        ("Character", "Nora"),
        ("Character", "Iris"),
        ("Place", "La cocina"),
    ];
    let (dir, engine, id, file) = unread_stanza(("short-prose", "texto-en-lineas"), &cast)?;
    let path = dir.path().join(&id).join(&file);
    let written = fs::read_to_string(&path)?;
    let front = vivarium_core::split(&written).front;
    fs::write(&path, format!("{front}\n{IN_LINES}"))?;
    Ok((dir, engine, id, file))
}

#[test]
fn who_shares_a_scene_of_a_text_in_lines_is_who_is_in_it() -> Test {
    let (_dir, engine, id, _) = text_in_lines()?;
    for (one, other, shared) in [
        ("Nora", "Iris", 0),
        ("Nora", "La cocina", 0),
        ("Iris", "La cocina", 1),
    ] {
        let [one_id, other_id] = [one, other].map(|name| root_called(&engine, &id, name));
        let edge = engine.map_edge(&id, &one_id?, &other_id?)?;
        assert_eq!(edge.scenes, Some(shared), "{one} and {other}");
    }
    Ok(())
}

#[test]
fn what_is_found_in_a_text_in_lines_is_where_the_editor_has_it() -> Test {
    let (_dir, engine, id, file) = text_in_lines()?;
    let blocks = engine.open_branch(&id, &file)?.blocks;
    let ids: Vec<_> = blocks.iter().map(Block::id).collect();
    let scenes = engine.work_scenes(&id)?.parts.remove(0).scenes;
    let starts: Vec<_> = scenes
        .iter()
        .map(|scene| scene.first_block.as_deref())
        .collect();
    assert_eq!(starts, [Some(ids[0]), Some(ids[3])]);
    engine.edit_style_caps(None, "- Prohibido: permiso")?;
    let cards = engine.style_report(&id, &file)?.cards;
    let places: Vec<_> = cards.iter().map(|card| card.block).collect();
    assert_eq!(places, [1]);
    Ok(())
}

/// What the check would propose of Nora in the first scene of `file`, waiting for the author.
fn proposed(
    engine: &Engine,
    work: &Path,
    (id, file): (&str, &str),
) -> Result<PresenceProposal, Box<dyn Error>> {
    let quote = "Ella le sujetó la mano";
    let front = "---\ntype: Branch\nx-vivarium-level: texto-en-lineas\nstatus: draft\n---\n";
    fs::write(work.join(file), format!("{front}\n{quote}.\n"))?;
    let scope = PresenceScope::Part {
        branch: file.to_owned(),
    };
    let plan = engine.presence_plan(id, &scope)?;
    let write = engine.presence_writer(&Directory::open(work)?, plan);
    let asked = Presence {
        branch: file.to_owned(),
        scene: 0,
        root: root_called(engine, id, "Nora")?,
        evidence: quote.to_owned(),
    };
    assert_eq!(write(asked)?, Outcome::Queued);
    let found = engine.presence_proposals(id, Some(&scope))?;
    Ok(found.into_iter().next().ok_or("no proposal")?)
}

#[test]
fn who_the_check_finds_is_said_to_be_in_the_part_the_tree_shows() -> Test {
    let (dir, engine, id, file) =
        unread_stanza(("short-prose", "texto-en-lineas"), &[("Character", "Nora")])?;
    let found = proposed(&engine, &dir.path().join(&id), (&id, &file))?;
    let nodes = engine.open_work(&id)?.nodes;
    let shown = nodes.iter().find(|node| node.id == file);
    assert_eq!(found.part, shown.ok_or("not in the tree")?.label);
    Ok(())
}

#[test]
fn a_line_of_the_map_counts_the_scenes_of_a_type_she_made_verse() -> Test {
    let cast = [("Character", "Nora"), ("Character", "Iris")];
    let (_dir, engine, id, _) = unread_stanza(("short-prose", "texto"), &cast)?;
    becomes_verse(&engine, &id, "texto")?;
    let [first, second] = ["Nora", "Iris"].map(|name| root_called(&engine, &id, name));
    assert_eq!(engine.map_edge(&id, &first?, &second?)?.scenes, Some(1));
    Ok(())
}

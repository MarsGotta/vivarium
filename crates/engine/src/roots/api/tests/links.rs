//! The lines the author draws on the map, the suggestions the scenes make and what she says about
//! who is in a scene, driven through the engine over the Tidewater fixture.

use std::error::Error;
use std::fs;
use std::path::Path;

use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::roots::api::links::LinkAt;
use crate::roots::api::tests::relation_scenes::{
    NORA, PART_1, PART_2, RELATION, Test, WORK, tidewater,
};
use crate::story::index::{EdgeOriginKind, MapEdge, MapEdgeKind};

const HARBOUR: &str = "roots/places/harbour.md";
const NOTE: &str = "roots/objects/note.md";
const IRIS: &str = "roots/characters/iris-calloway.md";
const DRAFT: &str = "---\ntype: Branch\nx-vivarium-level: part\ntitle: La verja\nstatus: draft\nx-vivarium-order: 1\n---\n\n";

fn edge_between<'a>(edges: &'a [MapEdge], a: &str, b: &str) -> Vec<&'a MapEdge> {
    edges
        .iter()
        .filter(|edge| {
            [&edge.from, &edge.to].contains(&&a.to_owned())
                && [&edge.from, &edge.to].contains(&&b.to_owned())
        })
        .collect()
}

fn map_edges(engine: &Engine) -> Result<Vec<MapEdge>, EngineError> {
    Ok(engine.work_map(WORK, None, None)?.edges)
}

/// Two scenes in a part that name the harbour and Nora, and one that names only the harbour.
const HARBOUR_SCENES: &str = "El puerto dormía. Nora Vance miraba las barcas.\n\n* * *\n\nEl puerto olía a sal. Nora Vance volvió con la radio.\n\n* * *\n\nEl puerto estaba solo.\n";

#[test]
fn links_1_a_labelled_link_is_written_in_the_root_it_starts_from_and_nothing_else_changes() -> Test
{
    let (space, engine) = tidewater("Nada.\n", "Nada.\n")?;
    let work = space.path().join(WORK);
    let before = fs::read_to_string(work.join(HARBOUR))?;
    engine.add_link(WORK, HARBOUR, NORA, "  vive   aquí ")?;
    let after = fs::read_to_string(work.join(HARBOUR))?;
    assert_eq!(
        after,
        before.replace(
            "x-vivarium-location: Al pie de la colina\n",
            "x-vivarium-location: Al pie de la colina\nx-vivarium-links: [{\"to\": \"/roots/characters/nora-vance.md\", \"label\": \"vive aquí\"}]\n"
        )
    );
    let again = after.clone();
    engine.add_link(WORK, HARBOUR, NORA, "vive aquí")?;
    assert_eq!(
        fs::read_to_string(work.join(HARBOUR))?,
        again,
        "the same link twice is one"
    );
    engine.add_link(WORK, HARBOUR, IRIS, "la visita")?;
    let both = fs::read_to_string(work.join(HARBOUR))?;
    assert!(both.contains("\"label\": \"vive aquí\"}, {\"to\": \"/roots/characters/iris-calloway.md\", \"label\": \"la visita\"}]"), "{both}");
    assert!(
        both.ends_with("Las barcas regresan al atardecer.\n"),
        "the body is untouched"
    );
    Ok(())
}

#[test]
fn links_2_the_map_draws_the_labelled_link_apart_from_relationships_and_text() -> Test {
    let (_space, engine) = tidewater("Nada.\n", "Nada.\n")?;
    engine.add_link(WORK, HARBOUR, NORA, "vive aquí")?;
    let edges = map_edges(&engine)?;
    let found = edge_between(&edges, HARBOUR, NORA);
    assert_eq!(found.len(), 1);
    assert!(matches!(found[0].kind, MapEdgeKind::Labelled));
    assert_eq!(found[0].label.as_deref(), Some("vive aquí"));
    let relation = edge_between(&edges, NORA, IRIS);
    assert!(
        relation
            .iter()
            .any(|edge| matches!(edge.kind, MapEdgeKind::Relationship | MapEdgeKind::Draft))
    );
    Ok(())
}

fn read(work: &Path, id: &str) -> String {
    fs::read_to_string(work.join(id)).unwrap_or_default()
}

#[test]
fn links_3_a_link_changes_its_words() -> Test {
    let (space, engine) = tidewater("Nada.\n", "Nada.\n")?;
    let work = space.path().join(WORK);
    engine.add_link(WORK, HARBOUR, NORA, "vive aquí")?;
    let link = LinkAt {
        owner: HARBOUR,
        to: NORA,
        label: "vive aquí",
    };
    engine.change_link(WORK, &link, None, Some("trabaja aquí"))?;
    let edited = read(&work, HARBOUR);
    assert!(
        edited.contains("\"label\": \"trabaja aquí\"") && !edited.contains("vive aquí"),
        "{edited}"
    );
    Ok(())
}

#[test]
fn links_3_a_link_changes_its_end() -> Test {
    let (space, engine) = tidewater("Nada.\n", "Nada.\n")?;
    let work = space.path().join(WORK);
    engine.add_link(WORK, HARBOUR, NORA, "trabaja aquí")?;
    let link = LinkAt {
        owner: HARBOUR,
        to: NORA,
        label: "trabaja aquí",
    };
    engine.change_link(WORK, &link, Some(IRIS), None)?;
    let moved = read(&work, HARBOUR);
    assert!(
        moved.contains("/roots/characters/iris-calloway.md") && !moved.contains("nora-vance"),
        "{moved}"
    );
    Ok(())
}

#[test]
fn links_3_a_link_is_removed_and_the_file_keeps_the_rest() -> Test {
    let (space, engine) = tidewater("Nada.\n", "Nada.\n")?;
    let work = space.path().join(WORK);
    let original = read(&work, HARBOUR);
    engine.add_link(WORK, HARBOUR, IRIS, "trabaja aquí")?;
    let link = LinkAt {
        owner: HARBOUR,
        to: IRIS,
        label: "trabaja aquí",
    };
    engine.remove_link(WORK, &link)?;
    assert_eq!(
        read(&work, HARBOUR),
        original.replace("colina\n", "colina\nx-vivarium-links: []\n"),
        "removing the only link leaves an empty list and the rest as it was"
    );
    assert!(matches!(
        engine.remove_link(WORK, &link),
        Err(EngineError::NotFound(_))
    ));
    Ok(())
}

#[test]
fn links_4_a_link_to_a_path_outside_the_work_or_to_itself_is_refused_and_nothing_is_written() -> Test
{
    let (space, engine) = tidewater("Nada.\n", "Nada.\n")?;
    let work = space.path().join(WORK);
    let before = fs::read(work.join(HARBOUR))?;
    for to in [
        "../outside.md",
        "/etc/passwd",
        "roots/../../x.md",
        "roots/places/missing.md",
        "",
    ] {
        assert!(
            matches!(
                engine.add_link(WORK, HARBOUR, to, "x"),
                Err(EngineError::NotFound(_))
            ),
            "{to}"
        );
    }
    assert!(matches!(
        engine.add_link(WORK, HARBOUR, HARBOUR, "x"),
        Err(EngineError::Invalid(_))
    ));
    assert!(engine.add_link(WORK, "../outside.md", NORA, "x").is_err());
    assert!(
        engine
            .add_link(WORK, HARBOUR, NORA, &"x".repeat(200))
            .is_err()
    );
    assert_eq!(fs::read(work.join(HARBOUR))?, before);
    Ok(())
}

#[test]
fn links_5_a_link_in_the_text_is_hidden_from_the_map_and_stays_in_the_text() -> Test {
    let (space, engine) = tidewater("Nada.\n", "Nada.\n")?;
    let work = space.path().join(WORK);
    let text = fs::read_to_string(work.join(HARBOUR))?;
    fs::write(
        work.join(HARBOUR),
        format!("{text}\nLa ve [Nora](../characters/nora-vance.md) cada tarde.\n"),
    )?;
    let drawn = |engine: &Engine| -> Result<bool, EngineError> {
        Ok(edge_between(&map_edges(engine)?, HARBOUR, NORA)
            .iter()
            .any(|edge| matches!(edge.kind, MapEdgeKind::Link)))
    };
    assert!(drawn(&engine)?);
    let before = fs::read_to_string(work.join(HARBOUR))?;
    engine.hide_text_link(WORK, HARBOUR, NORA)?;
    let after = fs::read_to_string(work.join(HARBOUR))?;
    assert_eq!(
        after,
        before.replace(
            "x-vivarium-location: Al pie de la colina\n",
            "x-vivarium-location: Al pie de la colina\nx-vivarium-hidden-links: [\"/roots/characters/nora-vance.md\"]\n"
        )
    );
    assert!(!drawn(&engine)?, "the map no longer draws it");
    assert!(
        after.contains("[Nora](../characters/nora-vance.md)"),
        "the text keeps the link"
    );
    assert!(
        matches!(
            engine.hide_text_link(WORK, HARBOUR, IRIS),
            Err(EngineError::Invalid(_))
        ),
        "no such link in the text"
    );
    Ok(())
}

fn suggested_between(engine: &Engine, a: &str, b: &str) -> Result<Vec<MapEdge>, EngineError> {
    Ok(edge_between(&map_edges(engine)?, a, b)
        .into_iter()
        .filter(|edge| matches!(edge.kind, MapEdgeKind::Suggested))
        .cloned()
        .collect())
}

/// The Tidewater work where the harbour and Nora share two scenes of an unpublished part.
fn harbour_and_nora() -> Result<(tempfile::TempDir, Engine), Box<dyn Error>> {
    let (space, engine) = tidewater(HARBOUR_SCENES, "Nada.\n")?;
    fs::write(
        space.path().join(WORK).join(PART_1),
        format!("{DRAFT}{HARBOUR_SCENES}"),
    )?;
    Ok((space, engine))
}

#[test]
fn links_6_two_scenes_that_coincide_suggest_a_dashed_line() -> Test {
    let (_space, engine) = harbour_and_nora()?;
    let found = suggested_between(&engine, HARBOUR, NORA)?;
    assert_eq!(found.len(), 1, "the harbour and Nora share two scenes");
    assert_eq!(found[0].count, Some(2));
    assert!(
        suggested_between(&engine, HARBOUR, IRIS)?.is_empty(),
        "Iris is never there"
    );
    let detail = engine.map_edge(WORK, HARBOUR, NORA)?;
    assert_eq!(detail.scenes, Some(2));
    assert!(
        detail
            .origins
            .iter()
            .any(|origin| origin.kind == EdgeOriginKind::Suggestion)
    );
    Ok(())
}

#[test]
fn links_6_dismissing_a_suggestion_writes_one_list_and_the_line_goes() -> Test {
    let (space, engine) = harbour_and_nora()?;
    let work = space.path().join(WORK);
    let before = read(&work, HARBOUR);
    engine.dismiss_suggestion(WORK, HARBOUR, NORA)?;
    assert_eq!(
        read(&work, HARBOUR),
        before.replace(
            "x-vivarium-location: Al pie de la colina\n",
            "x-vivarium-location: Al pie de la colina\nx-vivarium-dismissed-links: [\"/roots/characters/nora-vance.md\"]\n"
        )
    );
    assert!(suggested_between(&engine, HARBOUR, NORA)?.is_empty());
    Ok(())
}

#[test]
fn links_7_a_linked_pair_and_one_scene_are_not_suggested() -> Test {
    let (space, engine) = tidewater(HARBOUR_SCENES, "Nada.\n")?;
    let work = space.path().join(WORK);
    fs::write(work.join(PART_1), format!("{DRAFT}{HARBOUR_SCENES}"))?;
    assert_eq!(suggested_between(&engine, HARBOUR, NORA)?.len(), 1);
    engine.add_link(WORK, HARBOUR, NORA, "la visita")?;
    assert!(
        suggested_between(&engine, HARBOUR, NORA)?.is_empty(),
        "accepting it draws the real line instead"
    );
    fs::write(
        work.join(PART_1),
        format!("{DRAFT}El puerto dormía. Nora Vance miraba.\n\n* * *\n\nEl puerto estaba solo.\n"),
    )?;
    assert!(suggested_between(&engine, NOTE, NORA)?.is_empty());
    let (_space, engine) = tidewater(
        "El puerto dormía. Nora Vance miraba.\n\n* * *\n\nEl puerto estaba solo.\n",
        "Nada.\n",
    )?;
    assert!(
        suggested_between(&engine, HARBOUR, NORA)?.is_empty(),
        "one scene is below the threshold of two"
    );
    Ok(())
}

const NORA_AND_IRIS: &str = "Nora Vance abrió la puerta. Iris Calloway entró.\n\n* * *\n\nNora Vance y Iris Calloway cruzaron el patio.\n";

fn nora_and_iris() -> Result<(tempfile::TempDir, Engine), Box<dyn Error>> {
    let (space, engine) = tidewater(NORA_AND_IRIS, "Nada.\n")?;
    fs::write(
        space.path().join(WORK).join(PART_1),
        format!("{DRAFT}{NORA_AND_IRIS}"),
    )?;
    Ok((space, engine))
}

#[test]
fn links_8_what_the_author_says_about_a_scene_beats_the_names_and_the_counts_follow() -> Test {
    let (space, engine) = nora_and_iris()?;
    assert_eq!(engine.relation_scenes(WORK, RELATION)?.scenes, 2);
    engine.set_scene_presence(WORK, PART_1, 1, IRIS, Some(false))?;
    let report = engine.relation_scenes(WORK, RELATION)?;
    assert_eq!(report.scenes, 1, "the second scene no longer counts");
    let scenes = &report.parts[0].scenes;
    assert_eq!(
        scenes.len(),
        2,
        "it stays on the list, so she can take it back"
    );
    assert!(scenes[1].set_aside);
    let said = scenes[1]
        .reasons
        .iter()
        .find(|reason| reason.member == IRIS)
        .map(|reason| reason.said);
    assert_eq!(said, Some(Some(false)));
    let text = read(&space.path().join(WORK), PART_1);
    assert!(text.contains("present-not: Iris Calloway\n-->"), "{text}");
    assert!(
        text.contains("Nora Vance y Iris Calloway cruzaron el patio."),
        "the prose is untouched"
    );
    Ok(())
}

#[test]
fn links_8_taking_the_word_back_or_confirming_leaves_the_scene_counted() -> Test {
    let (space, engine) = nora_and_iris()?;
    engine.set_scene_presence(WORK, PART_1, 1, IRIS, Some(false))?;
    engine.set_scene_presence(WORK, PART_1, 1, IRIS, None)?;
    assert_eq!(engine.relation_scenes(WORK, RELATION)?.scenes, 2);
    engine.set_scene_presence(WORK, PART_1, 1, IRIS, Some(true))?;
    assert!(read(&space.path().join(WORK), PART_1).contains("present-yes: Iris Calloway"));
    assert_eq!(engine.relation_scenes(WORK, RELATION)?.scenes, 2);
    Ok(())
}

#[test]
fn links_9_a_scene_the_names_do_not_show_counts_once_the_author_confirms_it() -> Test {
    let (space, engine) = tidewater(
        "Nora Vance abrió la puerta.\n\n* * *\n\nNora Vance calló.\n",
        "Nada.\n",
    )?;
    let work = space.path().join(WORK);
    fs::write(
        work.join(PART_1),
        format!("{DRAFT}Nora Vance abrió la puerta.\n\n* * *\n\nNora Vance calló.\n"),
    )?;
    fs::write(work.join(PART_2), format!("{DRAFT}Nada.\n"))?;
    assert_eq!(engine.relation_scenes(WORK, RELATION)?.scenes, 0);
    engine.set_scene_presence(WORK, PART_1, 0, IRIS, Some(true))?;
    assert_eq!(engine.relation_scenes(WORK, RELATION)?.scenes, 1);
    assert!(matches!(
        engine.set_scene_presence(WORK, PART_1, 9, IRIS, Some(true)),
        Err(EngineError::Invalid(_))
    ));
    assert!(matches!(
        engine.set_scene_presence(WORK, PART_1, 0, HARBOUR_ROOT_MISSING, Some(true)),
        Err(EngineError::NotFound(_))
    ));
    assert!(
        engine
            .set_scene_presence(WORK, "../x.md", 0, IRIS, Some(true))
            .is_err()
    );
    Ok(())
}

const HARBOUR_ROOT_MISSING: &str = "roots/characters/nobody.md";

#[test]
fn links_10_a_relationship_end_changes_and_a_pair_that_has_one_is_refused() -> Test {
    let (space, engine) = tidewater("Nada.\n", "Nada.\n")?;
    let work = space.path().join(WORK);
    fs::write(
        work.join("roots/characters/theo.md"),
        "---\ntype: Character\ntitle: Theo\nstatus: draft\nx-vivarium-alias: []\n---\n\nTheo cerró el cuaderno.\n",
    )?;
    let before = fs::read_to_string(work.join(RELATION))?;
    engine.change_relation_end(WORK, RELATION, IRIS, "roots/characters/theo.md")?;
    let after = fs::read_to_string(work.join(RELATION))?;
    assert_eq!(
        after,
        before.replace(
            "../characters/iris-calloway.md",
            "\"../characters/theo.md\""
        )
    );
    assert!(
        engine
            .change_relation_end(WORK, RELATION, NORA, NORA)
            .is_err()
    );
    assert!(
        engine
            .change_relation_end(WORK, RELATION, IRIS, HARBOUR)
            .is_err(),
        "a place cannot be a member"
    );
    Ok(())
}

#[test]
fn links_11_words_with_quotes_and_colons_come_back_as_they_were_written() -> Test {
    let (_space, engine) = tidewater("Nada.\n", "Nada.\n")?;
    let words = "dice: \"hola\" # no es un comentario";
    engine.add_link(WORK, HARBOUR, NORA, words)?;
    let edges = map_edges(&engine)?;
    let found = edge_between(&edges, HARBOUR, NORA);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].label.as_deref(), Some(words));
    let link = LinkAt {
        owner: HARBOUR,
        to: NORA,
        label: words,
    };
    engine.remove_link(WORK, &link)?;
    assert!(edge_between(&map_edges(&engine)?, HARBOUR, NORA).is_empty());
    Ok(())
}

#[test]
fn links_9_only_a_part_of_the_work_takes_what_the_author_says_about_a_scene() -> Test {
    let (space, engine) = tidewater("Nora Vance abrió la puerta.\n", "Nada.\n")?;
    let work = space.path().join(WORK);
    let root_file = read(&work, NORA);
    for not_a_part in [NORA, "roots/../branches/x.md", "/branches/x.md", "../x.md"] {
        let refused = engine.set_scene_presence(WORK, not_a_part, 0, IRIS, Some(true));
        assert!(refused.is_err(), "{not_a_part}");
    }
    assert_eq!(read(&work, NORA), root_file);
    Ok(())
}

const BLOCK_LINKS: &str =
    "x-vivarium-links:\n  - to: \"/roots/characters/nora-vance.md\"\n    label: \"vive aquí\"\n";

/// The harbour as the bring-in writes it: its links as a YAML block list.
fn harbour_with_block_links() -> Result<(tempfile::TempDir, Engine, String), Box<dyn Error>> {
    let (space, engine) = tidewater("Nada.\n", "Nada.\n")?;
    let work = space.path().join(WORK);
    let source = read(&work, HARBOUR).replace("colina\n", &format!("colina\n{BLOCK_LINKS}"));
    fs::write(work.join(HARBOUR), &source)?;
    Ok((space, engine, source))
}

#[test]
fn links_12_the_map_reads_a_block_list_and_a_flow_list_alike() -> Test {
    let (_space, engine, _) = harbour_with_block_links()?;
    let found = map_edges(&engine)?;
    let line = edge_between(&found, HARBOUR, NORA);
    assert_eq!(line.len(), 1);
    assert!(matches!(line[0].kind, MapEdgeKind::Labelled));
    assert_eq!(line[0].label.as_deref(), Some("vive aquí"));
    Ok(())
}

#[test]
fn links_12_a_block_list_grows_in_block_form_and_the_rest_stays_byte_for_byte() -> Test {
    let (space, engine, source) = harbour_with_block_links()?;
    engine.add_link(WORK, HARBOUR, IRIS, "la visita")?;
    let added = read(&space.path().join(WORK), HARBOUR);
    let wanted = format!(
        "{BLOCK_LINKS}  - to: \"/roots/characters/iris-calloway.md\"\n    label: \"la visita\"\n"
    );
    assert_eq!(added, source.replace(BLOCK_LINKS, &wanted));
    Ok(())
}

#[test]
fn links_12_a_block_list_changes_its_words_and_loses_a_link_in_block_form() -> Test {
    let (space, engine, source) = harbour_with_block_links()?;
    let link = LinkAt {
        owner: HARBOUR,
        to: NORA,
        label: "vive aquí",
    };
    engine.change_link(WORK, &link, None, Some("trabaja aquí"))?;
    let work = space.path().join(WORK);
    assert_eq!(
        read(&work, HARBOUR),
        source.replace("vive aquí", "trabaja aquí")
    );
    let link = LinkAt {
        owner: HARBOUR,
        to: NORA,
        label: "trabaja aquí",
    };
    engine.remove_link(WORK, &link)?;
    assert_eq!(
        read(&work, HARBOUR),
        source.replace(BLOCK_LINKS, ""),
        "the only link takes its key with it"
    );
    Ok(())
}

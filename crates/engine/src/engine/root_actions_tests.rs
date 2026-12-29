//! The actions on a root, driven through the engine over the Tidewater fixture.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc;

use super::{Engine, lock};
use crate::{EngineError, MapEdgeKind, RootFault};

type Test = Result<(), Box<dyn Error>>;

const WORK: &str = "tidewater";
const NORA: &str = "roots/characters/nora-vance.md";
const IRIS: &str = "roots/characters/iris-calloway.md";
const THEO: &str = "roots/characters/theo.md";
const HARBOUR: &str = "roots/places/harbour.md";
const LETTERS: &str = "roots/secrets/letters.md";
const NORA_IRIS: &str = "roots/relationships/nora-iris.md";

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures")
}

fn copy(from: &Path, to: &Path) -> Test {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

/// A space with the work "tidewater": its branches, its roots and one more character, Theo.
fn tidewater() -> Result<(tempfile::TempDir, Engine, PathBuf), Box<dyn Error>> {
    let space = tempfile::tempdir()?;
    copy(&fixtures().join("tidewater-space"), space.path())?;
    let work = space.path().join(WORK);
    copy(&fixtures().join("roots"), &work.join("roots"))?;
    fs::write(
        work.join(THEO),
        "---\ntype: Character\ntitle: Theo\nstatus: draft\nx-vivarium-alias: []\n---\n\nTheo cerró el cuaderno.\n",
    )?;
    let (events, _inbox) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-11T10:00:00Z".to_owned())?;
    engine.open_space(space.path());
    engine.open_work(WORK)?;
    engine.serve_work(WORK);
    Ok((space, engine, work))
}

fn text(work: &Path, id: &str) -> Result<String, Box<dyn Error>> {
    Ok(fs::read_to_string(work.join(id))?)
}

fn revision(engine: &Engine, id: &str) -> Result<String, Box<dyn Error>> {
    Ok(engine.open_root(WORK, id)?.revision)
}

// A new root is born in the new format (E134).
#[test]
fn relations_1_a_pair_and_a_label_make_a_relationship_root_the_map_draws() -> Test {
    let (_space, engine, work) = tidewater()?;
    let made = engine.create_relation(WORK, NORA, THEO, "aliados", "2026-12-11")?;
    assert!(!made.existing);
    assert_eq!(
        made.view.summary.id,
        "roots/relationships/nora-vance-y-theo.md"
    );
    assert_eq!(
        text(&work, &made.view.summary.id)?,
        "---\ntype: \"Relationship\"\ntitle: \"Nora Vance y Theo\"\nx-vivarium-alias: []\nstatus: draft\ngenerated: { by: \"human:author\", at: \"2026-12-11\" }\nx-vivarium-label:\n  - value: aliados\nsources: []\nx-vivarium-properties:\n  - name: Entre\n    holds: root\n    values:\n      - value:\n          - ../characters/nora-vance.md\n          - ../characters/theo.md\n---\n\n"
    );
    let map = engine.work_map(WORK, None, None)?;
    let edge = map
        .edges
        .iter()
        .find(|edge| edge.label.as_deref() == Some("aliados"))
        .ok_or("the map shows no line labelled aliados")?;
    assert_eq!((edge.from.as_str(), edge.to.as_str()), (NORA, THEO));
    assert!(matches!(edge.kind, MapEdgeKind::Draft));
    Ok(())
}

#[test]
fn relations_1_the_title_takes_e_before_a_name_that_starts_with_i() -> Test {
    let (_space, engine, _work) = tidewater()?;
    let made = engine.create_relation(WORK, THEO, IRIS, "", "2026-12-11")?;
    assert_eq!(made.view.summary.name, "Theo e Iris Calloway");
    Ok(())
}

#[test]
fn relations_1_a_root_is_not_related_to_itself_and_only_members_are_related() -> Test {
    let (_space, engine, work) = tidewater()?;
    let before = fs::read_dir(work.join("roots/relationships"))?.count();
    assert!(matches!(
        engine.create_relation(WORK, NORA, NORA, "yo", "2026-12-11"),
        Err(EngineError::Invalid(_))
    ));
    assert!(matches!(
        engine.create_relation(WORK, NORA, HARBOUR, "vive", "2026-12-11"),
        Err(EngineError::Invalid(_))
    ));
    assert_eq!(
        fs::read_dir(work.join("roots/relationships"))?.count(),
        before
    );
    Ok(())
}

#[test]
fn relations_1_a_pair_has_one_relationship_in_either_order() -> Test {
    let (_space, engine, work) = tidewater()?;
    let before = fs::read(work.join(NORA_IRIS))?;
    for (a, b) in [(NORA, IRIS), (IRIS, NORA)] {
        let found = engine.create_relation(WORK, a, b, "otra", "2026-12-11")?;
        assert!(found.existing);
        assert_eq!(found.view.summary.id, NORA_IRIS);
    }
    assert_eq!(fs::read_dir(work.join("roots/relationships"))?.count(), 1);
    assert_eq!(fs::read(work.join(NORA_IRIS))?, before);
    Ok(())
}

#[test]
fn deprecate_1_an_obsolete_root_stays_on_disk_and_leaves_the_map_and_comes_back_identical() -> Test
{
    let (_space, engine, work) = tidewater()?;
    let original = text(&work, THEO)?;
    let base = revision(&engine, THEO)?;
    let view = engine.deprecate_root(WORK, THEO, &base, None)?;
    assert_eq!(view.status.as_deref(), Some("deprecated"));
    assert!(view.summary.deprecated);
    assert_eq!(
        text(&work, THEO)?,
        original
            .replace("status: draft", "status: deprecated")
            .replace(
                "x-vivarium-alias: []",
                "x-vivarium-alias: []\nx-vivarium-previous-status: draft"
            )
    );
    let back = engine.reactivate_root(WORK, THEO, &view.revision)?;
    assert_eq!(back.status.as_deref(), Some("draft"));
    assert_eq!(text(&work, THEO)?, original);
    Ok(())
}

#[test]
fn deprecate_1_an_obsolete_root_leaves_the_map_but_stays_listed() -> Test {
    let (_space, engine, _work) = tidewater()?;
    let base = revision(&engine, THEO)?;
    engine.deprecate_root(WORK, THEO, &base, None)?;
    let map = engine.work_map(WORK, None, None)?;
    assert!(map.nodes.iter().all(|node| node.root.id != THEO));
    let listed = engine.list_roots(WORK)?;
    assert!(
        listed
            .roots
            .iter()
            .any(|root| root.id == THEO && root.deprecated)
    );
    Ok(())
}

#[test]
fn deprecate_2_an_obsolete_root_is_not_a_mention() -> Test {
    let (_space, engine, _work) = tidewater()?;
    let before = engine.root_mentions(WORK, NORA, None)?;
    assert!(!before.rows.is_empty());
    let base = revision(&engine, NORA)?;
    engine.deprecate_root(WORK, NORA, &base, None)?;
    let after = engine.root_mentions(WORK, NORA, None)?;
    assert!(after.rows.is_empty());
    Ok(())
}

#[test]
fn deprecate_3_a_replacement_is_written_as_superseded_by_and_the_old_root_opens_as_it() -> Test {
    let (_space, engine, work) = tidewater()?;
    let base = revision(&engine, THEO)?;
    engine.deprecate_root(WORK, THEO, &base, Some(NORA))?;
    assert!(text(&work, THEO)?.contains("superseded_by: \"/roots/characters/nora-vance.md\""));
    assert_eq!(engine.open_root(WORK, THEO)?.summary.id, NORA);
    Ok(())
}

#[test]
fn deprecate_4_a_stale_revision_is_a_conflict_and_writes_nothing() -> Test {
    let (_space, engine, work) = tidewater()?;
    let original = text(&work, THEO)?;
    assert!(matches!(
        engine.deprecate_root(WORK, THEO, "stale", None),
        Err(EngineError::ExternalEditConflict)
    ));
    assert_eq!(text(&work, THEO)?, original);
    Ok(())
}

#[test]
fn malformed_1_a_root_without_a_type_is_listed_and_takes_the_type_chosen_keeping_every_other_byte()
-> Test {
    let (_space, engine, work) = tidewater()?;
    let id = "roots/characters/la-madre-de-theo.md";
    let source = "---\r\ntitle: La madre de Theo # nota\r\nx-vivarium-alias: []\r\n---\r\n\r\nSe fue antes del invierno.\r\n";
    fs::write(work.join(id), source)?;
    let listed = engine.list_roots(WORK)?;
    assert!(
        listed
            .roots
            .iter()
            .any(|root| root.id == id && root.malformed)
    );
    let view = engine.open_root(WORK, id)?;
    assert_eq!(view.fault, Some(RootFault::MissingType));
    let fixed = engine.set_root_type(WORK, id, &view.revision, "Character")?;
    assert!(!fixed.summary.malformed);
    assert_eq!(fixed.summary.type_id, "Character");
    assert_eq!(
        text(&work, id)?,
        source.replace(
            "x-vivarium-alias: []\r\n",
            "x-vivarium-alias: []\r\ntype: \"Character\"\r\n"
        )
    );
    Ok(())
}

#[test]
fn malformed_2_an_unreadable_header_is_not_fixed_from_here() -> Test {
    let (_space, engine, work) = tidewater()?;
    let view = engine.open_root(WORK, "roots/objects/unreadable.md")?;
    assert_eq!(view.fault, Some(RootFault::Unreadable));
    let before = text(&work, "roots/objects/unreadable.md")?;
    assert!(
        engine
            .set_root_type(
                WORK,
                "roots/objects/unreadable.md",
                &view.revision,
                "Object"
            )
            .is_err()
    );
    assert_eq!(text(&work, "roots/objects/unreadable.md")?, before);
    assert!(
        engine
            .set_root_type(WORK, THEO, &revision(&engine, THEO)?, "Object")
            .is_err()
    );
    Ok(())
}

#[test]
fn history_1_the_card_says_when_the_author_confirmed_it_and_a_hand_edit_does_not() -> Test {
    let (_space, engine, work) = tidewater()?;
    assert_eq!(engine.open_root(WORK, THEO)?.verified_at, None);
    let source = text(&work, THEO)?.replace(
        "x-vivarium-alias: []",
        "x-vivarium-alias: []\nverified: { by: \"human:author\", at: \"2026-11-21\" }",
    );
    fs::write(work.join(THEO), source)?;
    assert_eq!(
        engine.open_root(WORK, THEO)?.verified_at.as_deref(),
        Some("2026-11-21")
    );
    let other = text(&work, NORA)?;
    assert_eq!(engine.open_root(WORK, NORA)?.verified_at, None);
    assert!(!other.contains("verified"));
    Ok(())
}

#[test]
fn knowledge_1_a_character_knows_each_chapter_from_the_one_the_secret_says() -> Test {
    let (_space, engine, work) = tidewater()?;
    let before = work.join("branches/ep3-harvest-festival/ch-04-antes");
    fs::create_dir_all(&before)?;
    fs::write(
        before.join("branch.md"),
        "---\ntype: Branch\nx-vivarium-level: chapter\ntitle: Antes\nstatus: stable\nx-vivarium-order: 4\n---\n\nUn día sin cartas.\n",
    )?;
    fs::write(
        before.join("part-1.md"),
        "---\ntype: Branch\nx-vivarium-level: part\ntitle: Antes\nstatus: stable\nx-vivarium-order: 1\n---\n\nNada que contar.\n",
    )?;
    let rows = engine.root_knowledge(WORK, NORA)?;
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].label, "4 · Antes");
    assert!(rows[0].knows.is_empty());
    assert_eq!(
        rows[0]
            .unaware
            .iter()
            .map(|fact| fact.name.as_str())
            .collect::<Vec<_>>(),
        ["Las cartas"]
    );
    assert_eq!(rows[1].label, "Capítulo 5");
    assert_eq!(rows[1].parent_label.as_deref(), Some("Episodio 3"));
    assert_eq!(
        rows[1]
            .knows
            .iter()
            .map(|fact| fact.name.as_str())
            .collect::<Vec<_>>(),
        ["Las cartas"]
    );
    assert!(!rows[1].knows[0].draft);
    Ok(())
}

#[test]
fn knowledge_2_a_secret_lists_who_knows_it_and_who_does_not() -> Test {
    let (_space, engine, _work) = tidewater()?;
    let rows = engine.root_knowledge(WORK, LETTERS)?;
    let last = rows.last().ok_or("no chapter")?;
    assert!(last.declares);
    assert_eq!(
        last.knows
            .iter()
            .map(|fact| fact.root_id.as_str())
            .collect::<Vec<_>>(),
        [NORA]
    );
    assert_eq!(
        last.unaware
            .iter()
            .map(|fact| fact.root_id.as_str())
            .collect::<Vec<_>>(),
        [IRIS]
    );
    Ok(())
}

#[test]
fn picker_1_each_scope_says_its_parent_whether_it_holds_a_draft_and_whether_anything_is_mentioned()
-> Test {
    let (_space, engine, work) = tidewater()?;
    let empty = work.join("branches/ep3-harvest-festival/ch-06-vacio");
    fs::create_dir_all(&empty)?;
    fs::write(
        empty.join("branch.md"),
        "---\ntype: Branch\nx-vivarium-level: chapter\ntitle: Vacío\nstatus: draft\nx-vivarium-order: 6\n---\n",
    )?;
    let map = engine.work_map(WORK, None, None)?;
    let five = map
        .groups
        .iter()
        .find(|group| group.label == "Capítulo 5")
        .ok_or_else(|| {
            format!(
                "no chapter 5: {:?}",
                map.groups
                    .iter()
                    .map(|g| g.label.clone())
                    .collect::<Vec<_>>()
            )
        })?;
    assert_eq!(five.parent_label.as_deref(), Some("Episodio 3"));
    assert!(five.draft);
    assert!(five.has_mentions);
    let six = map
        .groups
        .iter()
        .find(|group| group.label == "6 · Vacío")
        .ok_or("no chapter 6")?;
    assert!(!six.has_mentions);
    // The same list whichever scope the map shows.
    let scoped = engine.work_map(WORK, Some(&five.id), None)?;
    assert_eq!(
        scoped
            .groups
            .iter()
            .map(|group| group.has_mentions)
            .collect::<Vec<_>>(),
        map.groups
            .iter()
            .map(|group| group.has_mentions)
            .collect::<Vec<_>>()
    );
    Ok(())
}

const PART_1: &str = "branches/ep3-harvest-festival/ch-05-iris/part-1.md";
const PART_2: &str = "branches/ep3-harvest-festival/ch-05-iris/part-2.md";
const CONVERSATION: &str = "d1f6c02f-46a9-4c55-834c-ea4ba68c6090";

fn turn(branch: &str, label: &str, proposals: serde_json::Value) -> serde_json::Value {
    serde_json::json!({
        "id": branch, "branch": {"id": branch, "label": label}, "quote": null, "question": "¿Y Nora?",
        "model": null, "reading": [], "answer": "Sí.", "stage": "done", "resetAt": null,
        "proposals": proposals, "branchProposals": []
    })
}

fn suggestion(id: &str, target: &str, status: &str) -> serde_json::Value {
    serde_json::json!({
        "id": id, "target": target, "label": "Nora Vance · Papel", "quote": "Vigila el puerto",
        "replacement": "Custodia el puerto", "rationale": "Lo dice el capítulo.", "status": status,
        "revision": "x", "field": "x-vivarium-role", "pending": null
    })
}

#[test]
fn pending_1_a_root_lists_what_the_ai_proposed_for_it_and_nobody_decided() -> Test {
    use crate::ai::chat::Conversation;
    use crate::roots::proposals::Record;
    use crate::{
        ai::close::Change,
        store::{Directory, Store},
    };

    let (_space, engine, work) = tidewater()?;
    let conversation: Conversation = serde_json::from_value(serde_json::json!({
        "version": 1, "id": CONVERSATION, "title": "Nora", "updatedAt": "2026-12-11T10:00:00Z",
        "turns": [
            turn(PART_1, "Parte (I)", serde_json::json!([
                suggestion("a", NORA, "open"), suggestion("b", NORA, "rejected"), suggestion("c", IRIS, "open")
            ])),
            turn(PART_2, "Parte (II)", serde_json::json!([suggestion("d", NORA, "open")])),
        ]
    }))?;
    let directory = Directory::open(&work)?;
    let mut store = Store::default();
    crate::ai::chat::file(&directory, CONVERSATION)?
        .save(&mut store, &conversation)
        .map_err(|error| format!("{error:?}"))?;
    let mut close = Record::read(&directory, PART_1)?;
    close.propose(
        &mut store,
        &directory,
        Change {
            path: NORA.to_owned(),
            quote: "Nora guardó la llave.".to_owned(),
            replacement: "Nora guardó la llave del faro.".to_owned(),
            note: None,
        },
        engine.default_root_types(),
    )?;
    let found = engine.root_proposals(WORK, NORA)?;
    let chat: Vec<_> = found
        .chat
        .iter()
        .map(|item| (item.proposal.id.as_str(), item.draft))
        .collect();
    assert_eq!(chat, [("a", false), ("d", true)]);
    assert_eq!(found.chat[0].conversation_id, CONVERSATION);
    assert_eq!(found.chat[0].part.as_deref(), Some(PART_1));
    assert_eq!(found.chat[0].by, "La IA");
    assert_eq!(found.close.len(), 1);
    assert_eq!(found.close[0].branch_id, PART_1);
    assert!(!found.close[0].draft);
    assert!(engine.root_proposals(WORK, THEO)?.chat.is_empty());
    Ok(())
}

/// A conversation written before is in UTC and one written since in her own time: the newest is the one of the latest moment.
#[test]
fn conversations_come_newest_first_whatever_the_offset_their_moment_is_written_in() -> Test {
    use crate::ai::chat::Conversation;
    use crate::store::{Directory, Store};

    let (_space, engine, work) = tidewater()?;
    let directory = Directory::open(&work)?;
    let mut store = Store::default();
    let written = [
        ("a", "2026-12-12T00:10:00+01:00"),
        ("b", "2026-12-11T23:30:00Z"),
        ("c", "2026-12-11T18:20:00-05:00"),
    ];
    for (letter, at) in written {
        let id = format!("{letter}{}", &CONVERSATION[1..]);
        let conversation: Conversation = serde_json::from_value(serde_json::json!({
            "version": 1, "id": id, "title": letter, "updatedAt": at, "turns": []
        }))?;
        crate::ai::chat::file(&directory, &id)?
            .save(&mut store, &conversation)
            .map_err(|error| format!("{error:?}"))?;
    }
    let titles: Vec<_> = engine
        .conversations(WORK)?
        .into_iter()
        .map(|conversation| conversation.title)
        .collect();
    assert_eq!(titles, ["b", "c", "a"]);
    Ok(())
}

/// The AI fill of a root is a run like the others: it does not start while another one is active.
#[test]
fn fill_1_the_fill_of_a_root_is_refused_while_another_run_is_active() -> Test {
    let (_space, engine, _work) = tidewater()?;
    lock(&engine.server)
        .filling
        .store(true, std::sync::atomic::Ordering::SeqCst);
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let refused = runtime.block_on(engine.fill_root(WORK, "Character", "Nora"));
    assert!(
        matches!(&refused, Err(EngineError::Invalid(message)) if message.contains("another editorial run")),
        "{refused:?}"
    );
    Ok(())
}

/// Keeps a conversation whose turn holds the accepted proposal "a" and the pre-image of its acceptance.
fn accepted_in_a_chat(work: &Path) -> Result<String, Box<dyn Error>> {
    use crate::ai::chat::Conversation;
    use crate::store::{Directory, Store};

    let conversation: Conversation = serde_json::from_value(serde_json::json!({
        "version": 1, "id": CONVERSATION, "title": "Nora", "updatedAt": "2026-12-11T10:00:00Z",
        "turns": [turn(PART_1, "Parte (I)", serde_json::json!([suggestion("a", NORA, "accepted")]))]
    }))?;
    let directory = Directory::open(work)?;
    let mut store = Store::default();
    crate::ai::chat::file(&directory, CONVERSATION)?
        .save(&mut store, &conversation)
        .map_err(|error| format!("{error:?}"))?;
    let written = text(work, NORA)?;
    let after = crate::store::hash(written.as_bytes());
    crate::roots::undo::keep(&mut store, &directory, "a", NORA, "viejo\n", &after)?;
    Ok(written)
}

/// An undo whose proposal cannot open again leaves the file as the acceptance wrote it.
#[test]
fn undo_1_a_proposal_that_cannot_reopen_leaves_the_file_alone_and_the_undo_still_possible() -> Test
{
    use crate::ai::chat::UndoScope;

    let (_space, engine, work) = tidewater()?;
    let written = accepted_in_a_chat(&work)?;
    let scope = |id: &str| UndoScope::Chat {
        conversation_id: id.to_owned(),
    };
    assert!(engine.undo_proposal(WORK, scope("other"), "a").is_err());
    assert_eq!(text(&work, NORA)?, written, "the file was not reverted");
    engine.undo_proposal(WORK, scope(CONVERSATION), "a")?;
    assert_eq!(text(&work, NORA)?, "viejo\n");
    Ok(())
}

/// canvas-features-edges: a root the author creates with what the AI proposed in the form is stamped verified; one saved by hand is not.
#[test]
fn a_root_created_with_the_ai_proposal_is_stamped_verified_and_one_saved_by_hand_is_not() -> Test {
    let (_space, engine, work) = tidewater()?;
    let hand = engine.create_root(WORK, "Place", "Faro", "2026-12-11", None)?;
    let edits = |confirm| crate::RootEdits {
        dropped: None,
        blocks: None,
        fields: Vec::new(),
        records: Vec::new(),
        aliases: Vec::new(),
        confirm: Some(confirm),
    };
    engine.save_root(WORK, &hand.summary.id, &hand.revision, edits(false))?;
    assert!(!text(&work, &hand.summary.id)?.contains("verified:"));
    let proposed = engine.create_root(WORK, "Place", "Muelle", "2026-12-11", None)?;
    let saved = engine.save_root(WORK, &proposed.summary.id, &proposed.revision, edits(true))?;
    let source = text(&work, &proposed.summary.id)?;
    assert!(
        source.contains("verified: { by: \"human:author\", at: \"2026-12-11\" }"),
        "{source}"
    );
    assert_eq!(saved.revision, crate::store::hash(source.as_bytes()));
    Ok(())
}

/// Her words and the stamp are one write: what cannot be stamped is saved all the same, and never told as a save that failed.
#[test]
fn a_proposal_whose_root_cannot_be_stamped_is_saved_without_the_stamp() -> Test {
    let (_space, engine, work) = tidewater()?;
    let made = engine.create_root(WORK, "Place", "Muelle", "2026-12-11", None)?;
    let path = work.join(&made.summary.id);
    let odd = text(&work, &made.summary.id)?.replacen(
        "status: draft",
        "status: draft\nverified: \"sí\"",
        1,
    );
    std::fs::write(&path, &odd)?;
    let opened = engine.open_root(WORK, &made.summary.id)?;
    let edits = crate::RootEdits {
        dropped: None,
        blocks: None,
        fields: vec![crate::RootFieldEdit {
            key: "x-vivarium-location".to_owned(),
            value: "Junto al faro".to_owned(),
        }],
        records: Vec::new(),
        aliases: Vec::new(),
        confirm: Some(true),
    };
    let saved = engine.save_root(WORK, &made.summary.id, &opened.revision, edits)?;
    let source = text(&work, &made.summary.id)?;
    // E134: what she writes saves itself, and saving turns the old field into its property.
    assert!(source.contains("  - name: Dónde está\n"), "{source}");
    assert!(source.contains("value: Junto al faro\n"), "{source}");
    assert!(!source.contains("x-vivarium-location"), "{source}");
    assert!(source.contains("verified: \"sí\""), "{source}");
    assert_eq!(saved.revision, crate::store::hash(source.as_bytes()));
    Ok(())
}

/// canvas-features-edges: «Arreglar» on a broken link points the root's links at the root the author picks, through the store, and
/// first says exactly what it would write.
#[test]
fn repairing_a_broken_link_shows_the_exact_text_and_then_rewrites_only_that() -> Test {
    let (_space, engine, work) = tidewater()?;
    let id = "roots/secrets/dos.md";
    let source = "---\ntype: Secret\ntitle: Dos\nx-vivarium-known-by:\n  - who: ../characters/Vieja%20Nora.md\n    since: ../../branches/ep3-harvest-festival/ch-05-iris/part-1.md\nx-vivarium-unknown-by: [../characters/iris-calloway.md]\n---\n\nLo sabe [la vieja](../characters/Vieja%20Nora.md#fin) y nadie más.\n";
    fs::write(work.join(id), source)?;
    let before = text(&work, id)?;
    let shown = engine.repair_link(WORK, id, "../characters/Vieja%20Nora.md", NORA, false)?;
    let pairs: Vec<_> = shown
        .iter()
        .map(|change| (change.before.as_str(), change.after.as_str()))
        .collect();
    assert_eq!(
        pairs,
        [
            (
                "../characters/Vieja%20Nora.md#fin",
                "../characters/nora-vance.md#fin"
            ),
            (
                "../characters/Vieja%20Nora.md",
                "../characters/nora-vance.md"
            ),
        ]
    );
    assert_eq!(text(&work, id)?, before, "showing writes nothing");
    engine.repair_link(WORK, id, "../characters/Vieja%20Nora.md", NORA, true)?;
    assert_eq!(
        text(&work, id)?,
        source
            .replace(
                "who: ../characters/Vieja%20Nora.md",
                "who: \"../characters/nora-vance.md\""
            )
            .replace("Vieja%20Nora.md", "nora-vance.md")
    );
    assert!(
        engine
            .repair_link(WORK, id, "../characters/Vieja%20Nora.md", NORA, true)
            .is_err(),
        "nothing is left to repair"
    );
    assert!(
        engine
            .repair_link(WORK, id, "x.md", "roots/nowhere.md", false)
            .is_err()
    );
    Ok(())
}

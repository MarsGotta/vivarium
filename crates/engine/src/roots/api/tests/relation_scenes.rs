//! Where a relationship happens: the scenes that name both of its members, driven through the engine
//! over the Tidewater fixture (Nora e Iris, between Nora Vance and Iris Calloway).

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc;

use crate::engine::Engine;
use crate::story::index::{RelationScenes, TogetherWhy};

pub(crate) type Test = Result<(), Box<dyn Error>>;

pub(crate) const WORK: &str = "tidewater";
pub(crate) const RELATION: &str = "roots/relationships/nora-iris.md";
pub(crate) const NORA: &str = "roots/characters/nora-vance.md";
pub(crate) const PART_1: &str = "branches/ep3-harvest-festival/ch-05-iris/part-1.md";
pub(crate) const PART_2: &str = "branches/ep3-harvest-festival/ch-05-iris/part-2.md";
pub(crate) const FRONT: &str = "---\ntype: Branch\nx-vivarium-level: part\ntitle: La verja\nstatus: stable\nx-vivarium-order: 1\n---\n\n";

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

/// The Tidewater work with the prose of its two parts replaced by the given bodies.
pub(crate) fn tidewater(
    first: &str,
    second: &str,
) -> Result<(tempfile::TempDir, Engine), Box<dyn Error>> {
    let space = tempfile::tempdir()?;
    copy(&fixtures().join("tidewater-space"), space.path())?;
    let work = space.path().join(WORK);
    copy(&fixtures().join("roots"), &work.join("roots"))?;
    fs::write(work.join(PART_1), format!("{FRONT}{first}"))?;
    fs::write(work.join(PART_2), format!("{FRONT}{second}"))?;
    let (events, _inbox) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-11T10:00:00Z".to_owned())?;
    engine.open_space(space.path());
    engine.open_work(WORK)?;
    engine.serve_work(WORK);
    Ok((space, engine))
}

#[test]
fn together_1_a_scene_counts_when_both_members_are_named_in_it_by_name_or_alias() -> Test {
    // Part 1 is one scene: «Iris» (the alias of nobody) is not a name, «La vigía» and «Nora» are.
    let (_space, engine) = tidewater(
        "La vigía bajó al muelle y Nora la esperaba.\n",
        "Solo Iris Calloway miró el mar.\n\n* * *\n\nNora Vance volvió con la radio.\n\n* * *\n\nNora callaba. Iris Calloway también.\n",
    )?;
    let report = engine.relation_scenes(WORK, RELATION)?;
    let found: Vec<(String, Vec<u32>)> = report
        .parts
        .iter()
        .map(|part| {
            (
                part.branch_id.clone(),
                part.scenes.iter().map(|scene| scene.number).collect(),
            )
        })
        .collect();
    assert_eq!(
        found,
        vec![(PART_1.to_owned(), vec![1]), (PART_2.to_owned(), vec![3]),]
    );
    assert_eq!(report.scenes, 2);
    assert_eq!(report.groups, 1);
    assert_eq!(report.members.len(), 2);
    Ok(())
}

#[test]
fn together_names_a_scene_by_its_heading_or_its_first_words_and_says_who_narrates() -> Test {
    let (space, engine) = tidewater(
        "Nora Vance abrió la puerta e Iris Calloway entró. Hacía frío.\n",
        "Solo Iris Calloway miró el mar.\n\n* * *\n\n## La radio\n\nNora Vance volvió con la radio y Iris Calloway la miró.\n",
    )?;
    let chapter = space
        .path()
        .join(WORK)
        .join(PART_2)
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_default()
        .join("branch.md");
    let source = fs::read_to_string(&chapter)?;
    fs::write(
        &chapter,
        source.replacen(
            "\n---\n",
            "\nx-vivarium-point-of-view: \"/roots/characters/nora-vance.md\"\n---\n",
            1,
        ),
    )?;
    let report = engine.relation_scenes(WORK, RELATION)?;
    let first = &report.parts[0].scenes[0];
    assert_eq!(
        first.title.as_deref(),
        Some("Nora Vance abrió la puerta e Iris Calloway entró")
    );
    let second = &report.parts[1].scenes[1];
    assert_eq!(
        second.title.as_deref(),
        Some("La radio"),
        "a heading names its scene"
    );
    assert_eq!(second.narrator.as_deref(), Some("Nora Vance"));
    Ok(())
}

#[test]
fn together_2_a_part_without_scene_breaks_is_one_scene_and_a_missing_member_is_nothing() -> Test {
    let (_space, engine) = tidewater(
        "Nora Vance abrió la puerta.\n\nIris Calloway entró.\n",
        "Nora Vance contó las barcas.\n\n* * *\n\nIris Calloway dormía.\n",
    )?;
    let report = engine.relation_scenes(WORK, RELATION)?;
    assert_eq!(
        report.parts.len(),
        1,
        "only the part where one scene has both"
    );
    assert_eq!(report.parts[0].scenes[0].number, 1);
    assert_eq!(
        report.parts[0].scenes[0].row.branch_id,
        report.parts[0].branch_id
    );
    Ok(())
}

#[test]
fn together_3_a_pronoun_is_not_a_name_and_a_root_that_is_no_relationship_happens_nowhere() -> Test {
    let (_space, engine) = tidewater("Nora Vance abrió. Ella sabía que llegaba.\n", "Nada.\n")?;
    assert!(engine.relation_scenes(WORK, RELATION)?.parts.is_empty());
    let character = engine.relation_scenes(WORK, NORA)?;
    assert!(character.parts.is_empty() && character.members.is_empty());
    Ok(())
}

#[test]
fn together_4_the_relationship_appears_in_the_metrics_where_it_happens_and_not_only_where_it_is_named()
-> Test {
    let (_space, engine) = tidewater(
        "Nora Vance e Iris Calloway miraban la bahía.\n",
        "Nada de ellas.\n",
    )?;
    let metrics = engine.work_metrics(WORK, None)?;
    let json = serde_json::to_value(&metrics)?;
    let row = json["roots"]
        .as_array()
        .and_then(|rows| rows.iter().find(|row| row["id"] == RELATION))
        .ok_or("the relationship's row")?;
    assert_eq!(
        row["count"], 1,
        "one scene together, though «Nora e Iris» is never written"
    );
    assert!(
        row["presence"]
            .as_array()
            .is_some_and(|p| p.iter().any(|v| v != "absent"))
    );
    Ok(())
}

const CHAPTER: &str = "branches/ep3-harvest-festival/ch-05-iris/branch.md";
const NORA_ROOT: &str = "roots/characters/nora-vance.md";

fn reasons(report: &RelationScenes, member: &str) -> Vec<TogetherWhy> {
    report.parts[0].scenes[0]
        .reasons
        .iter()
        .find(|reason| reason.member == member)
        .map(|reason| reason.why.clone())
        .unwrap_or_default()
}

#[test]
fn together_5_the_point_of_view_is_present_in_every_scene_of_its_chapter_and_a_part_can_override_it()
-> Test {
    let (space, engine) = tidewater(
        "Iris Calloway dejó el farol junto a la verja.\n",
        "Solo Iris Calloway miró el mar.\n",
    )?;
    let work = space.path().join(WORK);
    assert!(engine.relation_scenes(WORK, RELATION)?.parts.is_empty());
    // The chapter's point of view is Nora: she is in each of its parts, with the reason «narra».
    let opened = engine.open_branch(WORK, CHAPTER)?;
    let receipt =
        engine.set_branch_point_of_view(WORK, CHAPTER, Some(NORA_ROOT), &opened.revision)?;
    assert_eq!(
        receipt.own.as_deref(),
        Some("/roots/characters/nora-vance.md")
    );
    assert!(
        fs::read_to_string(work.join(CHAPTER))?
            .contains("x-vivarium-point-of-view: \"/roots/characters/nora-vance.md\"")
    );
    let part = engine.branch_point_of_view(WORK, PART_1)?;
    assert_eq!(part.own, None);
    let tells = part.tells.ok_or("the part takes its chapter's")?;
    assert!(tells.inherited && tells.name == "Nora Vance", "{tells:?}");
    let report = engine.relation_scenes(WORK, RELATION)?;
    assert_eq!(report.parts.len(), 2);
    assert_eq!(reasons(&report, NORA_ROOT), vec![TogetherWhy::Narrates]);
    assert_eq!(
        reasons(&report, "roots/characters/iris-calloway.md"),
        vec![TogetherWhy::Named]
    );
    Ok(())
}

#[test]
fn together_5b_only_a_character_can_tell_and_a_part_can_tell_itself() -> Test {
    let (_space, engine) = tidewater(
        "Iris Calloway dejó el farol junto a la verja.\n",
        "Solo Iris Calloway miró el mar.\n",
    )?;
    let opened = engine.open_branch(WORK, CHAPTER)?;
    let receipt =
        engine.set_branch_point_of_view(WORK, CHAPTER, Some(NORA_ROOT), &opened.revision)?;
    let relation = Some("roots/relationships/nora-iris.md");
    assert!(
        engine
            .set_branch_point_of_view(WORK, CHAPTER, relation, &receipt.revision)
            .is_err(),
        "a relationship cannot tell a part"
    );
    // The part tells itself: Iris, so Nora is no longer the narrator of it.
    let opened = engine.open_branch(WORK, PART_1)?;
    let iris = Some("roots/characters/iris-calloway.md");
    engine.set_branch_point_of_view(WORK, PART_1, iris, &opened.revision)?;
    let report = engine.relation_scenes(WORK, RELATION)?;
    assert_eq!(report.parts.len(), 1, "part 1 is no longer Nora's");
    assert_eq!(report.parts[0].branch_id, PART_2);
    Ok(())
}

#[test]
fn together_6_a_scene_that_lists_who_is_present_is_the_only_word_and_dialogue_marks_who_talks()
-> Test {
    let (_space, engine) = tidewater(
        "—Ven —dijo Nora Vance a Iris Calloway.\n",
        "<!-- scene: aaa111\npresent: Nora\n-->\n\nNora Vance miró a Iris Calloway.\n",
    )?;
    let report = engine.relation_scenes(WORK, RELATION)?;
    assert_eq!(
        report.parts.len(),
        1,
        "part 2 lists only Nora, so Iris is not there"
    );
    let scene = &report.parts[0].scenes[0];
    assert!(scene.talk, "Nora speaks to Iris");
    assert!(reasons(&report, NORA_ROOT).contains(&TogetherWhy::Speaks));
    assert!(
        reasons(&report, "roots/characters/iris-calloway.md").contains(&TogetherWhy::Addressed)
    );
    Ok(())
}

/// The count of the relationship's row in the metrics, after the map has read the work too.
fn together_count(engine: &Engine) -> Result<u64, Box<dyn Error>> {
    engine.work_map(WORK, None, None)?;
    let metrics = serde_json::to_value(engine.work_metrics(WORK, None)?)?;
    metrics["roots"]
        .as_array()
        .and_then(|rows| rows.iter().find(|row| row["id"] == RELATION))
        .and_then(|row| row["count"].as_u64())
        .ok_or_else(|| "the relationship's row".into())
}

fn distinct_readings(space: &Path) -> Result<i64, Box<dyn Error>> {
    let db = rusqlite::Connection::open(space.join(WORK).join(".vivarium/index.sqlite"))?;
    Ok(db.query_row(
        "SELECT count(DISTINCT substr(fingerprint, 1, instr(fingerprint, ':') - 1)) FROM appearance_cache",
        [],
        |row| row.get(0),
    )?)
}

fn rewrite_part_2(space: &Path, text: &str) -> Test {
    fs::write(space.join(WORK).join(PART_2), format!("{FRONT}{text}"))?;
    Ok(())
}

#[test]
fn cache_1_the_map_the_metrics_and_the_relation_page_read_a_part_once() -> Test {
    let (space, engine) = tidewater("Nora Vance e Iris Calloway miraban la bahía.\n", "Nada.\n")?;
    assert_eq!(together_count(&engine)?, 1);
    engine.relation_scenes(WORK, RELATION)?;
    assert_eq!(
        distinct_readings(space.path())?,
        1,
        "the map, the metrics and the page do not take turns rewriting the cache"
    );
    Ok(())
}

#[test]
fn cache_2_a_part_changed_outside_the_app_is_read_again() -> Test {
    let (space, engine) = tidewater("Nora Vance e Iris Calloway miraban la bahía.\n", "Nada.\n")?;
    assert_eq!(together_count(&engine)?, 1);
    rewrite_part_2(
        space.path(),
        "Nora Vance e Iris Calloway volvieron.\n\n* * *\n\nNora Vance e Iris Calloway se despidieron.\n",
    )?;
    assert_eq!(together_count(&engine)?, 3);
    assert_eq!(engine.relation_scenes(WORK, RELATION)?.scenes, 3);
    rewrite_part_2(space.path(), "Nada de ellas.\n")?;
    assert_eq!(together_count(&engine)?, 1);
    Ok(())
}

#[test]
fn together_7_a_scene_that_also_writes_the_relationship_name_is_one_appearance_not_two() -> Test {
    // Part 1 writes «Nora e Iris» in the one scene both members are in: that scene counts once. Part 2
    // has a scene with both members and no mention of the relationship: one more.
    let (_space, engine) = tidewater(
        "Nora Vance e Iris Calloway, Nora e Iris, miraban la bahía.\n",
        "Nora Vance saludó a Iris Calloway.\n",
    )?;
    let metrics = serde_json::to_value(engine.work_metrics(WORK, None)?)?;
    let row = metrics["roots"]
        .as_array()
        .and_then(|rows| rows.iter().find(|row| row["id"] == RELATION))
        .ok_or("the relationship's row")?;
    let report = engine.relation_scenes(WORK, RELATION)?;
    assert_eq!(report.scenes, 2, "the page lists both scenes");
    assert_eq!(
        row["count"], 2,
        "and the table counts the same two, not three"
    );
    Ok(())
}

#[test]
fn together_8_two_relationships_between_the_same_two_people_count_each_shared_scene_once() -> Test {
    // A second relationship joins Nora and Iris. Two scenes name them both: the metrics say the pair shares two scenes,
    // each relationship's own page says two, and the pair is not told as four.
    let (space, engine) = tidewater(
        "Nora Vance e Iris Calloway miraban la bahía.\n",
        "Nora Vance saludó a Iris Calloway.\n",
    )?;
    fs::write(
        space
            .path()
            .join(WORK)
            .join("roots/relationships/nora-iris-rivales.md"),
        "---\ntype: Relationship\ntitle: Rivales\nx-vivarium-between:\n  - ../characters/nora-vance.md\n  - ../characters/iris-calloway.md\n---\n\nSe disputan el faro.\n",
    )?;
    engine.open_work(WORK)?;
    engine.serve_work(WORK);
    assert_eq!(engine.relation_scenes(WORK, RELATION)?.scenes, 2);
    let metrics = serde_json::to_value(engine.work_metrics(WORK, None)?)?;
    let pair = metrics["pairs"]
        .as_array()
        .and_then(|pairs| pairs.first())
        .ok_or_else(|| format!("the pair of Nora and Iris: {}", metrics["pairs"]))?;
    assert_eq!(pair["count"], 2, "{pair}");
    Ok(())
}

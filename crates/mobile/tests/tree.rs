//! The settings of a tree, approving a text and publishing a whole work, asked of the bridge: the engine does what it does for the
//! desktop. The tree is an invented bread guide in Libre.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use vivarium_mobile::{MobileError, PartView, Reviewed, SaveOutcome, Space, pin_clock};

type Tested = Result<(), Box<dyn std::error::Error>>;

const WORK: &str = "pan-de-casa";
const NAME: &str = "Pan de casa";

struct Opened {
    dir: tempfile::TempDir,
    out: tempfile::TempDir,
    space: Space,
}

impl Opened {
    fn file(&self, relative: &str) -> Result<String, std::io::Error> {
        fs::read_to_string(self.dir.path().join(WORK).join(relative))
    }

    fn tree(&self) -> Result<Value, Box<dyn std::error::Error>> {
        Ok(serde_json::from_str(&self.space.work_tree(WORK.into())?)?)
    }

    /// The id of each branch of the level, in the order of the tree.
    fn branches(&self, level: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        Ok(self.tree()?["nodes"]
            .as_array()
            .ok_or("no nodes")?
            .iter()
            .filter(|node| node["level"]["noun"] == level)
            .filter_map(|node| node["id"].as_str().map(str::to_owned))
            .collect())
    }

    fn write(&self, part: &str, text: &str) -> Tested {
        let path = self.dir.path().join(WORK).join(part);
        let front = fs::read_to_string(&path)?;
        let end = front.rfind("---\n").ok_or("no front matter")? + 4;
        fs::write(path, format!("{}\n{text}", &front[..end]))?;
        Ok(())
    }
}

fn level(singular: &str, plural: &str) -> Value {
    json!({ "id": "", "singular": singular, "plural": plural, "gender": "masculine", "numbered": true })
}

fn done(reviewed: Reviewed) -> Result<Value, Box<dyn std::error::Error>> {
    match reviewed {
        Reviewed::Done { json } => Ok(serde_json::from_str(&json)?),
        other => Err(format!("{other:?}").into()),
    }
}

/// A Libre tree divided in blocks and topics, with one block of two topics, started on the phone.
fn opened() -> Result<Opened, Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    fs::write(
        dir.path().join("vivarium.yml"),
        "vivarium: 1\nkind: author-space\n",
    )?;
    let space = Space::open(dir.path().to_string_lossy().into_owned())?;
    let options: Value = serde_json::from_str(&space.new_tree_options()?)?;
    let draft = json!({
        "id": options["newDraftId"], "turns": [], "authored": [], "roots": [],
        "zeed": { "premise": "Hacer pan en casa sin prisa.", "centralProblem": "", "intention": "" },
        "details": {
            "name": NAME, "kitId": "free", "form": "together",
            "levels": [level("Bloque", "Bloques"), level("Tema", "Temas")],
        },
    });
    space.create_tree(draft.to_string())?;
    let opened = Opened {
        dir,
        out: tempfile::tempdir()?,
        space,
    };
    with_two_topics(&opened)?;
    Ok(opened)
}

/// Gives the block the tree starts with a second topic.
fn with_two_topics(opened: &Opened) -> Tested {
    let block = added(opened, None, "n1")?["id"].clone();
    let first = added(opened, block.as_str(), "n2")?;
    if opened.branches("tema")?.len() < 2 {
        added(opened, first["parent"].as_str(), "n2")?;
    }
    assert_eq!(opened.branches("tema")?.len(), 2, "{}", opened.tree()?);
    Ok(())
}

fn added(
    opened: &Opened,
    parent: Option<&str>,
    level: &str,
) -> Result<Value, Box<dyn std::error::Error>> {
    let parent = parent.map(str::to_owned);
    let branch = opened
        .space
        .add_branch(WORK.into(), parent, Some(level.into()))?;
    Ok(serde_json::from_str(&branch)?)
}

/// The id of the tree's first level.
fn top_level(opened: &Opened) -> Result<String, Box<dyn std::error::Error>> {
    let species: Value = serde_json::from_str(&opened.space.species(WORK.into())?)?;
    Ok(species["levels"][0]["id"]
        .as_str()
        .ok_or("no id")?
        .to_owned())
}

#[test]
fn e149_a_libre_tree_started_on_the_phone_keeps_its_levels() -> Tested {
    let opened = opened()?;
    let species: Value = serde_json::from_str(&opened.space.species(WORK.into())?)?;
    assert_eq!(species["id"], "free");
    assert_eq!(species["levels"][0]["plural"], "Bloques");
    assert_eq!(species["levels"][1]["plural"], "Temas");
    assert_eq!(species["outlineName"], "Índice");
    assert_eq!(species["released"], "together");
    assert_eq!(opened.tree()?["installments"], false);
    Ok(())
}

/// How many blocks and how many topics the tree holds.
fn counted(opened: &Opened) -> Result<(usize, usize), Box<dyn std::error::Error>> {
    Ok((
        opened.branches("bloque")?.len(),
        opened.branches("tema")?.len(),
    ))
}

#[test]
fn e153_a_level_is_taken_away_with_its_names_in_a_note_and_taken_back() -> Tested {
    let opened = opened()?;
    let block = top_level(&opened)?;
    let before = (counted(&opened)?, opened.file("species.md")?);
    done(
        opened
            .space
            .remove_level(WORK.into(), block, "Nombres de los bloques".into()),
    )?;
    assert_eq!(counted(&opened)?, (0, (before.0).1));
    done(opened.space.undo_level(WORK.into()))?;
    assert_eq!((counted(&opened)?, opened.file("species.md")?), before);
    Ok(())
}

/// The path of each topic, as what waits on the phone for a text is kept.
fn topics(opened: &Opened) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let ids = opened.branches("tema")?;
    Ok(ids.iter().map(|id| format!("{WORK}/{id}")).collect())
}

/// Runs `change` and checks that the moves the phone is told of lead from where each topic was to where it is, one move after
/// another. Returns how many times something had been told to look before it.
fn told_where(
    opened: &Opened,
    change: impl FnOnce() -> Result<Reviewed, MobileError>,
) -> Result<u64, Box<dyn std::error::Error>> {
    opened.space.take_moved()?;
    let (seen, was) = (opened.space.arrivals(), topics(opened)?);
    done(change()?)?;
    let moved: Vec<(String, String)> = serde_json::from_str(&opened.space.take_moved()?)?;
    let followed = |path: &String| {
        moved.iter().fold(
            path.clone(),
            |path, (from, to)| {
                if path == *from { to.clone() } else { path }
            },
        )
    };
    let is = topics(opened)?;
    assert_ne!(was, is);
    assert_eq!(was.iter().map(followed).collect::<Vec<_>>(), is);
    Ok(seen)
}

/// What waits on the phone for a text is kept by its path: a change of levels moves the files, so the phone is told where to.
#[test]
fn e153_the_phone_is_told_where_a_change_of_levels_took_each_text() -> Tested {
    let opened = opened()?;
    let block = top_level(&opened)?;
    let take = |id: String| Ok(opened.space.remove_level(WORK.into(), id, "Nombres".into()));

    let seen = told_where(&opened, || take(block))?;
    assert_ne!(
        opened.space.arrivals(),
        seen,
        "the screens are not told to look"
    );
    told_where(&opened, || Ok(opened.space.undo_level(WORK.into())))?;

    let block = top_level(&opened)?;
    told_where(&opened, || take(block))?;
    let over = level("Parte", "Partes").to_string();
    told_where(&opened, || opened.space.add_level(WORK.into(), over))?;
    Ok(())
}

/// Where the engine holds the part of the writing screen, which saves what she types there from then on.
fn held_at(opened: &Opened, view: &PartView) -> Result<String, Box<dyn std::error::Error>> {
    let place: Value = serde_json::from_str(&opened.space.open_place().ok_or("none open")?)?;
    let part = place["part"].as_str().ok_or("no part")?.to_owned();
    let (blocks, revision) = (view.blocks_json.clone(), view.revision.clone());
    let saved = opened
        .space
        .save_part(WORK.into(), part.clone(), blocks, revision, false, None)?;
    assert!(matches!(saved, SaveOutcome::Saved { .. }), "{saved:?}");
    Ok(part)
}

/// The second topic, opened on the writing screen, which stays mounted while she changes the tree and asks the engine where its
/// part went.
fn writing(opened: &Opened) -> Result<(String, PartView), Box<dyn std::error::Error>> {
    let topic = opened.branches("tema")?.remove(1);
    let view = opened.space.open_part(WORK.into(), topic.clone())?;
    Ok((topic, view))
}

#[test]
fn the_part_on_the_writing_screen_goes_where_a_change_of_levels_takes_it() -> Tested {
    let opened = opened()?;
    let block = top_level(&opened)?;
    let (topic, view) = writing(&opened)?;

    done(
        opened
            .space
            .remove_level(WORK.into(), block, "Nombres".into()),
    )?;
    let moved = held_at(&opened, &view)?;
    assert_ne!(moved, topic);
    assert_eq!(moved, opened.branches("tema")?.remove(1));
    done(opened.space.undo_level(WORK.into()))?;
    assert_eq!(held_at(&opened, &view)?, topic);
    Ok(())
}

#[test]
fn the_part_on_the_writing_screen_goes_into_the_folder_a_branch_added_inside_it_makes() -> Tested {
    let opened = opened()?;
    let (topic, view) = writing(&opened)?;
    added(&opened, Some(&topic), "n2")?;
    let folder = held_at(&opened, &view)?;
    assert!(folder.ends_with("/branch.md"), "{folder}");
    Ok(())
}

#[test]
fn e152_another_species_keeps_the_levels_and_the_words_written() -> Tested {
    let opened = opened()?;
    let topic = opened.branches("tema")?.remove(0);
    opened.write(&topic, "La masa reposa una noche.\n")?;
    let view = done(opened.space.set_species(
        WORK.into(),
        json!({ "species": "long-form-narrative" }).to_string(),
    )?)?;
    assert_eq!(view["id"], "long-form-narrative");
    assert_eq!(view["levels"][1]["singular"], "Tema");
    assert!(opened.file(&topic)?.contains("La masa reposa una noche."));
    Ok(())
}

#[test]
fn e153_a_level_with_something_published_stays_and_nothing_is_written() -> Tested {
    let opened = opened()?;
    let block = top_level(&opened)?;
    let topic = opened.branches("tema")?.remove(0);
    let path = opened.dir.path().join(WORK).join(&topic);
    let text = fs::read_to_string(&path)?.replacen("---\n", "---\nstatus: stable\n", 1);
    fs::write(&path, &text)?;
    let before = opened.file("species.md")?;
    let refused = opened
        .space
        .remove_level(WORK.into(), block, "Nombres".into());
    assert!(matches!(refused, Reviewed::Failed { .. }), "{refused:?}");
    assert_eq!(opened.file("species.md")?, before);
    assert_eq!(fs::read_to_string(&path)?, text);
    Ok(())
}

#[test]
fn e154_approving_writes_the_day_in_a_work_that_comes_out_together() -> Tested {
    let opened = opened()?;
    let topic = opened.branches("tema")?.remove(0);
    opened.write(&topic, "La masa reposa una noche.\n")?;
    let moves = json!([{ "branchId": topic, "change": { "kind": "approve" } }]);
    let undoable = done(
        opened
            .space
            .change_deliveries(WORK.into(), moves.to_string())?,
    )?;
    assert!(opened.file(&topic)?.contains("x-vivarium-approved: "));
    done(opened.space.take_back(
        WORK.into(),
        undoable["undo"].as_str().ok_or("no token")?.into(),
    ))?;
    assert!(!opened.file(&topic)?.contains("x-vivarium-approved"));
    Ok(())
}

/// Two topics written and approved, one of them with a block she keeps for herself.
fn two_approved(opened: &Opened) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let topics = opened.branches("tema")?;
    opened.write(&topics[0], "La masa reposa una noche.\n")?;
    opened.write(
        &topics[1],
        "<!-- vivarium: only-me -->\nPreguntar al molinero.\n\nEl horno se calienta antes.\n",
    )?;
    for topic in &topics {
        let moves = json!([{ "branchId": topic, "change": { "kind": "approve" } }]);
        let changed = opened
            .space
            .change_deliveries(WORK.into(), moves.to_string())?;
        done(changed)?;
    }
    Ok(topics)
}

#[test]
fn e157_an_approved_topic_is_unlocked_by_asking_and_the_unlock_is_written_down() -> Tested {
    let opened = opened()?;
    let topic = two_approved(&opened)?.remove(0);
    assert!(opened.space.open_part(WORK.into(), topic.clone())?.locked);
    done(opened.space.unlock_part(WORK.into(), topic.clone()))?;
    assert!(!opened.space.open_part(WORK.into(), topic)?.locked);
    Ok(())
}

/// Saves what is approved into the folder outside her space, and reads the HTML back.
async fn saved_book(opened: &Opened, all: bool) -> Result<String, Box<dyn std::error::Error>> {
    let choice = json!({ "all": all, "front": true, "index": true, "tables": true });
    let folder = opened.out.path().to_string_lossy().into_owned();
    let receipt = opened
        .space
        .save_book(WORK.into(), choice.to_string(), Some(folder))
        .await?;
    let receipt: Value = serde_json::from_str(&receipt)?;
    assert_eq!(receipt["files"].as_array().map(Vec::len), Some(2));
    Ok(fs::read_to_string(saved(opened.out.path(), "html")?)?)
}

#[tokio::test]
async fn e156_the_approved_work_is_saved_without_what_is_hers() -> Tested {
    let opened = opened()?;
    two_approved(&opened)?;
    let summary: Value = serde_json::from_str(&opened.space.book_summary(WORK.into()).await?)?;
    assert_eq!(
        [&summary["done"], &summary["total"], &summary["onlyMe"]],
        [&json!(2), &json!(2), &json!(1)]
    );
    let text = saved_book(&opened, false).await?;
    assert!(text.contains("El horno se calienta antes."));
    assert!(!text.contains("molinero"));
    Ok(())
}

#[tokio::test]
async fn e157_the_published_work_says_what_changed() -> Tested {
    let opened = opened()?;
    let topics = two_approved(&opened)?;
    saved_book(&opened, false).await?;
    pin_clock(Some(1_772_539_200), 0); // 3 March 2026
    let marked = opened.space.mark_book_published(WORK.into());
    pin_clock(None, 0);
    done(marked)?;
    let record = opened.file(".vivarium/publication.json")?;
    assert!(record.contains("2026-03-03"));
    opened.write(&topics[0], "La masa reposa dos noches.\n")?;
    let changes: Value = serde_json::from_str(&opened.space.book_changes(WORK.into()).await?)?;
    assert_eq!(changes.as_array().map(Vec::len), Some(1));
    Ok(())
}

#[tokio::test]
async fn e115_the_scene_change_is_kept_and_her_tasks_stay() -> Tested {
    let opened = opened()?;
    let topics = opened.branches("tema")?;
    let written = "La masa reposa.\n\n***\n\nEl horno espera.\n\n- [ ] Comprar sal\n";
    opened.write(&topics[0], written)?;
    let text = saved_book(&opened, true).await?;
    assert!(text.contains(">***</p>") && !text.contains("<hr"), "{text}");
    assert!(!text.contains("Comprar sal"));
    Ok(())
}

#[tokio::test]
async fn e156_a_folder_inside_the_work_is_refused() -> Tested {
    let opened = opened()?;
    let inside = opened.dir.path().join(WORK).to_string_lossy().into_owned();
    let choice = json!({ "all": true, "front": true, "index": true, "tables": true });
    let refused = opened
        .space
        .save_book(WORK.into(), choice.to_string(), Some(inside))
        .await;
    assert!(format!("{refused:?}").contains("inside"), "{refused:?}");
    Ok(())
}

fn saved(folder: &Path, extension: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.extension().is_some_and(|found| found == extension) {
            return Ok(path);
        }
    }
    Err("no file".into())
}

/// The words of a PDF as they are drawn, in order.
fn drawn_in(pdf: &[u8]) -> String {
    let text = String::from_utf8_lossy(pdf);
    let shown = text.lines().filter_map(|line| {
        let from = line.find('(')?;
        let to = line.rfind(") Tj")?;
        line.get(from + 1..to)
    });
    shown.collect::<Vec<_>>().join(" ")
}

/// Saves the approved work into the folder outside her space; the names of what failed.
async fn saved_failures(opened: &Opened) -> Result<Value, Box<dyn std::error::Error>> {
    let choice = json!({ "all": false, "front": true, "index": true, "tables": true });
    let folder = opened.out.path().to_string_lossy().into_owned();
    let receipt = opened
        .space
        .save_book(WORK.into(), choice.to_string(), Some(folder))
        .await?;
    let receipt: Value = serde_json::from_str(&receipt)?;
    Ok(receipt["failed"].clone())
}

/// A named author, two approved texts with a private block among them, and one more still in draft.
fn a_work_to_print(opened: &Opened) -> Tested {
    let marker = opened.dir.path().join("vivarium.yml");
    fs::write(&marker, "vivarium: 1\nkind: author-space\nname: Nora\n")?;
    two_approved(opened)?;
    let block = opened.branches("bloque")?.remove(0);
    let draft = added(opened, Some(&block), "n2")?;
    let draft = draft["id"].as_str().ok_or("no id")?.to_owned();
    opened.write(&draft, "Borrador sin aprobar.\n")?;
    Ok(())
}

#[tokio::test]
async fn e156_the_pdf_holds_title_authorship_index_and_only_what_is_approved() -> Tested {
    let opened = opened()?;
    a_work_to_print(&opened)?;
    assert_eq!(saved_failures(&opened).await?, json!([]));
    let pdf = fs::read(saved(opened.out.path(), "pdf")?)?;
    assert!(pdf.starts_with(b"%PDF-"));
    let text = drawn_in(&pdf);
    for held in [
        "Pan de casa",
        "Nora",
        "\\315ndice",
        "La masa reposa una noche.",
        "El horno se calienta antes.",
    ] {
        assert!(text.contains(held), "{held} · {text}");
    }
    for kept in ["molinero", "sin aprobar"] {
        assert!(!text.contains(kept), "{kept} · {text}");
    }
    Ok(())
}

#[tokio::test]
async fn e156_a_pdf_that_cannot_be_written_is_named_and_hers_is_left() -> Tested {
    let opened = opened()?;
    two_approved(&opened)?;
    let hers = opened.out.path().join(format!("{WORK}.pdf"));
    fs::write(&hers, "de Nora")?;
    let failed = saved_failures(&opened).await?;
    assert_eq!(failed[0]["name"], format!("{WORK}.pdf"), "{failed}");
    assert_eq!(fs::read_to_string(&hers)?, "de Nora");
    assert!(saved(opened.out.path(), "html")?.is_file());
    assert_eq!(fs::read_dir(opened.out.path())?.count(), 2);
    Ok(())
}

#[test]
fn e153_a_text_is_moved_among_its_siblings_and_a_published_one_stays() -> Tested {
    let opened = opened()?;
    let topics = opened.branches("tema")?;
    opened.write(&topics[1], "El horno.\n")?;
    let action = json!({ "kind": "before", "target": topics[0] });
    let moved = done(opened.space.move_branch(
        WORK.into(),
        topics[1].clone(),
        action.to_string(),
    )?)?;
    let first = opened.branches("tema")?.remove(0);
    assert_eq!(moved["id"], json!(first));
    assert!(opened.file(&first)?.contains("El horno."));
    Ok(())
}

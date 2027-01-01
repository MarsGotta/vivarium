//! «Buscar en toda la obra» over real folders: the scenarios of P24.

mod material;

use std::error::Error;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::sync::mpsc;

use super::{
    Memory, SearchArea, SearchPlace, SearchRecheck, SearchReport, SearchResult, SearchSpeaker,
    SearchSpot,
};
use crate::base::reads;
use crate::engine::Engine;

type Tested = Result<(), Box<dyn Error>>;

const WORK: &str = "tidewater";
const TALK: &str = "0f9a0000-0000-4000-8000-000000000001";
const PART_1: &str = "branches/ep1/ch-01/part-1.md";
const PART_2: &str = "branches/ep1/ch-01/part-2.md";

struct Space {
    folder: tempfile::TempDir,
    engine: Engine,
}

impl Space {
    /// A space with one work whose parts, roots and documents each test adds.
    fn new() -> Result<Self, Box<dyn Error>> {
        let folder = tempfile::tempdir()?;
        put(
            folder.path(),
            "vivarium.yml",
            "vivarium: 1\nkind: author-space\n",
        )?;
        let work = folder.path().join(WORK);
        put(
            &work,
            "index.md",
            "---\ntitle: Tidewater\nx-vivarium-kit: long-form-narrative\n---\n",
        )?;
        put(
            &work,
            "branches/ep1/branch.md",
            &branch("episode", 1, "La marea"),
        )?;
        put(
            &work,
            "branches/ep1/ch-01/branch.md",
            &branch("chapter", 1, "Nora"),
        )?;
        let (events, _inbox) = mpsc::channel();
        let engine = Engine::start(events, || "2026-12-25T10:00:00+01:00".to_owned())?;
        engine.open_space(folder.path());
        Ok(Self { folder, engine })
    }

    fn work(&self) -> std::path::PathBuf {
        self.folder.path().join(WORK)
    }

    fn put(&self, file: &str, text: &str) -> Tested {
        put(&self.work(), file, text)
    }

    fn part(&self, file: &str, order: u32, body: &str) -> Tested {
        let head = format!(
            "---\ntype: Branch\nx-vivarium-level: part\nstatus: draft\nx-vivarium-order: {order}\n---\n\n"
        );
        self.put(file, &format!("{head}{body}\n"))
    }

    fn search(&self, asked: &str) -> Result<SearchReport, Box<dyn Error>> {
        Ok(self
            .engine
            .search_work(WORK, asked)?
            .ok_or("the search was replaced")?)
    }

    fn results(&self, asked: &str) -> Result<Vec<SearchResult>, Box<dyn Error>> {
        Ok(self.engine.search_page(WORK, asked, None, None, 0)?.results)
    }

    fn texts(&self, asked: &str) -> Result<Vec<String>, Box<dyn Error>> {
        self.search(asked)?;
        Ok(self
            .results(asked)?
            .into_iter()
            .map(|one| one.text)
            .collect())
    }

    /// The first result of a place, to ask about it again.
    fn first(&self, asked: &str, area: SearchArea) -> Result<SearchResult, Box<dyn Error>> {
        self.search(asked)?;
        let page = self.engine.search_page(WORK, asked, Some(area), None, 0)?;
        Ok(page.results.into_iter().next().ok_or("nothing there")?)
    }

    fn again(&self, asked: &str, old: &SearchResult) -> Result<SearchRecheck, Box<dyn Error>> {
        Ok(self.engine.search_recheck(WORK, asked, old)?)
    }
}

fn put(folder: &Path, file: &str, text: &str) -> Tested {
    let path = folder.join(file);
    fs::create_dir_all(path.parent().ok_or("no folder")?)?;
    fs::write(path, text)?;
    Ok(())
}

fn branch(level: &str, number: u32, name: &str) -> String {
    format!(
        "---\ntype: Branch\nx-vivarium-level: {level}\nx-vivarium-order: {number}\nx-vivarium-name: {name}\n---\n"
    )
}

fn root(kind: &str, title: &str, more: &str, body: &str) -> String {
    format!("---\ntype: {kind}\ntitle: {title}\nstatus: stable\n{more}---\n\n{body}\n")
}

fn talk(question: &str, answer: &str) -> String {
    serde_json::json!({
        "version": 1, "id": TALK, "title": "Dudas sobre Theo", "updatedAt": "2026-12-25T09:00:00+01:00",
        "turns": [{
            "id": "t1", "quote": null, "question": question, "model": "claude", "reading": [],
            "answer": answer, "stage": "done", "resetAt": null, "proposals": [], "branchProposals": []
        }]
    })
    .to_string()
}

/// A work that says «barca» once in each place.
fn six_places() -> Result<Space, Box<dyn Error>> {
    let space = Space::new()?;
    space.part(
        PART_1,
        1,
        "Nora calló. La **barca** crujía despacio. —¿Subes? —preguntó Iris.",
    )?;
    space.put(
        "roots/objects/amarre.md",
        &root(
            "Object",
            "Amarre de Nora",
            "",
            "La barca de Lena hace agua.",
        ),
    )?;
    space.put(
        "outline.md",
        "---\ntype: Outline\n---\n\n## 1 (I)\n\nJunto al faro, la barca espera.\n",
    )?;
    space.put(
        "notebook/decisions/barca.md",
        "---\ntype: Decision\ntitle: La barca cambia de dueña\nx-vivarium-date: \"2026-12-13\"\nx-vivarium-decision: La barca cambia de dueña.\n---\n\nAfecta a 1 (I).\n",
    )?;
    space.put(
        "notebook/notes/nombres.md",
        "---\ntype: Note\ntitle: Nombres posibles de la barca\n---\n\nQue no suenen a santo.\n",
    )?;
    space.put(
        &format!(".vivarium/conversations/{TALK}.json"),
        &talk("¿Qué puede callar Theo?", "Que mire la *barca* sin hablar."),
    )?;
    Ok(space)
}

#[test]
fn e89_every_place_is_searched_at_once_with_no_ai() -> Tested {
    let space = six_places()?;

    let report = space.search("barca")?;

    let counts = report.counts;
    assert_eq!(
        (
            counts.total,
            counts.branches,
            counts.roots,
            counts.tree,
            counts.notebook,
            counts.conversations
        ),
        (6, 1, 1, 1, 2, 1)
    );
    let shown: Vec<&str> = report
        .areas
        .iter()
        .flat_map(|area| area.results.iter().map(|one| one.text.as_str()))
        .collect();
    assert_eq!(
        shown,
        [
            "La barca crujía despacio.",
            "La barca de Lena hace agua.",
            "Junto al faro, la barca espera.",
            "La barca cambia de dueña.",
            "Nombres posibles de la barca",
            "Que mire la barca sin hablar.",
        ]
    );
    assert!(report.words.is_empty() && report.unread.is_empty());
    Ok(())
}

#[test]
fn e91_each_result_says_where_it_is_and_what_stands_beside_it() -> Tested {
    let space = six_places()?;
    space.search("barca")?;
    let results = space.results("barca")?;

    let part = &results[0];
    assert!(
        matches!(&part.place, SearchPlace::Branches { branch_id, short, group_label, .. }
        if branch_id == PART_1 && short.ends_with("(I)") && group_label.contains("La marea"))
    );
    assert!(matches!(
        &part.at,
        SearchSpot::Block {
            index: 0,
            offset: 12,
            ..
        }
    ));
    assert_eq!((part.matches[0].start, part.matches[0].end), (3, 8));
    assert_eq!(
        part.before.as_ref().map(|one| one.text.as_str()),
        Some("Nora calló.")
    );
    assert_eq!(
        part.after.as_ref().map(|one| one.text.as_str()),
        Some("—¿Subes? —preguntó Iris.")
    );

    assert_eq!(results[2].section.as_deref(), Some("1 (I)"));
    let note = &results[4];
    assert_eq!(note.at, SearchSpot::Title);
    assert_eq!(
        note.after.as_ref().map(|one| one.text.as_str()),
        Some("Que no suenen a santo.")
    );
    let chat = &results[5];
    assert!(matches!(
        &chat.at,
        SearchSpot::Message {
            speaker: SearchSpeaker::Assistant { .. },
            ..
        }
    ));
    assert_eq!(
        chat.before.as_ref().map(|one| one.text.as_str()),
        Some("¿Qué puede callar Theo?")
    );
    assert_eq!(
        results.iter().map(|one| one.ordinal).collect::<Vec<_>>(),
        [0, 1, 2, 3, 4, 5]
    );
    Ok(())
}

#[test]
fn e88_whole_words_without_accents_and_the_enye_apart() -> Tested {
    let space = Space::new()?;
    space.part(PART_1, 1, "Un pingüino con años en la barca.")?;

    assert_eq!(space.search("PINGUINO")?.counts.total, 1);
    assert_eq!(space.search("anos")?.counts.total, 0);
    assert_eq!(space.search("barcas")?.counts.total, 0);
    assert_eq!(space.search("la barca")?.counts.total, 1);
    assert_eq!(space.search("barca la")?.counts.total, 0);
    assert_eq!(space.search("¿?")?.counts.total, 0);
    Ok(())
}

#[test]
fn a_name_counts_only_when_nothing_else_of_the_root_says_it() -> Tested {
    let space = Space::new()?;
    space.put(
        "roots/objects/nudo.md",
        &root("Object", "El nudo doble", "", "El nudo doble era de Lena."),
    )?;
    space.put(
        "roots/characters/theo.md",
        &root(
            "Character",
            "Theo Vance",
            "x-vivarium-alias: [el farero]\n",
            "Vive solo.",
        ),
    )?;

    assert_eq!(space.texts("nudo doble")?, ["El nudo doble era de Lena."]);
    let farero = space.first("farero", SearchArea::Roots)?;
    assert_eq!(
        (farero.text.as_str(), &farero.at),
        ("el farero", &SearchSpot::Alias)
    );
    assert_eq!(
        farero.after.map(|one| one.text).as_deref(),
        Some("Vive solo.")
    );
    Ok(())
}

#[test]
fn neither_archived_nor_hidden_things_nor_front_matter_are_searched() -> Tested {
    let space = Space::new()?;
    space.part(
        PART_1,
        1,
        "Nada.\n\n<!-- barca -->\n\n```\nbarca\n```\n\n***",
    )?;
    space.put(
        PART_2,
        "---\ntype: Branch\nx-vivarium-level: part\nstatus: deprecated\nx-vivarium-archived: \"2026-12-01\"\n---\n\nLa barca.\n",
    )?;
    space.put(
        "roots/places/.borrador.md",
        &root("Place", "Barca", "", "La barca."),
    )?;
    space.put(
        "roots/places/puerto.md",
        "---\ntype: Place\ntitle: El puerto\nstatus: deprecated\n---\n\nLa barca.\n",
    )?;
    space.put("archive/nota.md", "La barca.\n")?;

    assert_eq!(space.search("barca")?.counts.total, 0);
    assert_eq!(space.search("part")?.counts.total, 0);
    Ok(())
}

#[test]
fn e94_hundreds_fold_by_episode_and_come_fifty_at_a_time() -> Tested {
    let space = Space::new()?;
    space.put("branches/ep2/branch.md", &branch("episode", 2, "El faro"))?;
    space.part(PART_1, 1, &"La ola.\n\n".repeat(60))?;
    space.part("branches/ep2/part-1.md", 1, &"Otra ola.\n\n".repeat(3))?;

    let report = space.search("ola")?;

    let area = &report.areas[0];
    assert_eq!((area.count, area.results.len()), (63, 0));
    let groups: Vec<(&str, u32)> = area
        .groups
        .iter()
        .map(|group| (group.id.as_str(), group.count))
        .collect();
    assert_eq!(
        groups,
        [
            ("branches/ep1/branch.md", 60),
            ("branches/ep2/branch.md", 3)
        ]
    );
    let group = Some("branches/ep1/branch.md");
    let first = space
        .engine
        .search_page(WORK, "ola", Some(SearchArea::Branches), group, 0)?;
    let rest = space
        .engine
        .search_page(WORK, "ola", Some(SearchArea::Branches), group, 50)?;
    assert_eq!(
        (first.total, first.results.len(), rest.results.len()),
        (60, 50, 10)
    );
    assert_eq!(rest.results[0].ordinal, 50);
    Ok(())
}

#[test]
fn e94_hundreds_of_roots_fold_by_type() -> Tested {
    let space = Space::new()?;
    for number in 0..30 {
        for (folder, kind) in [("places", "Place"), ("objects", "Object")] {
            space.put(
                &format!("roots/{folder}/r{number:02}.md"),
                &root(kind, &format!("{kind} {number:02}"), "", "Huele a sal."),
            )?;
        }
    }

    let report = space.search("sal")?;

    let groups: Vec<(&str, u32)> = report.areas[0]
        .groups
        .iter()
        .map(|group| (group.id.as_str(), group.count))
        .collect();
    assert_eq!(groups, [("Object", 30), ("Place", 30)]);
    Ok(())
}

#[test]
fn e95_a_phrase_that_is_nowhere_offers_the_words_that_are() -> Tested {
    let space = Space::new()?;
    space.part(PART_1, 1, "El faro de la isla.\n\nUna red y otra red.")?;

    let report = space.search("faro de la red rota")?;

    let words: Vec<(&str, u32)> = report
        .words
        .iter()
        .map(|one| (one.word.as_str(), one.count))
        .collect();
    assert_eq!(words, [("faro", 1), ("red", 1)]);
    assert!(space.search("bicicleta")?.words.is_empty());
    Ok(())
}

#[test]
fn e96_what_cannot_be_read_is_told_and_the_rest_is_answered() -> Tested {
    let space = Space::new()?;
    space.part(PART_1, 1, "La barca.")?;
    space.part(PART_2, 2, "La barca.")?;
    fs::write(space.work().join("outline.md"), [0xff, 0xfe])?;
    let shut = space.work().join(PART_2);
    fs::set_permissions(&shut, fs::Permissions::from_mode(0o000))?;

    let report = space.search("barca")?;

    assert_eq!(report.counts.total, 1);
    let unread: Vec<(SearchArea, &str)> = report
        .unread
        .iter()
        .map(|one| (one.area, one.id.as_str()))
        .collect();
    assert_eq!(
        unread,
        [
            (SearchArea::Branches, PART_2),
            (SearchArea::Tree, "outline.md")
        ]
    );
    assert!(report.unread[0].parent_label.is_some());
    fs::set_permissions(&shut, fs::Permissions::from_mode(0o644))?;
    assert_eq!(space.search("barca")?.counts.total, 2);
    Ok(())
}

#[test]
fn e97_a_result_that_still_says_it_is_found_again() -> Tested {
    let space = Space::new()?;
    space.part(PART_1, 1, "Iris calla.\n\nNora amarró la barca.")?;
    let old = space.first("barca", SearchArea::Branches)?;
    let asked = |space: &Space| space.again("barca", &old);

    assert!(matches!(asked(&space)?, SearchRecheck::Same { .. }));
    space.part(
        PART_1,
        1,
        "Theo entra.\n\nIris calla.\n\nNora amarró la barca.",
    )?;
    assert!(matches!(asked(&space)?, SearchRecheck::Same { result }
        if matches!(result.at, SearchSpot::Block { index: 2, .. })));
    Ok(())
}

#[test]
fn e97_a_sentence_that_changed_and_still_says_it_is_given_anew() -> Tested {
    let space = Space::new()?;
    space.part(PART_1, 1, "Iris calla.\n\nNora amarró la barca.")?;
    let old = space.first("barca", SearchArea::Branches)?;
    let asked = |space: &Space| space.again("barca", &old);

    space.part(PART_1, 1, "Iris calla.\n\nNora volvió a amarrar la barca.")?;
    assert!(matches!(asked(&space)?, SearchRecheck::Changed { result }
        if result.text == "Nora volvió a amarrar la barca."));
    Ok(())
}

#[test]
fn e97_a_result_that_is_not_there_any_more_says_so() -> Tested {
    let space = Space::new()?;
    space.part(PART_1, 1, "Iris calla.\n\nNora amarró la barca.")?;
    let old = space.first("barca", SearchArea::Branches)?;
    let asked = |space: &Space| space.again("barca", &old);

    space.part(
        PART_1,
        1,
        "Iris calla.\n\nNora soltó la cuerda.\n\nUna barca lejos, en otro muelle.\n\nFin.",
    )?;
    assert!(matches!(
        asked(&space)?,
        SearchRecheck::Changed { .. } | SearchRecheck::NoLongerSays
    ));
    space.part(PART_1, 1, "Iris calla.\n\nNora soltó la cuerda.")?;
    assert!(matches!(asked(&space)?, SearchRecheck::NoLongerSays));
    space.put(
        PART_1,
        "---\ntype: Branch\nx-vivarium-level: part\nstatus: deprecated\n---\n\nNora amarró la barca.\n",
    )?;
    assert!(matches!(asked(&space)?, SearchRecheck::Gone));
    Ok(())
}

#[test]
fn e97_a_message_and_a_field_are_asked_about_again() -> Tested {
    let space = six_places()?;
    let chat = space.first("barca", SearchArea::Conversations)?;
    let note = space.first("barca", SearchArea::Notebook)?;

    fs::remove_file(
        space
            .work()
            .join(format!(".vivarium/conversations/{TALK}.json")),
    )?;

    assert!(matches!(space.again("barca", &chat)?, SearchRecheck::Gone));
    assert!(matches!(
        space.again("barca", &note)?,
        SearchRecheck::Same { .. }
    ));
    Ok(())
}

#[test]
fn a_kept_conversation_is_found_by_what_was_said_and_not_by_who_said_it() -> Tested {
    let space = Space::new()?;
    space.put(
        "notebook/notes/charla.md",
        "---\ntype: Note\nx-vivarium-date: 2026-12-10\nx-vivarium-conversation: abc\n---\n\n**Tú**\n\n¿Y si Theo lo oye?\n\n**Claude**\n\nTendría que callarse.\n\n**Propuesta para Parte (II) · la aceptaste**\n\nTheo cerró la puerta.\n",
    )?;
    for said_by_vivarium in ["tú", "Claude", "propuesta", "aceptaste"] {
        let found = space.search(said_by_vivarium)?.counts.notebook;
        assert_eq!(found, 0, "{said_by_vivarium}");
    }
    let found = space.first("Theo", SearchArea::Notebook)?;
    assert_eq!(found.text, "¿Y si Theo lo oye?");
    // It has no title of its own: its first sentence is one result, and the proposal's text another.
    assert_eq!(space.search("Theo")?.counts.notebook, 2);
    assert!(
        found
            .after
            .is_some_and(|after| after.text == "Tendría que callarse.")
    );
    Ok(())
}

/// A work with a relationship that says a text for each of its two, and a job that changes in the second part.
fn kept_in_properties() -> Result<Space, Box<dyn Error>> {
    let space = Space::new()?;
    space.part(PART_1, 1, "Nada.")?;
    space.part(PART_2, 2, "Nada más.")?;
    space.put(
        "roots/characters/nora.md",
        &root("Character", "Nora Vance", "", "Cose."),
    )?;
    space.put(
        "roots/characters/iris.md",
        &root("Character", "Iris Calloway", "", "Rema."),
    )?;
    space.put(
        "roots/relationships/nora-iris.md",
        &root(
            "Relationship",
            "Las hermanas",
            "x-vivarium-properties:\n  - name: Lo que siente\n    holds: text-per-root\n    values:\n      - { of: ../characters/nora.md, value: le tiene miedo }\n      - { of: ../characters/iris.md, value: la admira en secreto }\n  - name: Oficio\n    holds: text\n    values:\n      - { value: farera }\n      - { value: maestra, since: ../../branches/ep1/ch-01/part-2.md }\n  - name: Quién lo sabe\n    holds: who-knows\n    values:\n      - { who: ../characters/nora.md, value: knows }\n      - { who: ../characters/iris.md, value: not-yet, believes: fue la marea }\nx-vivarium-connections:\n  - with: ../characters/iris.md\n    labels:\n      - value: la vigila desde el dique\n",
            "Sin texto.",
        ),
    )?;
    Ok(space)
}

#[test]
fn every_value_of_a_property_and_every_connection_is_found() -> Tested {
    let space = kept_in_properties()?;
    let field = |asked: &str| -> Result<(String, Option<String>), Box<dyn Error>> {
        let found = space.first(asked, SearchArea::Roots)?;
        match found.at {
            SearchSpot::Field { label, .. } => Ok((found.text, label)),
            other => Err(format!("{asked} is not in a field: {other:?}").into()),
        }
    };
    for (asked, text, label) in [
        (
            "admira",
            "la admira en secreto",
            "Lo que siente · Iris Calloway",
        ),
        ("miedo", "le tiene miedo", "Lo que siente · Nora Vance"),
        ("farera", "farera", "Oficio"),
        ("maestra", "maestra", "Oficio"),
        ("marea", "fue la marea", "Quién lo sabe · Iris Calloway"),
        ("dique", "la vigila desde el dique", "Iris Calloway"),
    ] {
        assert_eq!(
            field(asked)?,
            (text.to_owned(), Some(label.to_owned())),
            "{asked}"
        );
    }
    Ok(())
}

#[test]
fn a_newer_search_makes_the_one_before_it_give_up() {
    let memory = Memory::default();
    let older = memory.begin();
    let newer = memory.begin();
    assert!(older.is_over() && !newer.is_over());
}

#[test]
fn a_changed_file_is_read_again_and_the_index_is_not_needed() -> Tested {
    let space = Space::new()?;
    space.part(PART_1, 1, "La barca.")?;
    assert_eq!(space.search("barca")?.counts.total, 1);
    space.part(PART_1, 1, "La barca. La barca.")?;
    let _ = fs::remove_dir_all(space.work().join(".vivarium"));
    assert_eq!(space.search("barca")?.counts.total, 2);
    Ok(())
}

#[test]
fn e87_the_last_five_searches_stay_on_this_computer() -> Tested {
    let space = Space::new()?;
    let device = tempfile::tempdir()?;
    space.engine.keep_device_files_in(device.path())?;
    for asked in ["uno", "dos", "tres", "cuatro", "cinco", "seis", "  ", "Dos"] {
        space.engine.remember_search(WORK, asked)?;
    }

    let last = space.engine.recent_searches(WORK)?;

    assert_eq!(last, ["Dos", "seis", "cinco", "cuatro", "tres"]);
    assert!(device.path().join("recent-searches.json").is_file());
    assert!(
        !fs::read_dir(space.work())?
            .any(|entry| entry.is_ok_and(|entry| entry.file_name() == "recent-searches.json"))
    );
    assert!(space.engine.keep_device_files_in(&space.work()).is_err());
    space.engine.forget_searches(WORK)?;
    assert!(space.engine.recent_searches(WORK)?.is_empty());
    Ok(())
}

/// The app as a phone starts it: the space and the device's folder side by side in one container.
fn phone(container: &Path) -> Result<Engine, Box<dyn Error>> {
    let (events, _inbox) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-25T10:00:00+01:00".to_owned())?;
    engine.open_space(&container.join("space"));
    engine.keep_device_files_in(&container.join("device"))?;
    Ok(engine)
}

/// iOS moves the app's container when the app is updated.
#[test]
fn e87_the_last_searches_outlive_the_move_of_the_apps_container() -> Tested {
    let home = tempfile::tempdir()?;
    let before = home.path().join("before");
    put(
        &before,
        "space/vivarium.yml",
        "vivarium: 1\nkind: author-space\n",
    )?;
    put(
        &before,
        "space/tidewater/index.md",
        "---\ntitle: Tidewater\nx-vivarium-kit: long-form-narrative\n---\n",
    )?;
    fs::create_dir(before.join("device"))?;
    phone(&before)?.remember_search(WORK, "nora")?;

    let after = home.path().join("after");
    fs::rename(&before, &after)?;

    assert_eq!(phone(&after)?.recent_searches(WORK)?, ["nora"]);
    Ok(())
}

#[test]
fn searching_writes_nothing_in_the_authors_folder() -> Tested {
    let space = six_places()?;
    let before = listed(space.folder.path())?;
    let old = space.first("barca", SearchArea::Branches)?;
    space.again("barca", &old)?;
    assert_eq!(listed(space.folder.path())?, before);
    Ok(())
}

/// Every file under `folder` with what it holds.
type Files = Vec<(std::path::PathBuf, Vec<u8>)>;

fn listed(folder: &Path) -> Result<Files, Box<dyn Error>> {
    let mut found = Vec::new();
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_dir() {
            found.extend(listed(&path)?);
        } else {
            found.push((path.clone(), fs::read(path)?));
        }
    }
    found.sort();
    Ok(found)
}

#[test]
fn a_search_reads_each_root_once_however_many_lines_name_it() -> Tested {
    let space = Space::new()?;
    space.put(
        "roots/characters/nora.md",
        &root("Character", "Nora", "", ""),
    )?;
    space.put(
        "roots/characters/antes.md",
        "---\ntype: Character\ntitle: Antes\nstatus: deprecated\nsuperseded_by: nora.md\n---\n",
    )?;
    let lines = "  - who: ../characters/nora.md\n  - who: ../characters/antes.md\n".repeat(3);
    for secret in ["cartas", "barca"] {
        space.put(
            &format!("roots/secrets/{secret}.md"),
            &root(
                "Secret",
                secret,
                &format!("x-vivarium-known-by:\n{lines}"),
                "",
            ),
        )?;
    }
    let roots = fs::canonicalize(space.work())?.join("roots");

    let (found, read) = reads::under(&roots, || space.results("Nora"));

    // Her own name, and the line of each secret that says she knows.
    assert_eq!(found?.len(), 3);
    // Once as a root of the work. The replaced name is followed once more to the one that stands for it now, however
    // many lines say it.
    let times: Vec<_> = read
        .iter()
        .map(|(file, times)| (file.as_str(), *times))
        .collect();
    assert_eq!(
        times,
        [
            ("characters/antes.md", 2),
            ("characters/nora.md", 3),
            ("secrets/barca.md", 1),
            ("secrets/cartas.md", 1),
        ]
    );
    Ok(())
}

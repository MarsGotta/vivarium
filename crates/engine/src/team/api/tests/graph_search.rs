//! What an assistant can find in a work: `query_graph` walked in each of its forms and `search_work`, on
//! the Tidewater fixture and on a made work as large as a long serial.

use std::fmt::Write;
use std::fs;
use std::path::PathBuf;

use serde_json::{Value, json};

use crate::base::locks::lock;
use crate::engine::Engine;
use crate::roots::api::tests::relation_scenes::{
    NORA, PART_1, PART_2, RELATION, Test, WORK, tidewater,
};
use crate::team::api::tests::tool_server::text;
use crate::team::tools::Vivarium;

const IRIS: &str = "roots/characters/iris-calloway.md";
const HARBOUR: &str = "roots/places/harbour.md";
const LETTERS: &str = "roots/secrets/letters.md";
const NOTE: &str = "roots/objects/note.md";
const DIARY: &str = "roots/objects/diario.md";
const BELL: &str = "roots/objects/campana.md";

pub(crate) struct Tidewater {
    space: tempfile::TempDir,
    engine: Engine,
}

impl Tidewater {
    /// The fixture with a published first part, a draft second one and a few more links.
    pub(crate) fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let (space, engine) = tidewater(
            "Nora Vance bajó al muelle.\n\nOlía a gasóleo frío. Cuando la campana dio las diez, nadie se movió.\n\n![Nora en el muelle](part-1.assets/foto-secreta.png)\n",
            "Iris Calloway miró el faro apagado.\n",
        )?;
        let made = Self { space, engine };
        made.change(PART_2, "status: stable", "status: draft")?;
        made.change(
            NORA,
            "status: stable\n",
            "status: stable\nx-vivarium-links:\n  - to: \"/roots/places/harbour.md\"\n    label: \"vigila desde\"\n",
        )?;
        made.change(IRIS, "libreta", "[libreta](../objects/note.md)")?;
        made.write(
            DIARY,
            "---\ntype: Object\ntitle: El diario\nx-vivarium-context: never\nx-vivarium-links:\n  - to: \"/roots/characters/nora-vance.md\"\n---\n\nLo que la campana no dice.\n",
        )?;
        made.write(
            BELL,
            "---\ntype: Object\ntitle: La campana\n---\n\nSuena a las diez.\n",
        )?;
        Ok(made)
    }

    pub(crate) fn engine(&self) -> &Engine {
        &self.engine
    }

    pub(crate) fn path(&self, relative: &str) -> PathBuf {
        self.space.path().join(WORK).join(relative)
    }

    pub(crate) fn write(&self, relative: &str, source: &str) -> Test {
        let path = self.path(relative);
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        fs::write(path, source)?;
        Ok(())
    }

    pub(crate) fn change(&self, relative: &str, from: &str, to: &str) -> Test {
        let source = fs::read_to_string(self.path(relative))?;
        assert!(source.contains(from), "{relative} has no {from:?}");
        self.write(relative, &source.replacen(from, to, 1))
    }

    fn server(&self) -> Result<Vivarium, Box<dyn std::error::Error>> {
        Ok(lock(&self.engine.server)
            .vivarium
            .clone()
            .ok_or("no serving work")?)
    }

    pub(crate) fn chat(&self, branch: &str) -> Result<Vivarium, Box<dyn std::error::Error>> {
        Ok(self.server()?.chatting(branch, "turn").ok_or("no chat")?)
    }

    pub(crate) fn review(&self, branch: &str) -> Result<Vivarium, Box<dyn std::error::Error>> {
        Ok(self.server()?.reviewing(branch).ok_or("no review")?)
    }

    pub(crate) fn discussion(&self, branch: &str) -> Result<Vivarium, Box<dyn std::error::Error>> {
        let comment = serde_json::from_value(serde_json::json!({ "id": "c1", "author": "author",
            "label": "voz", "root": "roots/objects/campana.md", "quote": "campana", "prefix": "",
            "suffix": "", "rationale": "Corto.", "proposal": null, "status": "open",
            "reason": null, "createdAt": "2026-12-09T12:00:00Z" }))?;
        Ok(self
            .server()?
            .discussing(branch, comment)
            .ok_or("no discussion")?)
    }
}

pub(crate) fn said(server: &Vivarium, name: &str, arguments: &Value) -> (bool, String) {
    let object = arguments.as_object().cloned().unwrap_or_default();
    let result = server.try_tool(name, object);
    (result.is_error == Some(true), text(&result))
}

pub(crate) fn ask(
    server: &Vivarium,
    name: &str,
    arguments: &Value,
) -> Result<Value, Box<dyn std::error::Error>> {
    let (refused, answer) = said(server, name, arguments);
    assert!(!refused, "{name} {arguments} was refused: {answer}");
    Ok(serde_json::from_str(&answer)?)
}

pub(crate) fn ids<'a>(answer: &'a Value, list: &str) -> Vec<&'a str> {
    answer[list]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| item["id"].as_str())
        .collect()
}

fn has_link(answer: &Value, from: &str, to: &str, kind: &str) -> bool {
    answer["links"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|link| link["from"] == from && link["to"] == to && link["kind"] == kind)
}

#[test]
fn with_no_arguments_it_gives_the_named_roots_and_their_neighbours_as_lines() -> Test {
    let work = Tidewater::new()?;
    let answer = ask(&work.chat(PART_1)?, "query_graph", &json!({}))?;
    assert_eq!(ids(&answer, "roots")[0], NORA, "the named one first");
    assert_eq!(answer["roots"][0]["namedInPassage"], true);
    for around in [HARBOUR, LETTERS, RELATION] {
        assert!(ids(&answer, "roots").contains(&around), "{answer}");
    }
    assert!(has_link(&answer, NORA, HARBOUR, "vigila desde"), "{answer}");
    assert!(has_link(&answer, RELATION, NORA, "Entre"), "{answer}");
    assert!(
        has_link(&answer, LETTERS, NORA, "Quién lo sabe"),
        "{answer}"
    );
    let relation = answer["roots"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|root| root["id"] == RELATION)
        .ok_or("no relationship")?;
    assert_eq!(relation["says"], "La marea entre ellas");
    assert_eq!(relation["summary"], "Guardan el mismo recuerdo.");
    let whole = answer.to_string();
    assert!(!whole.contains("Miró el agua"), "no whole text: {whole}");
    assert!(!whole.contains(DIARY), "a root set to never stays out");
    Ok(())
}

#[test]
fn a_root_comes_with_its_neighbourhood_and_the_parts_that_name_it() -> Test {
    let work = Tidewater::new()?;
    let server = work.chat(PART_1)?;
    let near = ask(&server, "query_graph", &json!({ "root": IRIS }))?;
    assert!(has_link(&near, IRIS, NOTE, "mention in the text"), "{near}");
    assert!(ids(&near, "roots").contains(&RELATION));
    assert!(!ids(&near, "roots").contains(&HARBOUR), "two links away");
    assert_eq!(
        near["parts"],
        json!([{ "id": PART_2, "label": near["parts"][0]["label"], "published": false }])
    );
    let far = ask(&server, "query_graph", &json!({ "root": IRIS, "depth": 2 }))?;
    assert!(ids(&far, "roots").contains(&NORA), "{far}");
    Ok(())
}

#[test]
fn a_path_says_each_step_and_which_way_it_is_walked() -> Test {
    let work = Tidewater::new()?;
    let server = work.chat(PART_1)?;
    let found = ask(
        &server,
        "query_graph",
        &json!({ "from": NOTE, "to": HARBOUR }),
    )?;
    let steps: Vec<(&str, &str)> = found["path"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|step| Some((step["kind"].as_str()?, step["walked"].as_str()?)))
        .collect();
    assert_eq!(steps.first(), Some(&("mention in the text", "backward")));
    assert_eq!(steps.last(), Some(&("vigila desde", "forward")));
    assert_eq!(ids(&found, "roots").first(), Some(&NOTE));
    assert_eq!(ids(&found, "roots").last(), Some(&HARBOUR));
    let none = ask(&server, "query_graph", &json!({ "from": NORA, "to": BELL }))?;
    assert_eq!(none["path"], json!([]));
    assert!(none["noPath"].is_string(), "{none}");
    Ok(())
}

#[test]
fn a_kind_keeps_only_its_links_and_says_the_kinds_there_are_when_none_is_left() -> Test {
    let work = Tidewater::new()?;
    let server = work.chat(PART_1)?;
    let drawn = ask(
        &server,
        "query_graph",
        &json!({ "root": NORA, "kind": "x-vivarium-between" }),
    )?;
    assert!(has_link(&drawn, RELATION, NORA, "Entre"), "{drawn}");
    assert!(!ids(&drawn, "roots").contains(&HARBOUR), "{drawn}");
    let none = ask(
        &server,
        "query_graph",
        &json!({ "root": NORA, "kind": "nada" }),
    )?;
    assert_eq!(none["links"], json!([]));
    let kinds = none["kinds"].as_array().ok_or("no kinds")?;
    assert!(kinds.contains(&json!("vigila desde")), "{none}");
    Ok(())
}

#[test]
fn a_hidden_link_of_the_text_is_not_walked() -> Test {
    let work = Tidewater::new()?;
    work.change(
        IRIS,
        "title: Iris Calloway\n",
        "title: Iris Calloway\nx-vivarium-hidden-links: [\"/roots/objects/note.md\"]\n",
    )?;
    let near = ask(&work.chat(PART_1)?, "query_graph", &json!({ "root": IRIS }))?;
    assert!(!ids(&near, "roots").contains(&NOTE), "{near}");
    Ok(())
}

#[test]
fn an_id_that_is_no_root_is_refused_and_nothing_outside_is_reached() -> Test {
    let work = Tidewater::new()?;
    fs::write(
        work.space.path().join("fuera.md"),
        "---\ntype: Object\ntitle: Fuera\n---\n\nSecreto de fuera.\n",
    )?;
    let server = work.chat(PART_1)?;
    for id in [
        "roots/objects/nada.md",
        "../fuera.md",
        "roots/../../fuera.md",
        PART_1,
    ] {
        for arguments in [json!({ "root": id }), json!({ "from": NORA, "to": id })] {
            let (refused, answer) = said(&server, "query_graph", &arguments);
            assert!(refused && answer.contains("list_roots"), "{id}: {answer}");
            assert!(!answer.contains("Secreto"), "{answer}");
        }
    }
    let (refused, answer) = said(&server, "query_graph", &json!({ "root": DIARY }));
    assert!(refused && answer.contains("never"), "{answer}");
    for odd in [
        json!({ "from": NORA }),
        json!({ "depth": 2 }),
        json!({ "root": NORA, "depth": 3 }),
        json!({ "root": NORA, "to": IRIS }),
    ] {
        assert!(said(&server, "query_graph", &odd).0, "{odd}");
    }
    Ok(())
}

#[test]
fn search_finds_her_exact_words_whatever_their_accents() -> Test {
    let work = Tidewater::new()?;
    let server = work.chat(PART_1)?;
    let found = ask(&server, "search_work", &json!({ "words": "GASOLEO frio" }))?;
    assert_eq!(found["total"], 1, "{found}");
    let hit = &found["hits"][0];
    assert_eq!(hit["kind"], "text");
    assert_eq!(hit["id"], PART_1);
    assert_eq!(hit["published"], true);
    assert_eq!(hit["paragraph"], 1);
    assert_eq!(
        hit["text"],
        "Olía a gasóleo frío. Cuando la campana dio las diez, nadie se movió."
    );
    let phrase = ask(&server, "search_work", &json!({ "words": "«las diez»" }))?;
    assert_eq!(phrase["total"], 2, "the part and the bell: {phrase}");
    let none = ask(&server, "search_work", &json!({ "words": "«diez las»" }))?;
    assert_eq!(none["total"], 0);
    Ok(())
}

#[test]
fn search_looks_in_the_fields_and_text_of_roots_and_is_narrowed() -> Test {
    let work = Tidewater::new()?;
    let server = work.chat(PART_1)?;
    let field = ask(
        &server,
        "search_work",
        &json!({ "words": "vigila puerto", "in": "roots" }),
    )?;
    assert_eq!(field["hits"][0]["id"], NORA, "{field}");
    assert_eq!(field["hits"][0]["field"], "Papel");
    assert_eq!(field["hits"][0]["text"], "Vigila el puerto");
    let narrowed = ask(
        &server,
        "search_work",
        &json!({ "words": "campana", "in": "text" }),
    )?;
    assert_eq!(ids(&narrowed, "hits"), [PART_1]);
    let root = ask(
        &server,
        "search_work",
        &json!({ "words": "diez", "root": BELL }),
    )?;
    assert_eq!(ids(&root, "hits"), [BELL]);
    let branch = ask(
        &server,
        "search_work",
        &json!({ "words": "faro", "branch": PART_2 }),
    )?;
    assert_eq!(ids(&branch, "hits"), [PART_2]);
    let one = ask(
        &server,
        "search_work",
        &json!({ "words": "la", "limit": 1 }),
    )?;
    assert_eq!(one["hits"].as_array().map(Vec::len), Some(1));
    assert!(one["leftOut"].as_u64() > Some(0), "{one}");
    Ok(())
}

#[test]
fn search_finds_every_value_of_a_property_as_it_stands_where_the_run_is() -> Test {
    let work = Tidewater::new()?;
    work.change(
        NORA,
        "status: stable\n",
        "status: stable\nx-vivarium-properties:\n  - name: Lo que siente\n    holds: text-per-root\n    values:\n      - { of: ./iris-calloway.md, value: la admira en secreto }\n  - name: Oficio\n    holds: text\n    values:\n      - { value: farera }\n      - { value: maestra, since: ../../branches/ep3-harvest-festival/ch-05-iris/part-2.md }\nx-vivarium-connections:\n  - with: ./iris-calloway.md\n    labels:\n      - value: la sigue desde el dique\n",
    )?;
    let words = |server: &Vivarium, asked: &str| {
        ask(
            server,
            "search_work",
            &json!({ "words": asked, "in": "roots" }),
        )
    };
    let first = work.chat(PART_1)?;
    let admired = words(&first, "admira")?;
    assert_eq!(admired["hits"][0]["field"], "Lo que siente", "{admired}");
    assert_eq!(admired["hits"][0]["about"], "Iris Calloway");
    assert_eq!(words(&first, "farera")?["total"], 1);
    assert_eq!(
        words(&first, "maestra")?["total"],
        0,
        "a later part says it"
    );
    let watched = words(&first, "dique")?;
    assert_eq!(watched["hits"][0]["field"], "link", "{watched}");
    assert_eq!(watched["hits"][0]["about"], "Iris Calloway");

    let later = work.chat(PART_2)?;
    assert_eq!(words(&later, "maestra")?["total"], 1);
    Ok(())
}

#[test]
fn search_never_quotes_what_the_run_may_not_read_and_never_gives_a_media_path() -> Test {
    let work = Tidewater::new()?;
    let review = work.review(PART_1)?;
    let found = ask(&review, "search_work", &json!({ "words": "faro" }))?;
    assert!(!ids(&found, "hits").contains(&PART_2), "{found}");
    let (refused, answer) = said(
        &review,
        "search_work",
        &json!({ "words": "faro", "branch": PART_2 }),
    );
    assert!(refused && !answer.contains("apagado"), "{answer}");
    let media = ask(&review, "search_work", &json!({ "words": "muelle" }))?;
    assert!(
        media.to_string().contains("[imagen: Nora en el muelle]"),
        "{media}"
    );
    assert!(!media.to_string().contains("assets"), "{media}");
    let path = ask(&review, "search_work", &json!({ "words": "secreta" }))?;
    assert_eq!(path["total"], 0, "{path}");
    let never = ask(&review, "search_work", &json!({ "words": "dice" }))?;
    assert_eq!(never["total"], 0, "{never}");
    let (refused, answer) = said(
        &review,
        "search_work",
        &json!({ "words": "campana", "root": DIARY }),
    );
    assert!(refused && answer.contains("never"), "{answer}");
    Ok(())
}

#[test]
fn a_review_reads_what_is_published_and_no_other_draft() -> Test {
    let work = Tidewater::new()?;
    let review = work.review(PART_2)?;
    let (refused, answer) = said(&review, "read_branch", &json!({ "branch": PART_1 }));
    assert!(!refused && answer.contains("gasóleo"), "{answer}");
    let other = work.review(PART_1)?;
    assert!(said(&other, "read_branch", &json!({ "branch": PART_2 })).0);
    Ok(())
}

/// Ninety roots that link each other and sixty parts that name many of them.
fn long_serial() -> Result<Tidewater, Box<dyn std::error::Error>> {
    let work = Tidewater::new()?;
    let name = |at: usize| format!("Persona Numero {at:02}");
    let line = "Guarda el agua de la marea en la memoria y no lo cuenta a nadie del puerto viejo. "
        .repeat(4);
    for at in 0..90 {
        let mut links = String::new();
        for step in [1, 7, 13, 29] {
            write!(
                links,
                "  - to: \"/roots/characters/persona-{:02}.md\"\n    label: \"comparte una historia muy larga con quien sea {step}\"\n",
                (at + step) % 90
            )?;
        }
        work.write(
            &format!("roots/characters/persona-{at:02}.md"),
            &format!(
                "---\ntype: Character\ntitle: {}\nx-vivarium-role: agua\nx-vivarium-links:\n{links}---\n\n{line}\n",
                name(at)
            ),
        )?;
    }
    let everyone = (0..90).map(name).collect::<Vec<_>>().join(", ");
    let chapter = "branches/ep3-harvest-festival/ch-05-iris";
    for part in 3..=60 {
        work.write(
            &format!("{chapter}/part-{part}.md"),
            &format!(
                "---\ntype: Branch\nx-vivarium-level: part\nstatus: stable\nx-vivarium-order: {part}\n---\n\nEl agua subió. {everyone} esperaban.\n\n{line}\n"
            ),
        )?;
    }
    Ok(work)
}

#[test]
fn every_answer_about_a_long_serial_stays_within_one_page() -> Test {
    let work = long_serial()?;
    let server = work.chat("branches/ep3-harvest-festival/ch-05-iris/part-3.md")?;
    let first = "roots/characters/persona-00.md";
    let calls = [
        ("query_graph", json!({})),
        ("query_graph", json!({ "root": first })),
        ("query_graph", json!({ "root": first, "depth": 2 })),
        (
            "query_graph",
            json!({ "from": first, "to": "roots/characters/persona-45.md" }),
        ),
        ("query_graph", json!({ "kind": "nada" })),
        ("search_work", json!({ "words": "agua" })),
    ];
    for (name, arguments) in calls {
        let (refused, answer) = said(&server, name, &arguments);
        assert!(!refused, "{name} {arguments}: {answer}");
        let size = answer.chars().count();
        assert!(
            size < 20_000,
            "{name} {arguments} answers {size} characters"
        );
        let value: Value = serde_json::from_str(&answer)?;
        if arguments == json!({}) {
            assert!(value["leftOut"]["roots"].as_u64() > Some(0), "{value}");
            assert!(
                value["roots"]
                    .as_array()
                    .is_some_and(|list| !list.is_empty())
            );
        }
    }
    let near = ask(&server, "query_graph", &json!({ "root": first }))?;
    assert_eq!(near["parts"].as_array().map(Vec::len), Some(58), "{near}");
    Ok(())
}

/// «No se envía nunca» holds for every door: the root is not listed, read, walked or searched.
#[test]
fn a_root_set_to_never_is_neither_listed_nor_read() -> Test {
    let work = Tidewater::new()?;
    let server = work.chat(PART_1)?;
    let (_, listed) = said(&server, "list_roots", &json!({}));
    assert!(listed.contains(BELL) && !listed.contains(DIARY), "{listed}");
    let (refused, answer) = said(&server, "read_root", &json!({ "root": DIARY }));
    assert!(refused && answer.contains("never"), "{answer}");
    assert!(!answer.contains("Lo que la campana no dice"));
    Ok(())
}

/// What goes to the team is asked of the header as it is saved: one that cannot be read cannot say yes.
#[test]
fn a_header_that_cannot_be_read_keeps_its_root_back() {
    use crate::roots::withheld;
    let with = |line: &str| format!("---\ntype: Object\ntitle: El diario\n{line}---\n\nLo suyo.\n");
    assert!(!withheld(&with("")));
    assert!(!withheld(&with("x-vivarium-context: always\n")));
    assert!(withheld(&with("x-vivarium-context: never\n")));
    assert!(withheld(&with("x-vivarium-context: [never\n")));
    assert!(withheld("Sin cabecera.\n"));
}

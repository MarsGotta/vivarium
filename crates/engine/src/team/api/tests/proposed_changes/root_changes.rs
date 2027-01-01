//! Changes to roots and their properties, written as the app writes them.

use super::*;

const PAIR: &str = "roots/relationships/nora-iris.md";

fn since() -> String {
    "../../branches/ep3-harvest-festival/ch-05-iris/part-2.md".to_owned()
}

fn cases() -> Vec<Case> {
    let mut cases = value_cases();
    cases.extend(replaced_cases());
    cases.extend(counted_cases());
    cases.extend(shape_cases());
    cases.extend(link_cases());
    cases
}

fn value_cases() -> Vec<Case> {
    let from = PropertyValueView {
        since: Some(since()),
        ..words(&["farera"])
    };
    let knows = PropertyValueView {
        who: Some("../characters/iris-calloway.md".to_owned()),
        ..words(&["suspects"])
    };
    vec![
        Case {
            what: "a new property with its value from a part on",
            root: NORA,
            before: Vec::new(),
            asked: json!([
                { "root": NORA, "action": "add", "name": "Oficio", "holds": "text" },
                { "root": "Nora", "action": "put", "name": "Oficio", "words": ["farera"], "since": PART_2 },
            ]),
            direct: vec![add("Oficio", "text"), put("Oficio", from)],
        },
        Case {
            what: "a list",
            root: NORA,
            before: vec![add("Manías", "list")],
            asked: json!([{ "root": NORA, "action": "put", "name": "Manías", "words": ["la sal", "las llaves"] }]),
            direct: vec![put("Manías", words(&["la sal", "las llaves"]))],
        },
        Case {
            what: "who suspects",
            root: LETTERS,
            before: vec![add("Lo saben", "who-knows")],
            asked: json!([{ "root": LETTERS, "action": "put", "name": "Lo saben", "who": "Iris Calloway", "words": ["suspects"] }]),
            direct: vec![put("Lo saben", knows)],
        },
        Case {
            what: "a root as value",
            root: NORA,
            before: vec![add("Hermana", "root")],
            asked: json!([{ "root": NORA, "action": "put", "name": "Hermana", "words": ["Iris Calloway"] }]),
            direct: vec![put("Hermana", words(&["./iris-calloway.md"]))],
        },
    ]
}

fn replaced_cases() -> Vec<Case> {
    vec![
        Case {
            what: "a value replaced",
            root: NORA,
            before: vec![add("Oficio", "text"), put("Oficio", words(&["farera"]))],
            asked: json!([{ "root": NORA, "action": "replace", "name": "Oficio", "old_words": ["farera"], "words": ["patrona"] }]),
            direct: vec![PropertyChange::Replace {
                name: "Oficio".to_owned(),
                index: 0,
                value: words(&["patrona"]),
            }],
        },
        Case {
            what: "a value taken out",
            root: NORA,
            before: vec![add("Oficio", "text"), put("Oficio", words(&["farera"]))],
            asked: json!([{ "root": NORA, "action": "remove_value", "name": "Oficio", "old_words": ["farera"] }]),
            direct: vec![PropertyChange::RemoveValue {
                name: "Oficio".to_owned(),
                index: 0,
            }],
        },
    ]
}

/// Nora's «Oficio» with three values, each from another part.
fn three_values() -> Vec<PropertyChange> {
    let held = |word: &str, since: Option<String>| {
        put(
            "Oficio",
            PropertyValueView {
                since,
                ..words(&[word])
            },
        )
    };
    vec![
        add("Oficio", "text"),
        held("farera", None),
        held("maestra", Some(since())),
        held("viuda", Some(since().replace("part-2", "part-1"))),
    ]
}

/// A change to a value of Nora's «Oficio», said by what the value says now.
fn of_oficio(action: &str, old: &str) -> Value {
    json!({ "root": NORA, "action": action, "name": "Oficio", "old_words": [old] })
}

fn taken_out(index: usize) -> PropertyChange {
    PropertyChange::RemoveValue {
        name: "Oficio".to_owned(),
        index,
    }
}

/// Several changes to one property in one card: each names a value by what it says once the ones
/// before it are made.
fn counted_cases() -> Vec<Case> {
    let mut patrona = of_oficio("replace", "viuda");
    patrona["words"] = json!(["patrona"]);
    let replaced = PropertyChange::Replace {
        name: "Oficio".to_owned(),
        index: 1,
        value: words(&["patrona"]),
    };
    vec![
        Case {
            what: "two values taken out",
            root: NORA,
            before: three_values(),
            asked: json!([
                of_oficio("remove_value", "farera"),
                of_oficio("remove_value", "maestra")
            ]),
            direct: vec![taken_out(0), taken_out(0)],
        },
        Case {
            what: "a value replaced after another was taken out",
            root: NORA,
            before: three_values(),
            asked: json!([of_oficio("remove_value", "farera"), patrona]),
            direct: vec![taken_out(0), replaced],
        },
        renamed_then_said(),
    ]
}

fn renamed_then_said() -> Case {
    Case {
        what: "a property renamed and then said",
        root: NORA,
        before: vec![add("Oficio", "text")],
        asked: json!([
            { "root": NORA, "action": "rename", "name": "Oficio", "to": "Trabajo" },
            { "root": NORA, "action": "put", "name": "Trabajo", "words": ["patrona"] },
        ]),
        direct: vec![
            PropertyChange::Rename {
                name: "Oficio".to_owned(),
                to: "Trabajo".to_owned(),
            },
            put("Trabajo", words(&["patrona"])),
        ],
    }
}

fn shape_cases() -> Vec<Case> {
    let oficio = || vec![add("Oficio", "text"), put("Oficio", words(&["farera"]))];
    vec![
        Case {
            what: "options",
            root: NORA,
            before: vec![add("Estado", "option")],
            asked: json!([{ "root": NORA, "action": "options", "name": "Estado", "options": ["viva", "ausente"] }]),
            direct: vec![PropertyChange::Options {
                name: "Estado".to_owned(),
                options: vec!["viva".to_owned(), "ausente".to_owned()],
            }],
        },
        Case {
            what: "a property renamed",
            root: NORA,
            before: oficio(),
            asked: json!([{ "root": NORA, "action": "rename", "name": "Oficio", "to": "Trabajo" }]),
            direct: vec![PropertyChange::Rename {
                name: "Oficio".to_owned(),
                to: "Trabajo".to_owned(),
            }],
        },
        Case {
            what: "a property taken out",
            root: NORA,
            before: oficio(),
            asked: json!([{ "root": NORA, "action": "remove", "name": "Oficio" }]),
            direct: vec![PropertyChange::Remove {
                name: "Oficio".to_owned(),
            }],
        },
    ]
}

fn link_cases() -> Vec<Case> {
    let connect = || PropertyChange::Connect {
        with: "./iris-calloway.md".to_owned(),
        label: "hermanas".to_owned(),
        since: None,
    };
    vec![
        Case {
            what: "a connection",
            root: NORA,
            before: Vec::new(),
            asked: json!([{ "root": NORA, "action": "connect", "with": "Iris Calloway", "label": "hermanas" }]),
            direct: vec![connect()],
        },
        Case {
            what: "a connection taken out",
            root: NORA,
            before: vec![connect()],
            asked: json!([{ "root": NORA, "action": "disconnect", "with": IRIS }]),
            direct: vec![PropertyChange::Disconnect {
                with: "./iris-calloway.md".to_owned(),
            }],
        },
        Case {
            what: "a relationship's label from a part on",
            root: PAIR,
            before: Vec::new(),
            asked: json!([{ "root": PAIR, "action": "label", "label": "se pesan juntas", "since": PART_2 }]),
            direct: vec![PropertyChange::Label {
                label: "se pesan juntas".to_owned(),
                since: Some(since()),
            }],
        },
    ]
}

#[tokio::test]
async fn every_property_change_is_proposed_accepted_as_the_app_writes_it_and_taken_back() -> Test {
    for case in cases() {
        holds(&case)
            .await
            .map_err(|error| format!("{}: {error}", case.what))?;
    }
    Ok(())
}

/// Accepts a root card, compares the work with what the direct calls leave, and takes it back.
async fn as_the_app(
    reads: &[&str],
    asked: Value,
    direct: impl Fn(&Engine) -> Test,
    undone: bool,
) -> Test {
    let room = room().await?;
    let (_other, engine, other) = tidewater()?;
    room.reads(reads).await?;
    let first = room.files()?;
    let card = room.card("root", asked.clone()).await?;
    assert_eq!(room.files()?, first, "{asked}: proposing writes nothing");
    accepted(&room, &card, &asked.to_string())?;
    direct(&engine)?;
    as_left((&room, &card), &other, (&asked, first, undone))
}

#[tokio::test]
async fn a_root_is_renamed_named_again_and_given_its_line_as_the_app_does() -> Test {
    as_the_app(
        &[NORA],
        json!([{ "action": "rename", "root": NORA, "name": "Nora Vance Ruiz" }]),
        |engine| {
            let base = revision(engine, NORA)?;
            engine.rename_root(WORK, NORA, &base, "Nora Vance Ruiz")?;
            Ok(())
        },
        true,
    )
    .await?;
    as_the_app(
        &[NORA],
        json!([{ "action": "add_alias", "root": NORA, "name": "Norita" }]),
        |engine| {
            let base = engine.open_root(WORK, NORA)?.revision;
            let changes = RootEdits {
                aliases: vec!["Norita".to_owned()],
                ..RootEdits::default()
            };
            engine.save_root(WORK, NORA, &base, changes)?;
            Ok(())
        },
        true,
    )
    .await?;
    as_the_app(
        &[NORA],
        json!([{ "action": "line", "root": NORA, "line": "La que vigila el puerto." }]),
        |engine| {
            let base = revision(engine, NORA)?;
            engine.describe_root(WORK, NORA, &base, "La que vigila el puerto.")?;
            Ok(())
        },
        true,
    )
    .await
}

#[tokio::test]
async fn a_page_goes_on_being_saved_after_a_card_names_its_root_and_makes_another() -> Test {
    let room = room().await?;
    let mut page = Page::open(&room.engine, NORA)?;
    page.writes("Se sentó a esperar.")?;
    room.reads(&[NORA]).await?;
    let asked = json!([
        { "action": "add_alias", "root": NORA, "name": "Norita" },
        { "action": "new", "template": "Place", "name": "El faro", "text": "Se ve desde el muelle." },
    ]);
    let card = room.card("root", asked).await?;
    accepted(&room, &card, "add_alias")?;
    page.writes("Volvió la luz.")?;
    let saved = room.read(NORA)?;
    assert!(saved.contains("Norita") && saved.contains("Volvió la luz."));
    Ok(())
}

#[tokio::test]
async fn a_root_is_retired_and_changes_template_as_the_app_does() -> Test {
    as_the_app(
        &[NORA],
        json!([{ "action": "retire", "root": NORA, "replacement": "Iris Calloway" }]),
        |engine| {
            let base = revision(engine, NORA)?;
            engine.deprecate_root(WORK, NORA, &base, Some(IRIS))?;
            Ok(())
        },
        true,
    )
    .await?;
    as_the_app(
        &[NORA],
        json!([{ "action": "template", "root": NORA, "template": "Place" }]),
        |engine| {
            engine.change_root_template(WORK, NORA, "Place")?;
            Ok(())
        },
        true,
    )
    .await
}

#[tokio::test]
async fn a_new_root_says_all_at_once_and_has_no_undo_of_its_own() -> Test {
    let asked = json!([{
        "action": "new", "template": "Character", "name": "Lena", "line": "La farera.",
        "text": "Llegó con la marea.",
        "properties": [{ "name": "Oficio", "holds": "text", "words": ["farera"] }],
    }]);
    as_the_app(
        &[],
        asked,
        |engine| {
            let kind = root_type(&engine.work(WORK)?, "Character")?;
            let mut state = engine.state();
            let work = state.work(WORK)?;
            let file = format!(
                "{}Llegó con la marea.\n",
                roots::template(&kind, "Lena", "2026-12-11T10:00:00Z")
            );
            let made = roots::create_text(&mut state.store, &work, &kind, None, "Lena", file)?;
            let id = made.id().to_owned();
            drop(state);
            let base = revision(engine, &id)?;
            engine.describe_root(WORK, &id, &base, "La farera.")?;
            let had = engine.root_properties(WORK, &id)?;
            if !had.properties.iter().any(|one| one.name == "Oficio") {
                directly(engine, &id, &add("Oficio", "text"))?;
            }
            directly(engine, &id, &put("Oficio", words(&["farera"])))
        },
        false,
    )
    .await
}

#[tokio::test]
async fn a_retired_root_is_brought_back() -> Test {
    let room = room().await?;
    let retired = retired(&room)?;
    room.reads(&[NORA]).await?;
    let card = room
        .card("root", json!([{ "action": "bring_back", "root": NORA }]))
        .await?;
    room.accept(&card)?;
    assert!(room.read(NORA)?.contains("status: stable"));
    room.undo(&card)?;
    assert_eq!(room.read(NORA)?, retired);
    Ok(())
}

/// What the views ask of the engine for who finds out what, proposed, accepted and taken back.
async fn discovered(before: &[DiscoveryChange], asked: Value, direct: DiscoveryChange) -> Test {
    let room = room().await?;
    let (_other, engine, other) = twin()?;
    said_before(&room, &engine, before)?;
    reads_for_finding(&room).await?;
    let first = room.files()?;
    let card = room.card("find", json!([asked.clone()])).await?;
    assert_eq!(room.files()?, first, "{asked}: proposing writes nothing");
    accepted(&room, &card, &asked.to_string())?;
    engine.change_discovery(WORK, LETTERS, &direct)?;
    as_the_view_and_back(&room, &card, &other, first)
}

/// What both works say before either change.
fn said_before(room: &Room, engine: &Engine, before: &[DiscoveryChange]) -> Test {
    for change in before {
        room.engine.change_discovery(WORK, LETTERS, change)?;
        engine.change_discovery(WORK, LETTERS, change)?;
    }
    Ok(())
}

/// The secret reads as the view's own change leaves it, and the card gives it back.
fn as_the_view_and_back(
    room: &Room,
    card: &ChangeCard,
    other: &Path,
    first: BTreeMap<PathBuf, Vec<u8>>,
) -> Test {
    let theirs = fs::read_to_string(other.join(LETTERS))?;
    assert_eq!(room.read(LETTERS)?, theirs);
    room.undo(card)?;
    same(&room.written()?, &without_templates(first), "who finds out");
    Ok(())
}

fn placed(know: Stands) -> DiscoveryChange {
    DiscoveryChange::Place {
        who: IRIS.to_owned(),
        know,
        part: Some(PART_2.to_owned()),
    }
}

fn discoveries_asked() -> Vec<(Vec<DiscoveryChange>, Value, DiscoveryChange)> {
    let iris = || IRIS.to_owned();
    let asks = |action: &str| json!({ "action": action, "root": LETTERS, "who": "Iris Calloway" });
    let with = |mut asked: Value, more: Value| {
        if let (Some(asked), Some(more)) = (asked.as_object_mut(), more.as_object()) {
            asked.extend(more.clone());
        }
        asked
    };
    vec![
        (
            Vec::new(),
            with(asks("place"), json!({ "know": "knows", "part": PART_2 })),
            placed(Stands::Knows),
        ),
        (
            vec![placed(Stands::Knows)],
            with(asks("stage"), json!({ "know": "suspects" })),
            DiscoveryChange::Stage {
                who: iris(),
                from: Stands::Knows,
                to: Stands::Suspects,
            },
        ),
        (
            vec![placed(Stands::Knows)],
            asks("remove"),
            DiscoveryChange::Remove { who: iris() },
        ),
        (
            vec![placed(Stands::Knows)],
            with(asks("believes"), json!({ "words": "que se perdieron" })),
            DiscoveryChange::Believes {
                who: iris(),
                words: "que se perdieron".to_owned(),
            },
        ),
        (
            Vec::new(),
            with(asks("stand"), json!({ "know": "suspects", "part": PART_2 })),
            DiscoveryChange::Stand {
                who: iris(),
                state: Some(Stands::Suspects),
                part: PART_2.to_owned(),
            },
        ),
    ]
}

#[tokio::test]
async fn who_finds_out_is_proposed_as_the_views_say_it_and_taken_back() -> Test {
    for (before, asked, direct) in discoveries_asked() {
        discovered(&before, asked, direct).await?;
    }
    Ok(())
}

#[tokio::test]
async fn a_value_says_only_what_its_property_takes_so_that_the_card_shows_all_of_it() -> Test {
    let room = room().await?;
    directly(&room.engine, NORA, &add("Oficio", "text"))?;
    directly(&room.engine, LETTERS, &add("Lo saben", "who-knows"))?;
    room.reads(&[NORA, LETTERS]).await?;
    let who = json!([{ "root": NORA, "action": "put", "name": "Oficio", "words": ["farera"], "who": IRIS }]);
    refused(&room, "property", who, "who is only for").await?;
    let of = json!([{ "root": NORA, "action": "put", "name": "Oficio", "words": ["farera"], "of": IRIS }]);
    refused(&room, "property", of, "of is only for").await?;
    let two = json!([{ "root": LETTERS, "action": "put", "name": "Lo saben", "who": IRIS, "words": ["knows", "todo"] }]);
    refused(&room, "property", two, "who knows takes who").await?;
    let kind = json!([{ "root": NORA, "action": "add", "name": "Voz", "holds": "cualquier cosa" }]);
    refused(&room, "property", kind, "holds is one of").await
}

#[tokio::test]
async fn only_what_the_property_holds_as_roots_is_called_by_their_names() -> Test {
    let room = room().await?;
    directly(&room.engine, NORA, &add("Oficio", "text"))?;
    directly(&room.engine, NORA, &add("Hermana", "root"))?;
    room.reads(&[NORA]).await?;
    let card = room
        .card(
            "property",
            json!([
                { "root": NORA, "action": "put", "name": "Oficio", "words": ["./iris-calloway.md"] },
                { "root": NORA, "action": "put", "name": "Hermana", "words": ["Iris Calloway"] },
            ]),
        )
        .await?;
    let named = |at: usize| card.items[at].names.get("ref:./iris-calloway.md");
    assert_eq!(named(0), None);
    assert_eq!(named(1).map(String::as_str), Some("Iris Calloway"));
    Ok(())
}

#[tokio::test]
async fn a_name_is_taken_off_a_root_as_its_page_takes_it_off_and_given_back() -> Test {
    let room = room().await?;
    let (_other, engine, other) = tidewater()?;
    let asked = json!([{ "action": "remove_alias", "root": NORA, "name": "Norita" }]);
    both_named(&room.engine, &engine)?;
    room.reads(&[NORA]).await?;
    let first = room.files()?;
    let card = room.card("root", asked.clone()).await?;
    accepted(&room, &card, "remove_alias")?;
    saved(&engine, &[], Some("Norita"))?;
    as_left((&room, &card), &other, (&asked, first, true))?;
    no_such_name(&room).await
}

async fn no_such_name(room: &Room) -> Test {
    let unknown = json!([{ "action": "remove_alias", "root": NORA, "name": "Nadie" }]);
    refused(room, "root", unknown, "no other name").await
}

/// Nora's page saved with a name more, or with one taken off.
fn saved(engine: &Engine, aliases: &[&str], dropped: Option<&str>) -> Test {
    let base = engine.open_root(WORK, NORA)?.revision;
    let changes = RootEdits {
        aliases: aliases.iter().map(|one| (*one).to_owned()).collect(),
        dropped: dropped.map(|one| vec![one.to_owned()]),
        ..RootEdits::default()
    };
    engine.save_root(WORK, NORA, &base, changes)?;
    Ok(())
}

fn both_named(one: &Engine, other: &Engine) -> Test {
    saved(one, &["Norita"], None)?;
    saved(other, &["Norita"], None)
}

/// What the text says happens in this part, with the words that show it.
#[tokio::test]
async fn that_it_happens_in_this_part_is_proposed_with_its_words_and_taken_back() -> Test {
    let direct = DiscoveryChange::Reached {
        who: IRIS.to_owned(),
        know: Stands::Knows,
        part: PART_2.to_owned(),
        quote: Some(SHOWN.to_owned()),
        property: "Quién lo sabe".to_owned(),
    };
    discovered(&[], reached(LETTERS), direct).await
}

/// A root that kept nobody gets the property the card names.
#[tokio::test]
async fn that_it_happens_in_this_part_names_the_property_it_would_make() -> Test {
    let room = room().await?;
    room.reads(&[HARBOUR]).await?;
    reads_first(&room).await?;
    let read = call(&room.client, "read_knowledge", json!({ "root": HARBOUR })).await?;
    assert_ne!(read.is_error, Some(true), "{}", text(&read));
    let card = room.card("find", json!([reached(HARBOUR)])).await?;
    let item = &card.items[0];
    assert_eq!(
        item.names.get("property").map(String::as_str),
        Some("Quién lo sabe")
    );
    let kept = serde_json::to_string(&item.change)?;
    assert!(kept.contains(SHOWN), "{kept}");
    Ok(())
}

const HARBOUR: &str = "roots/places/harbour.md";

async fn reads_for_finding(room: &Room) -> Test {
    reads_knowledge(room).await?;
    reads_first(room).await
}

/// Nora and Iris both have the property of the template, and Iris is kept from the assistants.
async fn two_with_voice() -> Result<Room, Box<dyn Error>> {
    let room = room().await?;
    with_voice(&room.engine)?;
    for root in [NORA, IRIS] {
        directly(&room.engine, root, &add("Voz", "text"))?;
    }
    kept_from_team(&room, IRIS)?;
    Ok(room)
}

fn rewrites() -> [Value; 2] {
    [
        json!({ "action": "change_property", "template": WHO, "name": "Voz", "to": "Timbre" }),
        json!({ "action": "holds", "template": WHO, "name": "Voz", "holds": "list" }),
    ]
}

fn told_nothing(said: &str) {
    for hers in ["2", "Iris", IRIS, "roots"] {
        assert!(!said.contains(hers), "{hers}: {said}");
    }
}

fn blocked_untouched(room: &Room, first: &BTreeMap<PathBuf, Vec<u8>>) -> Test {
    let item = card_now(room)?.items[0].clone();
    assert_eq!(item.blocked, Some(ChangeBlock::Changed));
    assert_eq!(&room.files()?, first);
    Ok(())
}

#[tokio::test]
async fn a_change_that_rewrites_roots_tells_her_how_many_and_the_assistant_nothing() -> Test {
    for asked in rewrites() {
        let room = two_with_voice().await?;
        let (refused, said) = room.asks("template", json!([asked.clone()])).await?;
        assert!(!refused, "{said}");
        told_nothing(&said);
        let card = room.server.held_changes().pop().ok_or("no card")?;
        keep(&room.work, &card)?;
        assert_eq!(card.items[0].names["roots"], "2", "{asked}");
        room.accept(&card)?;
        assert!(room.read(IRIS)? != room.read(NORA)?);
        // All of it or none: what one file cannot give back is not offered.
        assert!(!card_now(&room)?.items[0].undoable);
        assert!(room.undo(&card).is_err());
    }
    Ok(())
}

#[tokio::test]
async fn a_root_that_gains_the_property_after_the_proposal_blocks_it() -> Test {
    for asked in rewrites() {
        let room = room().await?;
        with_voice(&room.engine)?;
        directly(&room.engine, NORA, &add("Voz", "text"))?;
        let card = room.card("template", json!([asked.clone()])).await?;
        directly(&room.engine, IRIS, &add("Voz", "text"))?;
        let first = room.files()?;
        room.accept(&card)?;
        blocked_untouched(&room, &first)?;
    }
    Ok(())
}

//! The Escaleta's views through the engine, on a real author space with invented text (P19, DocEscaleta,
//! DocEscaletaTablero and DocEscaletaEspecies): what the Recorrido reads from the tree and the outline's text, what a
//! move on the Tablero says about the chronology before it is made, what each kit calls its outline, and the name the
//! author gives it in Ajustes de la obra.

use std::fs;
use std::path::Path;

use crate::base::error::EngineError;
use crate::documents::outline::{OutlineBreak, OutlineState, OutlineStation, OutlineView};
use crate::documents::views::DocumentView;
use crate::kit::payload::TypeInfo;
use crate::kit::{self, OutlineAxis, OutlineConfig};
use crate::store::layout::DocumentKind;
use crate::team::api::tests::tool_server::{Run, Test, WORK};
use crate::text::payload::Block;
use crate::tree::payload::BranchMove;

const NOW: &str = "2026-12-19T12:00:00Z";

/// The space served on the day these views are read.
fn opened() -> Result<Run, Box<dyn std::error::Error>> {
    crate::team::api::tests::tool_server::opened_at(NOW)
}

pub(crate) const OUTLINE: &str = "---\ntype: Outline\n---\n\n# Escaleta\n\n*Mareas* cuenta cómo Nora recupera Las cartas mientras el pueblo prepara La subasta. Va del 3 al 11 de octubre.\n\n## Cómo leerla\n\n- **El centro son Nora e Iris.** Se guarda para el final que Iris lea Las cartas.\n- **La subasta marca el reloj.** Cada episodio la acerca un día.\n\n## Episodio 1 · Primera marea\n\n**Víspera (Marta).** Marta barre el muelle y ve llegar a Nora.\n\n**1 (I).** Nora vuelve al puerto sin Las cartas.\n\n**2 (I).** Iris la ve llegar desde el faro.\n\n## Episodio 2 · El pregón\n\n**3 (I).** Nora oye el pregón de La subasta.\n\nUna nota que la vista no reconoce.\n";

pub(crate) const EP1: &str = "branches/ep1-primera-marea";
pub(crate) const EP2: &str = "branches/ep2-el-pregon";
pub(crate) const EP3: &str = "branches/ep3-la-fiesta";

/// The roots of the serial: file, type, name.
const ROOTS: [(&str, &str, &str); 5] = [
    ("characters/nora", "Character", "Nora"),
    ("characters/iris", "Character", "Iris"),
    ("characters/marta", "Character", "Marta"),
    ("threads/la-subasta", "Thread", "La subasta"),
    ("threads/las-cartas", "Thread", "Las cartas"),
];

const NORA: &str = "x-vivarium-point-of-view: \"/roots/characters/nora.md\"\n";
const IRIS: &str = "x-vivarium-point-of-view: \"/roots/characters/iris.md\"\n";

/// The branches of the serial, in the order they are written: file under `branches/`, type, order, status, extra front
/// matter and prose. The part written last is where the author resumes.
const BRANCHES: [(&str, &str, u32, &str, &str, &str); 13] = [
    (
        "ep1-primera-marea/branch.md",
        "episode",
        1,
        "stable",
        "title: \"Primera marea\"\n",
        "**Cuándo.** Viernes 3 de octubre de 1986.",
    ),
    (
        "ep1-primera-marea/eve-marta.md",
        "eve",
        0,
        "stable",
        "x-vivarium-published: \"2026-11-20\"\n",
        "Marta barre el muelle.",
    ),
    (
        "ep1-primera-marea/ch-01/branch.md",
        "chapter",
        1,
        "stable",
        NORA,
        "Nora.",
    ),
    (
        "ep1-primera-marea/ch-01/part-1.md",
        "part",
        1,
        "stable",
        "x-vivarium-published: \"2026-11-21\"\n",
        "Nora vuelve al puerto.",
    ),
    (
        "ep1-primera-marea/ch-02/branch.md",
        "chapter",
        2,
        "stable",
        IRIS,
        "Iris.",
    ),
    (
        "ep1-primera-marea/ch-02/part-1.md",
        "part",
        1,
        "stable",
        "x-vivarium-published: \"2026-11-22\"\n",
        "Iris la ve llegar.",
    ),
    (
        "ep2-el-pregon/branch.md",
        "episode",
        2,
        "draft",
        "title: \"El pregón\"\n",
        "**Cuándo.** Del lunes 6 al miércoles 8 de octubre de 1986.",
    ),
    (
        "ep2-el-pregon/ch-03/branch.md",
        "chapter",
        3,
        "draft",
        NORA,
        "Nora.",
    ),
    (
        "ep2-el-pregon/ch-03/part-2.md",
        "part",
        2,
        "draft",
        "",
        "**Cuándo.** El martes 7 de octubre de 1986.\n\nNora cuenta las barcas.",
    ),
    (
        "ep3-la-fiesta/branch.md",
        "episode",
        3,
        "draft",
        "title: \"La fiesta\"\n",
        "**Cuándo.** Sábado 11 de octubre de 1986.",
    ),
    (
        "ep3-la-fiesta/ch-04/branch.md",
        "chapter",
        4,
        "draft",
        IRIS,
        "Iris.",
    ),
    ("ep3-la-fiesta/ch-04/part-1.md", "part", 1, "draft", "", ""),
    (
        "ep2-el-pregon/ch-03/part-1.md",
        "part",
        1,
        "draft",
        "",
        "Nora oye el pregón.",
    ),
];

pub(crate) type Fallible<T> = Result<T, Box<dyn std::error::Error>>;

fn write(run: &Run, file: &str, text: &str) -> Fallible<()> {
    let path = run.space.path().join(WORK).join(file);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    Ok(fs::write(path, text)?)
}

fn branch(level: &str, order: u32, status: &str, extra: &str, body: &str) -> String {
    format!(
        "---\ntype: Branch\nx-vivarium-level: {level}\nstatus: {status}\nx-vivarium-order: {order}\n{extra}---\n\n{body}\n"
    )
}

fn root(kind: &str, name: &str) -> String {
    format!("---\ntype: {kind}\ntitle: {name}\n---\n\nAlgo de {name}.\n")
}

/// A work of the space with nothing in it but its index.
pub(crate) fn bare(index: &str) -> Fallible<Run> {
    let run = opened()?;
    fs::remove_dir_all(run.space.path().join(WORK).join("branches"))?;
    write(&run, "index.md", index)?;
    Ok(run)
}

/// A serial of three episodes: the first published, the second under way, the third still to write.
pub(crate) fn serial() -> Fallible<Run> {
    let run = bare(
        "---\nokf_version: \"0.3\"\ntitle: Tidewater\nx-vivarium-kit: long-form-narrative\nx-vivarium-form: serial\n---\n",
    )?;
    for (file, kind, name) in ROOTS {
        write(&run, &format!("roots/{file}.md"), &root(kind, name))?;
    }
    write(&run, "outline.md", OUTLINE)?;
    for (file, level, order, status, extra, body) in BRANCHES {
        let text = branch(level, order, status, extra, body);
        write(&run, &format!("branches/{file}"), &text)?;
    }
    Ok(run)
}

pub(crate) fn outline_of(run: &Run) -> Fallible<(OutlineView, Vec<String>)> {
    match run.engine.document_view(WORK, "outline.md")?.view {
        DocumentView::Outline {
            view,
            outline: Some(outline),
        } => Ok((*outline, view.notes.iter().map(note_text).collect())),
        _ => Err("not the Escaleta's views".into()),
    }
}

fn note_text(block: &Block) -> String {
    match block {
        Block::Paragraph { runs, .. } => plain(runs),
        other => format!("{other:?}"),
    }
}

fn plain(runs: &[crate::text::payload::Run]) -> String {
    runs.iter().map(|run| run.text.as_str()).collect()
}

#[test]
fn the_recorrido_reads_its_head_from_the_kit_the_tree_and_the_outline() -> Test {
    let (outline, _) = outline_of(&serial()?)?;
    assert_eq!(
        (outline.name.as_str(), outline.title.as_str()),
        ("Escaleta", "Tidewater")
    );
    let premise: String = outline
        .premise
        .iter()
        .map(|part| part.text.as_str())
        .collect();
    assert_eq!(
        premise,
        "Mareas cuenta cómo Nora recupera Las cartas mientras el pueblo prepara La subasta."
    );
    assert!(outline.premise[0].italic, "the title keeps its italic");
    let nora = Some("roots/characters/nora.md");
    assert!(
        outline
            .premise
            .iter()
            .any(|part| part.root.as_deref() == nora)
    );
    assert_eq!(outline.station_type.plural, "episodios");
    let groups = outline.group_type.as_ref().map(|kind| kind.plural.as_str());
    assert_eq!(groups, Some("capítulos"));
    assert_eq!(outline.unit_type.plural, "partes");
    assert_eq!(
        (outline.groups, outline.units, outline.published),
        (4, 6, 3)
    );
    assert_eq!(outline.states, ["publicado", "borrador", "por escribir"]);
    let span = (outline.from.as_deref(), outline.to.as_deref());
    assert_eq!(span, (Some("1986-10-03"), Some("1986-10-11")));
    assert_eq!(outline.axis_hint, "por fecha de la historia");
    assert_eq!(
        outline.here,
        Some(1),
        "«Estás aquí» is on the episode she resumes in"
    );
    Ok(())
}

#[test]
fn the_reading_rules_are_folded_apart_and_what_no_view_draws_stays_a_note() -> Test {
    let (outline, notes) = outline_of(&serial()?)?;
    let rules = outline.rules.ok_or("the reading rules")?;
    assert_eq!(
        (rules.title.as_str(), rules.rules.len()),
        ("Cómo leerla", 2)
    );
    assert_eq!(
        rules.rules[0].title.as_deref(),
        Some("El centro son Nora e Iris")
    );
    let note = notes
        .iter()
        .any(|note| note == "Una nota que la vista no reconoce.");
    assert!(note, "{notes:?}");
    let line = notes
        .iter()
        .any(|note| note.contains("Nora vuelve al puerto"));
    assert!(!line, "a part's line is no note: {notes:?}");
    Ok(())
}

fn days(station: &OutlineStation) -> (&str, OutlineState, Option<&str>, Option<&str>) {
    let (from, to) = (station.from.as_deref(), station.to.as_deref());
    (station.name.as_str(), station.state, from, to)
}

#[test]
fn the_stations_say_their_state_and_their_days_in_the_order_of_the_story() -> Test {
    let (outline, _) = outline_of(&serial()?)?;
    let stations: Vec<_> = outline.stations.iter().map(days).collect();
    let first = (
        "Primera marea",
        OutlineState::Published,
        Some("1986-10-03"),
        None,
    );
    let second = (
        "El pregón",
        OutlineState::Draft,
        Some("1986-10-06"),
        Some("1986-10-08"),
    );
    let third = ("La fiesta", OutlineState::ToWrite, Some("1986-10-11"), None);
    assert_eq!(stations, [first, second, third]);
    assert_eq!(outline.stations[1].heading, "Episodio 2 · El pregón");
    Ok(())
}

// scenario: timeline-10
#[test]
fn a_station_without_its_own_when_line_reads_the_one_in_its_section_even_when_it_is_not_the_first_paragraph()
-> Test {
    let run = serial()?;
    write(
        &run,
        "branches/ep3-la-fiesta/branch.md",
        &branch("episode", 3, "draft", "title: \"La fiesta\"\n", "Guía."),
    )?;
    write(
        &run,
        "outline.md",
        &format!(
            "{OUTLINE}\n## Episodio 3 · La fiesta\n\nNora recuerda el 2 de septiembre de 1986.\n\n**Cuándo.** Sábado 11 de octubre de 1986.\n"
        ),
    )?;
    let (outline, _) = outline_of(&run)?;
    assert_eq!(
        outline.stations[2].from.as_deref(),
        Some("1986-10-11"),
        "the «Cuándo.» line wins over the first date the section says"
    );
    Ok(())
}

#[test]
fn the_groups_say_who_tells_them_and_the_eve_who_tells_it() -> Test {
    let (outline, _) = outline_of(&serial()?)?;
    let first = &outline.stations[0];
    let groups: Vec<_> = first
        .groups
        .iter()
        .map(|group| {
            (
                group.number.as_deref(),
                group.narrator.as_deref(),
                group.tone,
            )
        })
        .collect();
    let nora = (Some("1"), Some("Nora"), Some(1));
    assert_eq!(groups, [nora, (Some("2"), Some("Iris"), Some(2))]);
    let legend: Vec<_> = outline
        .narrators
        .iter()
        .map(|told| (told.name.as_str(), told.tone))
        .collect();
    assert_eq!(
        legend,
        [("Nora", 1), ("Iris", 2)],
        "the legend holds who tells the chapters, not the eves"
    );
    assert!(first.has_eve && !outline.stations[1].has_eve);
    assert_eq!(
        first.eve_narrator.as_deref(),
        Some("Marta"),
        "the eve's lead names who tells it"
    );
    Ok(())
}

#[test]
fn each_unit_says_how_it_is_named_who_tells_it_and_its_line() -> Test {
    let (outline, _) = outline_of(&serial()?)?;
    let first = &outline.stations[0];
    let names: Vec<_> = first
        .units
        .iter()
        .map(|unit| {
            (
                unit.code.as_str(),
                unit.title.as_str(),
                unit.card.as_str(),
                unit.tone,
            )
        })
        .collect();
    let eve = ("Víspera", "Víspera · Marta", "Víspera · Marta", Some(3));
    let one = ("1 (I)", "1 (I)", "Parte (I)", Some(1));
    assert_eq!(names, [eve, one, ("2 (I)", "2 (I)", "Parte (I)", Some(2))]);
    let lines: Vec<_> = first.units.iter().map(|unit| plain(&unit.line)).collect();
    assert_eq!(lines[1], "Nora vuelve al puerto sin Las cartas.");
    assert_eq!(first.units[0].state, OutlineState::Published);
    assert!(
        first
            .units
            .iter()
            .all(|unit| unit.line_block.is_some() && !unit.movable)
    );
    let initials: Vec<_> = first.units[0]
        .roots
        .iter()
        .map(|root| root.name.as_str())
        .collect();
    assert_eq!(initials, ["Marta", "Nora"]);
    Ok(())
}

#[test]
fn each_unit_says_where_it_stands_and_where_the_author_resumes() -> Test {
    let (outline, _) = outline_of(&serial()?)?;
    let second: Vec<_> = outline.stations[1]
        .units
        .iter()
        .map(|unit| (unit.code.as_str(), unit.state, unit.current, unit.movable))
        .collect();
    let resumed = ("3 (I)", OutlineState::Draft, true, true);
    assert_eq!(
        second,
        [resumed, ("3 (II)", OutlineState::Draft, false, true)]
    );
    let unwritten = &outline.stations[2].units[0];
    assert_eq!(unwritten.state, OutlineState::ToWrite);
    assert!(
        unwritten.line.is_empty(),
        "a part the outline says nothing about has no line"
    );
    Ok(())
}

#[test]
fn the_lines_follow_the_order_the_outline_names_them_in() -> Test {
    let (outline, _) = outline_of(&serial()?)?;
    let lines: Vec<_> = outline
        .lines
        .iter()
        .map(|line| (line.name.as_str(), line.kind.as_str(), line.shown))
        .collect();
    let expected = [
        ("Nora", "personaje", true),
        ("Las cartas", "hilo", true),
        ("La subasta", "hilo", true),
        ("Iris", "personaje", true),
        ("Marta", "personaje", false),
    ];
    assert_eq!(
        lines, expected,
        "the first four the outline names are drawn; the fifth waits"
    );
    Ok(())
}

#[test]
fn a_line_is_marked_where_it_appears_and_keyed_where_the_end_keeps_it() -> Test {
    let (outline, _) = outline_of(&serial()?)?;
    let strength = |station: usize, line: u32| {
        let marks = &outline.stations[station].marks;
        marks
            .iter()
            .find(|mark| mark.line == line)
            .map(|mark| mark.strength)
    };
    assert_eq!(
        strength(1, 2),
        Some(2),
        "the outline's section about episode 2 names La subasta"
    );
    let others = (strength(0, 2), strength(1, 0), strength(2, 0));
    assert_eq!(others, (None, Some(2), None));
    let key = outline.stations[2]
        .marks
        .iter()
        .find_map(|mark| mark.key.clone());
    assert_eq!(key.as_deref(), Some("Que Iris lea Las cartas."));
    assert_eq!(outline.kept_label, "Se guarda para el final");
    Ok(())
}

// scenario: outline-view-11
#[test]
fn a_reading_rule_that_names_a_turning_point_keys_the_station_of_the_part_it_names() -> Test {
    let run = serial()?;
    let rule =
        "- **Las cartas.** Punto de giro en 1 (I): Nora no las encuentra. Se siguen buscando.";
    write(
        &run,
        "outline.md",
        &OUTLINE.replace(
            "- **La subasta marca el reloj.**",
            &format!("{rule}\n- **La subasta marca el reloj.**"),
        ),
    )?;
    let (outline, _) = outline_of(&run)?;
    let line = outline
        .lines
        .iter()
        .position(|line| line.name == "Las cartas")
        .ok_or("the line")?;
    let keyed: Vec<_> = outline
        .stations
        .iter()
        .enumerate()
        .flat_map(|(at, station)| {
            station
                .marks
                .iter()
                .filter(|mark| mark.key.is_some())
                .map(move |mark| (at, mark.line as usize, mark.key.clone(), mark.turning))
        })
        .collect();
    assert!(
        keyed.contains(&(
            0,
            line,
            Some("Punto de giro en 1 (I): Nora no las encuentra".to_owned()),
            true
        )),
        "the turning point is a key at the first station: {keyed:?}"
    );
    assert!(
        keyed
            .iter()
            .any(|(at, _, key, turning)| *at == 2 && !turning && key.is_some()),
        "what is kept for the end keeps its key and is no turning point: {keyed:?}"
    );
    Ok(())
}

fn into(target: &str) -> BranchMove {
    BranchMove::Into {
        target: target.to_owned(),
    }
}

#[test]
fn a_move_beside_its_own_days_says_nothing() -> Test {
    let run = serial()?;
    let dated = format!("{EP2}/ch-03/part-2.md");
    let target = format!("{EP2}/ch-03/part-1.md");
    let keeps = run
        .engine
        .outline_move_check(WORK, &dated, &BranchMove::Before { target })?;
    assert_eq!((keeps.breaks, keeps.part.as_str()), (None, "3 (II)"));
    let published = format!("{EP1}/ch-01/part-1.md");
    let refused = run
        .engine
        .outline_move_check(WORK, &published, &BranchMove::Down);
    assert!(
        matches!(refused, Err(EngineError::Invalid(_))),
        "a published part does not move"
    );
    Ok(())
}

#[test]
fn a_move_into_an_episode_of_other_days_says_how_it_breaks_the_chronology() -> Test {
    let run = serial()?;
    let dated = format!("{EP2}/ch-03/part-2.md");
    let later =
        run.engine
            .outline_move_check(WORK, &dated, &into(&format!("{EP3}/ch-04/branch.md")))?;
    assert_eq!(later.breaks, Some(OutlineBreak::BeforePlace));
    let said = (
        later.from.as_deref(),
        later.place.as_deref(),
        later.place_from.as_deref(),
    );
    assert_eq!(
        said,
        (
            Some("1986-10-07"),
            Some("3 · La fiesta"),
            Some("1986-10-11")
        )
    );
    let undated = format!("{EP3}/ch-04/part-1.md");
    let earlier =
        run.engine
            .outline_move_check(WORK, &undated, &into(&format!("{EP2}/ch-03/branch.md")))?;
    assert_eq!(
        earlier.breaks,
        Some(OutlineBreak::AfterPlace),
        "a part with no day of its own takes its episode's"
    );
    Ok(())
}

#[test]
fn asking_writes_nothing_and_the_move_itself_goes_through_the_trees_own_move() -> Test {
    let run = serial()?;
    let before = snapshot(&run.space.path().join(WORK))?;
    let dated = format!("{EP2}/ch-03/part-2.md");
    let target = format!("{EP3}/ch-04/branch.md");
    run.engine
        .outline_move_check(WORK, &dated, &into(&target))?;
    assert_eq!(
        snapshot(&run.space.path().join(WORK))?,
        before,
        "asking wrote nothing"
    );
    let moved = run.engine.move_branch(WORK, &dated, &into(&target))?;
    assert!(
        moved.id.starts_with(&format!("{EP3}/ch-04/")),
        "{}",
        moved.id
    );
    Ok(())
}

type Files = Vec<(String, Vec<u8>)>;

fn snapshot(dir: &Path) -> Fallible<Files> {
    let mut files = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(at) = stack.pop() {
        for entry in fs::read_dir(&at)? {
            let path = entry?.path();
            if path.ends_with(".vivarium") || path.ends_with(".git") {
                continue;
            }
            if path.is_dir() {
                stack.push(path);
            } else {
                files.push((path.display().to_string(), fs::read(&path)?));
            }
        }
    }
    files.sort();
    Ok(files)
}

fn kit_outline(id: &str, form: Option<&str>) -> Fallible<OutlineConfig> {
    let kit = kit::kit_data(id).ok_or("the kit")?;
    Ok(kit::outline(&kit.kit, form).ok_or("the kit's outline")?)
}

#[test]
fn a_serial_and_a_novel_say_what_their_escaleta_stands_on() -> Test {
    let serial = kit_outline("long-form-narrative", Some("serial"))?;
    let stands = (
        serial.stations.as_str(),
        serial.groups.as_deref(),
        serial.eve.as_deref(),
    );
    assert_eq!(serial.name, "Escaleta");
    assert_eq!(stands, ("episode", Some("chapter"), Some("eve")));
    assert_eq!(serial.axis, OutlineAxis::StoryDate);
    assert_eq!(serial.line_types, ["Thread", "Character"]);
    let novel = kit_outline("long-form-narrative", Some("novel"))?;
    assert_eq!(
        (novel.stations.as_str(), novel.groups, novel.eve),
        ("chapter", None, None)
    );
    assert_eq!(novel.axis, OutlineAxis::ReadingOrder);
    assert_eq!(novel.states, ["escrito", "borrador", "por escribir"]);
    Ok(())
}

#[test]
fn a_book_of_poems_and_a_book_of_texts_call_theirs_indice() -> Test {
    let poetry = kit_outline("poetry", None)?;
    let said = (
        poetry.name.as_str(),
        poetry.stations.as_str(),
        poetry.lines.as_str(),
    );
    assert_eq!(said, ("Índice", "coleccion", "Motivos e imágenes"));
    assert_eq!(poetry.states, ["terminado", "en revisión", "por escribir"]);
    let short = kit_outline("short-prose", None)?;
    assert_eq!(
        (short.name.as_str(), short.stations.as_str()),
        ("Índice", "seccion")
    );
    Ok(())
}

/// A book of poems: one collection with a published poem and one still to write, and a motif.
fn poems() -> Fallible<Run> {
    let run = bare(
        "---\nokf_version: \"0.3\"\ntitle: Casa de sal\nx-vivarium-kit: poetry\nx-vivarium-form: collection\n---\n",
    )?;
    write(
        &run,
        "roots/motifs/la-ventana.md",
        &root("Motif", "La ventana"),
    )?;
    let collection =
        "---\ntype: Branch\nx-vivarium-level: coleccion\ntitle: Cajas\nx-vivarium-order: 1\n---\n";
    write(&run, "branches/cajas/branch.md", collection)?;
    let first = branch(
        "poema",
        1,
        "stable",
        "",
        "Abro la ventana  \ny entra el frío.",
    );
    write(&run, "branches/cajas/primero.md", &first)?;
    let second = branch("poema", 2, "draft", "", "");
    write(&run, "branches/cajas/segundo.md", &second)?;
    let index =
        "---\ntype: Outline\n---\n\n# Índice\n\nPoemas sobre una casa vacía y La ventana.\n";
    write(&run, "outline.md", index)?;
    Ok(run)
}

#[test]
fn a_poemario_draws_its_index_with_collections_poems_and_motifs() -> Test {
    let (outline, _) = outline_of(&poems()?)?;
    assert_eq!(outline.name, "Índice");
    assert_eq!(outline.station_type.plural, "colecciones");
    assert!(outline.group_type.is_none() && outline.eve_type.is_none());
    assert_eq!(outline.lines_label, "Motivos e imágenes");
    assert_eq!(outline.states, ["terminado", "en revisión", "por escribir"]);
    let lines: Vec<_> = outline
        .lines
        .iter()
        .map(|line| (line.name.as_str(), line.kind.as_str()))
        .collect();
    assert_eq!(lines, [("La ventana", "motivo")]);
    let units: Vec<_> = outline.stations[0]
        .units
        .iter()
        .map(|unit| unit.state)
        .collect();
    assert_eq!(units, [OutlineState::Published, OutlineState::ToWrite]);
    assert!(
        outline.narrators.is_empty(),
        "a work with no point of view uses no colour"
    );
    Ok(())
}

fn species_file(run: &Run) -> Fallible<String> {
    Ok(fs::read_to_string(
        run.space.path().join(WORK).join("species.md"),
    )?)
}

fn settings(run: &Run) -> Fallible<String> {
    Ok(fs::read_to_string(
        run.space.path().join(WORK).join(".vivarium/types.json"),
    )?)
}

#[test]
fn the_author_renames_the_outline_and_every_screen_reads_the_name() -> Test {
    let run = serial()?;
    let named = run.engine.outline_naming(WORK)?.map(|naming| naming.name);
    assert_eq!(named.as_deref(), Some("Escaleta"));
    let named = run
        .engine
        .set_outline_name(WORK, Some("  Mapa   de mareas "))?;
    assert_eq!(
        (named.name.as_str(), named.kit_name.as_str()),
        ("Mapa de mareas", "Escaleta")
    );
    // The settings of the tree live in species.md (formato-2, section 4).
    let written = species_file(&run)?;
    assert!(
        written.contains("x-vivarium-outline-name: Mapa de mareas"),
        "{written}"
    );
    assert_eq!(outline_of(&run)?.0.name, "Mapa de mareas");
    let work = run.engine.open_work(WORK)?;
    let outline = work
        .documents
        .iter()
        .find(|document| document.kind == DocumentKind::Outline);
    let name = outline.and_then(|document| document.name.as_deref());
    assert_eq!(name, Some("Mapa de mareas"));
    Ok(())
}

#[test]
fn an_empty_name_gives_back_the_kits_and_a_long_one_is_refused() -> Test {
    let run = serial()?;
    run.engine.set_outline_name(WORK, Some("Mapa de mareas"))?;
    assert!(
        run.engine
            .set_outline_name(WORK, Some(&"x".repeat(41)))
            .is_err()
    );
    assert!(
        species_file(&run)?.contains("Mapa de mareas"),
        "a refused name changes nothing"
    );
    let back = run.engine.set_outline_name(WORK, None)?;
    assert_eq!(back.name, "Escaleta");
    assert!(!species_file(&run)?.contains("Mapa"));
    Ok(())
}

#[test]
fn the_name_and_the_works_types_keep_each_other() -> Test {
    let run = serial()?;
    let types = run.engine.work_types(WORK)?.types;
    let part = types
        .into_iter()
        .find(|kind| kind.info.id == "part")
        .ok_or("the part type")?;
    let renamed = TypeInfo {
        label: "Trozo".to_owned(),
        ..part.info.clone()
    };
    run.engine.save_work_type(WORK, &renamed)?;
    run.engine.set_outline_name(WORK, Some("Mapa de mareas"))?;
    assert!(
        settings(&run)?.contains("\"label\": \"Trozo\""),
        "naming kept the types"
    );
    run.engine.save_work_type(WORK, &part.info)?;
    assert!(
        species_file(&run)?.contains("Mapa de mareas"),
        "saving a type kept the name"
    );
    Ok(())
}

#[test]
fn an_episode_that_says_only_its_first_day_lasts_until_the_next_one_starts() -> Test {
    let run = serial()?;
    let body = "**Cuándo.** El sábado 4 de octubre de 1986.\n\nNora duerme en el faro.";
    let next_day = branch("part", 3, "draft", "", body);
    write(&run, "branches/ep2-el-pregon/ch-03/part-3.md", &next_day)?;
    let part = format!("{EP2}/ch-03/part-3.md");
    let first = format!("{EP1}/ch-01/branch.md");
    let stays = run.engine.outline_move_check(WORK, &part, &into(&first))?;
    assert_eq!(
        stays.breaks, None,
        "episode 1 says only the 3rd, and episode 2 starts on the 6th"
    );
    let later =
        run.engine
            .outline_move_check(WORK, &part, &into(&format!("{EP2}/ch-03/branch.md")))?;
    assert_eq!(later.breaks, Some(OutlineBreak::BeforePlace));
    Ok(())
}

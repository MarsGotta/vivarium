//! ⇧⌘F in Material: what the work consults to write (29 December 2026).

use super::*;
use crate::store::layout::MAX_FILE;

const INTERVIEW: &str = "material/2026-12-01-1.md";
const DOCUMENT: &str = "material/2026-12-02-1.md";
const WEB: &str = "material/2026-12-03-1.md";
const IMAGE: &str = "material/2026-12-04-1.md";
const CANON: &str = "ep1.md";

fn thing(kind: &str, title: &str, more: &str, body: &str) -> String {
    format!(
        "---\ntype: Material\ntitle: {title}\nx-vivarium-kind: {kind}\n{more}---\n\n# {title}\n\n{body}\n"
    )
}

/// One thing of each kind, each saying «farol» once.
fn kinds() -> Result<Space, Box<dyn Error>> {
    let space = Space::new()?;
    space.put(
        INTERVIEW,
        &thing(
            "interview",
            "Charla con Lena",
            "",
            "[0:41] **Lena**: Nora dejó el farol encendido. ^l0001\n\n[0:55] **Iris**: No lo vi. ^l0002",
        ),
    )?;
    space.put(
        DOCUMENT,
        &thing(
            "document",
            "Guía del puerto",
            "x-vivarium-pages: 2\n",
            "## Página 1 ^s001\n\nHorarios. ^l0001\n\n## Página 2 ^s002\n\nEl farol se apaga a las once. ^l0002",
        ),
    )?;
    space.put(
        WEB,
        &thing(
            "web",
            "Mareas vivas",
            "",
            "## El farol del muelle ^s001\n\nSube con la luna. ^l0001",
        ),
    )?;
    space.put(
        IMAGE,
        &thing(
            "image",
            "La playa",
            "description: Un farol caído en la arena\n",
            "![](2026-12-04-1.assets/2026-12-04-1.png)",
        ),
    )?;
    space.put(
        &format!("canon/{CANON}"),
        "---\ntype: canon\ntitle: Primera marea\n---\n\n# Primera marea\n\n**THEO**: Trae el farol. ^l0001\n",
    )?;
    Ok(space)
}

fn found(space: &Space, asked: &str) -> Result<Vec<(String, String)>, Box<dyn Error>> {
    space.search(asked)?;
    Ok(space
        .results(asked)?
        .into_iter()
        .map(|one| (one.place.id().to_owned(), one.text))
        .collect())
}

#[test]
fn every_kind_of_thing_is_searched_under_material() -> Tested {
    let space = kinds()?;

    let report = space.search("farol")?;

    assert_eq!((report.counts.total, report.counts.material), (5, 5));
    assert_eq!(report.areas.len(), 1);
    let ids: Vec<String> = found(&space, "farol")?
        .into_iter()
        .map(|one| one.0)
        .collect();
    assert_eq!(ids, [CANON, INTERVIEW, DOCUMENT, WEB, IMAGE]);
    Ok(())
}

#[test]
fn a_line_of_a_transcript_says_who_speaks_and_when_and_where_it_is() -> Tested {
    let space = kinds()?;

    let one = space.first("encendido", SearchArea::Material)?;

    assert_eq!(
        one.at,
        SearchSpot::Line {
            line_id: Some("l0001".to_owned()),
            speaker: Some("Lena".to_owned()),
            time: Some("0:41".to_owned()),
            page: None,
        }
    );
    assert_eq!(
        one.after.map(|near| near.text),
        Some("No lo vi.".to_owned())
    );
    assert!(
        found(&space, "Lena dejó")?.is_empty(),
        "who speaks is not a word of the line"
    );
    Ok(())
}

#[test]
fn a_pdf_gives_the_page_and_the_headings_the_app_wrote_are_not_found() -> Tested {
    let space = kinds()?;

    let one = space.first("once", SearchArea::Material)?;

    assert_eq!(
        one.at,
        SearchSpot::Line {
            line_id: Some("l0002".to_owned()),
            speaker: None,
            time: None,
            page: Some(2),
        }
    );
    assert!(found(&space, "página")?.is_empty());
    Ok(())
}

#[test]
fn a_heading_a_description_a_title_and_her_own_note_are_found() -> Tested {
    let space = kinds()?;
    space.put(
        IMAGE,
        &thing(
            "image",
            "La playa",
            "",
            "![Una boya roja](2026-12-04-1.assets/a.png)\n\nPreguntar a *Theo* por la boya.",
        ),
    )?;

    assert_eq!(
        found(&space, "muelle")?,
        [(WEB.to_owned(), "El farol del muelle".to_owned())]
    );
    assert_eq!(
        found(&space, "boya")?,
        [
            (IMAGE.to_owned(), "Una boya roja".to_owned()),
            (IMAGE.to_owned(), "Preguntar a Theo por la boya.".to_owned()),
        ]
    );
    assert_eq!(
        found(&space, "playa")?,
        [(IMAGE.to_owned(), "La playa".to_owned())]
    );
    assert!(
        found(&space, "assets")?.is_empty(),
        "a picture's path is not words"
    );
    Ok(())
}

#[test]
fn accents_and_matches_are_the_other_areas_own() -> Tested {
    let space = Space::new()?;
    space.put(
        WEB,
        &thing(
            "web",
            "Fechas",
            "",
            "🌊 El año acaba. ^l0001\n\nEl ano no. ^l0002",
        ),
    )?;

    let report = space.search("año")?;
    let one = space.first("año", SearchArea::Material)?;

    assert_eq!(report.counts.total, 1);
    assert_eq!((one.matches[0].start, one.matches[0].end), (6, 9));
    Ok(())
}

#[test]
fn what_is_kept_from_the_assistants_is_still_found_by_her() -> Tested {
    let space = Space::new()?;
    space.put(
        WEB,
        &thing(
            "web",
            "Privado",
            "x-vivarium-context: never\n",
            "El farol es mío. ^l0001",
        ),
    )?;

    assert_eq!(found(&space, "farol")?.len(), 1);
    Ok(())
}

#[test]
fn a_broken_file_and_one_too_big_are_told_and_an_empty_one_gives_nothing() -> Tested {
    let space = kinds()?;
    fs::write(
        space.work().join("material/2026-12-05-1.md"),
        [0xff, 0xfe, 0x00],
    )?;
    fs::File::create(space.work().join("material/2026-12-06-1.md"))?.set_len(MAX_FILE + 1)?;
    space.put("material/2026-12-07-1.md", "")?;
    space.put("material/2026-12-08-1.md", "---\ntitle: [sin cerrar\n")?;

    let report = space.search("farol")?;

    assert_eq!(report.counts.material, 5);
    let unread: Vec<(SearchArea, &str)> = report
        .unread
        .iter()
        .map(|one| (one.area, one.label.as_str()))
        .collect();
    assert_eq!(
        unread,
        [
            (SearchArea::Material, "2026-12-05-1"),
            (SearchArea::Material, "2026-12-06-1"),
        ]
    );
    Ok(())
}

#[test]
fn many_results_of_material_do_not_fold_and_come_fifty_at_a_time() -> Tested {
    let space = Space::new()?;
    let lines: Vec<String> = (1..=60)
        .map(|at| format!("Farol {at}. ^l{at:04}"))
        .collect();
    space.put(WEB, &thing("web", "Muchos", "", &lines.join("\n\n")))?;

    let report = space.search("farol")?;
    let rest = space
        .engine
        .search_page(WORK, "farol", Some(SearchArea::Material), None, 50)?;

    assert!(report.areas[0].groups.is_empty());
    assert_eq!(
        (report.areas[0].results.len(), rest.results.len()),
        (50, 10)
    );
    Ok(())
}

#[test]
fn a_result_of_material_is_asked_about_again() -> Tested {
    let space = kinds()?;
    let old = space.first("encendido", SearchArea::Material)?;
    space.put(
        INTERVIEW,
        &thing(
            "interview",
            "Charla con Lena",
            "",
            "[0:41] **Lena**: Nora dejó el farol encendido toda la noche. ^l0001",
        ),
    )?;

    assert!(matches!(
        space.again("encendido", &old)?,
        SearchRecheck::Changed { .. }
    ));
    fs::remove_file(space.work().join(INTERVIEW))?;
    assert!(matches!(
        space.again("encendido", &old)?,
        SearchRecheck::Gone
    ));
    Ok(())
}

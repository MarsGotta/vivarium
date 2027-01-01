//! «Vistas» through the engine: which views a work shows, what is said when one appears, and what each work remembers.

use std::error::Error;
use std::fs;
use std::path::Path;
use std::sync::mpsc;

use crate::engine::Engine;
use crate::story::views::ViewKind;

type Test = Result<(), Box<dyn Error>>;

const WORK: &str = "patio";

fn write(space: &Path, file: &str, text: &str) -> Result<(), std::io::Error> {
    let path = space.join(WORK).join(file);
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::write(path, text)
}

/// A work with one text and nothing a view could show.
fn bare(kit: &str, form: &str) -> Result<(tempfile::TempDir, Engine), Box<dyn Error>> {
    let space = tempfile::tempdir()?;
    fs::write(space.path().join("vivarium.yml"), "")?;
    let index = format!(
        "---\nokf_version: \"0.3\"\ntitle: Cuaderno del patio\nx-vivarium-kit: {kit}\nx-vivarium-form: {form}\n---\n"
    );
    write(space.path(), "index.md", &index)?;
    let (events, _inbox) = mpsc::channel();
    let engine = Engine::start(events, || "2026-12-11T10:00:00Z".to_owned())?;
    engine.open_space(space.path());
    Ok((space, engine))
}

fn sowing(value: &str) -> String {
    format!(
        "---\ntype: Root\ntitle: Glicinia\nx-vivarium-properties:\n  - name: Poda\n    holds: moment\n    values:\n      - value: {value}\n---\n"
    )
}

const KNOWN: &str = "---\ntype: Root\ntitle: Goteo\nx-vivarium-properties:\n  - { name: Quién lo sabe, holds: who-knows, values: [{ who: reader, value: knows }] }\n---\n";

#[test]
fn e161_a_view_appears_when_there_is_something_to_show_and_is_said_once() -> Test {
    let (space, engine) = bare("short-prose", "collection")?;
    let none = engine.work_views(WORK)?;
    assert_eq!(none.shown, Vec::new());
    assert_eq!(none.news, None);

    // A moment nobody can read is kept on the page and brings no Cronología.
    write(
        space.path(),
        "roots/glicinia.md",
        &sowing("cuando florezca"),
    )?;
    assert_eq!(engine.work_views(WORK)?.shown, Vec::new());

    write(space.path(), "roots/glicinia.md", &sowing("en otoño"))?;
    let appeared = engine.work_views(WORK)?;
    assert_eq!(appeared.shown, vec![ViewKind::Chronology]);
    let news = appeared.news.ok_or("no news")?;
    assert_eq!(news.view, ViewKind::Chronology);
    assert_eq!(news.dated.as_deref(), Some("Glicinia"));
    // Until the screen says it was told, it is still news.
    assert!(engine.work_views(WORK)?.news.is_some());
    Ok(())
}

#[test]
fn e161_once_told_no_other_view_of_the_work_is_news() -> Test {
    let (space, engine) = bare("short-prose", "collection")?;
    engine.work_views(WORK)?;
    write(space.path(), "roots/glicinia.md", &sowing("en otoño"))?;
    engine.work_views(WORK)?;
    engine.remember_views(WORK, None, true)?;
    assert_eq!(engine.work_views(WORK)?.news, None);
    write(space.path(), "roots/goteo.md", KNOWN)?;
    let both = engine.work_views(WORK)?;
    assert_eq!(
        both.shown,
        vec![ViewKind::Chronology, ViewKind::Discoveries]
    );
    assert_eq!(both.news, None, "once in a work");
    Ok(())
}

#[test]
fn e161_what_a_work_already_has_when_it_is_first_looked_at_is_not_news() -> Test {
    let (space, engine) = bare("short-prose", "collection")?;
    write(space.path(), "roots/glicinia.md", &sowing("enero"))?;
    let first = engine.work_views(WORK)?;
    assert_eq!(first.shown, vec![ViewKind::Chronology]);
    assert_eq!(first.news, None);
    Ok(())
}

#[test]
fn e167_vistas_holds_the_four_views_of_a_work_in_installments() -> Test {
    let (space, engine) = bare("long-form-narrative", "serial")?;
    write(space.path(), "roots/glicinia.md", &sowing("enero"))?;
    write(space.path(), "roots/goteo.md", KNOWN)?;
    write(
        space.path(),
        "canon/s1e1.md",
        "---\ntype: canon\ntitle: S1E1\n---\n",
    )?;
    let views = engine.work_views(WORK)?;
    assert_eq!(
        views.shown,
        vec![
            ViewKind::Chronology,
            ViewKind::Discoveries,
            ViewKind::Material,
            ViewKind::Calendar,
        ]
    );
    assert_eq!(views.material_name, "Canon");
    assert_eq!(views.material_count.as_deref(), Some("1 episodio"));

    write(
        space.path(),
        "species.md",
        "---\ntype: Species\nx-vivarium-released: together\nx-vivarium-material-name: Fuentes\n---\n",
    )?;
    let together = engine.work_views(WORK)?;
    assert!(!together.shown.contains(&ViewKind::Calendar));
    assert_eq!(together.material_name, "Fuentes");
    Ok(())
}

#[test]
fn e167_a_work_that_comes_out_together_has_no_calendar_and_calls_it_material() -> Test {
    let (space, engine) = bare("long-form-narrative", "novel")?;
    write(space.path(), "material/rosa.md", "Rosa, la del puesto.\n")?;
    let views = engine.work_views(WORK)?;
    assert_eq!(views.shown, vec![ViewKind::Material]);
    assert_eq!(views.material_name, "Material");
    assert_eq!(views.material_count.as_deref(), Some("1"));
    Ok(())
}

#[test]
fn e168_each_work_remembers_whether_vistas_stands_open() -> Test {
    let (space, engine) = bare("long-form-narrative", "serial")?;
    assert!(!engine.work_views(WORK)?.open);
    engine.remember_views(WORK, Some(true), false)?;
    assert!(engine.work_views(WORK)?.open);
    let saved = fs::read_to_string(space.path().join(".vivarium/space.json"))?;
    assert!(saved.contains("\"views\""), "{saved}");
    engine.remember_views(WORK, Some(false), false)?;
    assert!(!engine.work_views(WORK)?.open);
    Ok(())
}

#[test]
fn e161_looking_writes_nothing_and_a_scene_that_says_when_is_a_date() -> Test {
    let (space, engine) = bare("long-form-narrative", "serial")?;
    engine.work_views(WORK)?;
    assert!(!space.path().join(".vivarium/space.json").exists());
    write(
        space.path(),
        "branches/ep1/part-1.md",
        "---\ntype: Branch\nx-vivarium-level: part\n---\n\n<!-- scene: sc0001\nwhen: 2026-11-16 20:30\n-->\nNora llegó.\n",
    )?;
    assert!(
        engine
            .work_views(WORK)?
            .shown
            .contains(&ViewKind::Chronology)
    );
    Ok(())
}

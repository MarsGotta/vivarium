//! What a skill read can and cannot reach, and what the author's modes change.

use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;

use super::*;
use crate::store;

type Test = Result<(), Box<dyn Error>>;

/// A space with a work, and a skill folder in the space that holds the given files.
struct Fixture {
    space: tempfile::TempDir,
}

fn put(root: &Path, relative: &str, text: &str) -> std::io::Result<()> {
    let file = root.join(relative);
    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(file, text)
}

fn skill(description: &str) -> String {
    format!(
        "---\nname: x\ndescription: \"{description}\"\n---\n\n# Method\n\nRead the scene twice.\n"
    )
}

fn fixture() -> Result<Fixture, Box<dyn Error>> {
    let space = tempfile::tempdir()?;
    let root = space.path();
    put(root, "vivarium.yml", "vivarium: 1\nkind: author-space\n")?;
    fs::create_dir_all(root.join("tidewater"))?;
    put(
        root,
        "skills/oficio/SKILL.md",
        &skill("Use it to write or review fiction."),
    )?;
    put(
        root,
        "skills/oficio/references/rules.md",
        "Rule 5: two to four interventions.\n",
    )?;
    put(root, "skills/oficio/notes.txt", "plain notes\n")?;
    put(root, "skills/oficio/scripts/run.rb", "puts 'never run'\n")?;
    put(
        root,
        "skills/voz/SKILL.md",
        &skill("Use it to keep the author's voice."),
    )?;
    Ok(Fixture { space })
}

impl Fixture {
    fn skills(&self) -> Result<Skills, Box<dyn Error>> {
        let work = Directory::open(&self.space.path().join("tidewater"))?;
        Ok(Skills::open(&work)?)
    }

    fn mode(&self, name: &str, mode: SkillMode) -> Test {
        choose_mode(self.space.path(), &mut Store::default(), name, mode)?;
        Ok(())
    }
}

#[test]
fn a_name_in_other_letters_never_reaches_a_skill_the_disk_would_open() -> Test {
    let fixture = fixture()?;
    fixture.mode("voz", SkillMode::Never)?;
    choose_hidden(fixture.space.path(), &mut Store::default(), "oficio", true)?;
    put(
        fixture.space.path(),
        "skills/metricas-redes/SKILL.md",
        &skill("Social media."),
    )?;
    let skills = fixture.skills()?;
    for name in ["Voz", "VOZ", "Oficio", "OFICIO", "Metricas-Redes"] {
        let refused = skills.read(name, None, 0);
        assert_eq!(refused, Err(SkillError::NoSkill(name.to_owned())), "{name}");
    }
    choose_hidden(fixture.space.path(), &mut Store::default(), "oficio", false)?;
    fixture.mode("voz", SkillMode::WhenNeeded)?;
    let skills = fixture.skills()?;
    assert!(skills.read("oficio", None, 0).is_ok());
    assert!(skills.read("voz", None, 0).is_ok());
    assert_eq!(
        skills.read("Oficio", None, 0),
        Err(SkillError::NoSkill("Oficio".to_owned())),
        "a visible skill read with the wrong case is refused too"
    );
    Ok(())
}

/// Two skills whose names differ only in letter case, one in the space and one in the work.
fn same_name_in_two_cases(fixture: &Fixture) -> Test {
    let root = fixture.space.path();
    put(
        root,
        "skills/bocetos-privado/SKILL.md",
        &skill("The space's."),
    )?;
    put(
        root,
        "tidewater/.vivarium/agent/skills/Bocetos-Privado/SKILL.md",
        &skill("The work's."),
    )?;
    Ok(())
}

#[test]
fn skills_that_differ_only_in_case_are_one_listed_from_the_first_source() -> Test {
    let fixture = fixture()?;
    same_name_in_two_cases(&fixture)?;
    let skills = fixture.skills()?;
    let named: Vec<SkillInfo> = skills
        .all()
        .into_iter()
        .filter(|skill| skill.name.eq_ignore_ascii_case("bocetos-privado"))
        .collect();
    assert_eq!(named.len(), 1);
    assert_eq!(named[0].name, "Bocetos-Privado");
    assert_eq!(named[0].source, SkillSource::Work);
    Ok(())
}

#[test]
fn a_choice_for_a_name_in_other_letters_counts_and_the_listed_source_is_the_one_read() -> Test {
    let fixture = fixture()?;
    same_name_in_two_cases(&fixture)?;
    fixture.mode("bocetos-privado", SkillMode::Never)?;
    let skills = fixture.skills()?;
    assert_eq!(
        skills.read("Bocetos-Privado", None, 0),
        Err(SkillError::NoSkill("Bocetos-Privado".into()))
    );
    assert_eq!(
        skills.read("bocetos-privado", None, 0),
        Err(SkillError::NoSkill("bocetos-privado".into()))
    );
    assert!(
        skills
            .offered()
            .iter()
            .all(|skill| !skill.name.eq_ignore_ascii_case("bocetos-privado"))
    );
    Ok(())
}

#[test]
fn a_hidden_choice_in_other_letters_hides_and_an_explicit_show_reads_the_listed_source() -> Test {
    let fixture = fixture()?;
    same_name_in_two_cases(&fixture)?;
    choose_hidden(
        fixture.space.path(),
        &mut Store::default(),
        "bocetos-privado",
        true,
    )?;
    let skills = fixture.skills()?;
    assert!(
        skills.read("Bocetos-Privado", None, 0).is_err(),
        "hidden in other letters"
    );
    choose_hidden(
        fixture.space.path(),
        &mut Store::default(),
        "bocetos-privado",
        false,
    )?;
    let skills = fixture.skills()?;
    let page = skills.read("Bocetos-Privado", None, 0)?;
    assert!(page.text.contains("Read the scene twice."), "{}", page.text);
    Ok(())
}

#[test]
fn a_skill_is_read_from_the_source_it_was_listed_from_and_a_folder_without_a_manifest_is_not_listed()
-> Test {
    let fixture = fixture()?;
    let root = fixture.space.path();
    put(
        root,
        "tidewater/.vivarium/agent/skills/oficio/SKILL.md",
        "---\ndescription: \"The work's own.\"\n---\n\nWork method.\n",
    )?;
    put(
        root,
        "tidewater/.vivarium/agent/skills/vacia/notes.md",
        "no manifest\n",
    )?;
    put(root, "skills/sola/notes.md", "no manifest either\n")?;
    let skills = fixture.skills()?;
    assert!(
        skills
            .read("oficio", None, 0)?
            .text
            .contains("Work method.")
    );
    assert!(
        skills
            .read("oficio", Some("references/rules.md"), 0)
            .is_err(),
        "the work's folder has no such file; the space's is never tried"
    );
    let names: Vec<String> = skills.all().into_iter().map(|skill| skill.name).collect();
    assert!(
        !names.iter().any(|name| name == "vacia" || name == "sola"),
        "{names:?}"
    );
    Ok(())
}

#[test]
fn a_skill_is_read_whole_and_so_are_its_text_files() -> Test {
    let fixture = fixture()?;
    let skills = fixture.skills()?;
    assert!(
        skills
            .read("oficio", None, 0)?
            .text
            .contains("Read the scene twice.")
    );
    let reference = skills.read("oficio", Some("references/rules.md"), 0)?;
    assert_eq!(reference.text, "Rule 5: two to four interventions.\n");
    assert_eq!(reference.skill, "oficio");
    assert_eq!(
        skills.read("oficio", Some("notes.txt"), 0)?.text,
        "plain notes\n"
    );
    Ok(())
}

#[test]
fn a_path_that_leaves_the_skill_or_is_not_a_plain_relative_name_is_refused() -> Test {
    let fixture = fixture()?;
    put(fixture.space.path(), "secret.md", "outside\n")?;
    let skills = fixture.skills()?;
    for path in [
        "/etc/passwd",
        "/private/tmp/x.md",
        "../voz/SKILL.md",
        "references/../../voz/SKILL.md",
        "../../secret.md",
        "./SKILL.md",
        "references/./rules.md",
        "references\\rules.md",
        "references//../rules.md",
        ".hidden.md",
        "references/.git/x.md",
        "",
        "references/",
        "SKILL.md\0.txt",
    ] {
        let error = skills.read("oficio", Some(path), 0).err();
        assert!(
            matches!(
                error,
                Some(SkillError::BadPath | SkillError::NotText | SkillError::Missing)
            ),
            "{path:?} was served: {error:?}"
        );
    }
    for name in [
        "..", ".", "../voz", "/voz", "voz/..", "voz/", "a/b", ".voz", "", "voz\\x",
    ] {
        assert!(
            matches!(skills.read(name, None, 0), Err(SkillError::NoSkill(_))),
            "{name:?} named a skill"
        );
    }
    Ok(())
}

/// Links that point out of a skill, into another folder and inside the same skill.
fn plant_links(root: &Path, outside: &Path) -> Test {
    put(outside, "secret.md", "outside\n")?;
    put(outside, "folder/SKILL.md", &skill("An outside skill."))?;
    let links = [
        (outside.join("secret.md"), "skills/oficio/references/out.md"),
        (outside.join("folder"), "skills/oficio/linked"),
        (outside.join("folder"), "skills/linked-skill"),
        ("rules.md".into(), "skills/oficio/references/inside.md"),
        (outside.join("secret.md"), "skills/voz/references"),
    ];
    for (target, link) in links {
        symlink(target, root.join(link))?;
    }
    Ok(())
}

#[test]
fn a_link_is_never_followed_out_of_the_skill_or_inside_it() -> Test {
    let fixture = fixture()?;
    let outside = tempfile::tempdir()?;
    plant_links(fixture.space.path(), outside.path())?;
    assert_links_refused(&fixture.skills()?)
}

fn assert_links_refused(skills: &Skills) -> Test {
    for path in [
        "references/out.md",
        "linked/SKILL.md",
        "references/inside.md",
    ] {
        assert_eq!(
            skills.read("oficio", Some(path), 0).err(),
            Some(SkillError::Missing),
            "{path}"
        );
    }
    assert_eq!(
        skills.read("voz", Some("references/x.md"), 0).err(),
        Some(SkillError::Missing)
    );
    assert!(matches!(
        skills.read("linked-skill", None, 0),
        Err(SkillError::NoSkill(_))
    ));
    assert!(
        skills
            .all()
            .iter()
            .all(|skill| skill.name != "linked-skill")
    );
    Ok(())
}

#[test]
fn only_markdown_and_text_are_served_and_never_a_binary_or_a_script() -> Test {
    let fixture = fixture()?;
    let root = fixture.space.path();
    fs::write(
        root.join("skills/oficio/references/cover.png"),
        [0x89, b'P', b'N', b'G', 0],
    )?;
    fs::write(
        root.join("skills/oficio/references/binary.md"),
        [b'a', 0, b'b', 0xff, 0xfe],
    )?;
    fs::write(
        root.join("skills/oficio/references/latin.txt"),
        [b'c', 0xe9],
    )?;
    let skills = fixture.skills()?;
    for path in ["scripts/run.rb", "references/cover.png"] {
        assert_eq!(
            skills.read("oficio", Some(path), 0).err(),
            Some(SkillError::NotText),
            "{path}"
        );
    }
    for path in ["references/binary.md", "references/latin.txt"] {
        assert_eq!(
            skills.read("oficio", Some(path), 0).err(),
            Some(SkillError::NotText),
            "{path}"
        );
    }
    assert_eq!(
        skills.read("oficio", Some("references"), 0).err(),
        Some(SkillError::NotText)
    );
    Ok(())
}

#[test]
fn a_skill_set_to_never_is_hidden_and_refused_as_if_it_were_not_there() -> Test {
    let fixture = fixture()?;
    fixture.mode("voz", SkillMode::Never)?;
    let skills = fixture.skills()?;
    assert_eq!(
        skills.read("voz", None, 0).err(),
        Some(SkillError::NoSkill("voz".into()))
    );
    assert!(skills.read("voz", Some("SKILL.md"), 0).is_err());
    assert_eq!(
        skills
            .offered()
            .iter()
            .map(|skill| skill.name.as_str())
            .collect::<Vec<_>>(),
        ["oficio"]
    );
    assert!(!skills.index(1_500).text.contains("voz"));
    let listed = skills.all();
    assert_eq!(
        listed
            .iter()
            .find(|skill| skill.name == "voz")
            .map(|skill| skill.mode),
        Some(SkillMode::Never)
    );
    assert!(skills.read("oficio", None, 0).is_ok());
    Ok(())
}

#[test]
fn the_works_own_skill_wins_and_its_folder_is_never_created() -> Test {
    let fixture = fixture()?;
    let root = fixture.space.path();
    let own = root.join("tidewater/.vivarium/agent/skills");
    assert!(!own.exists());
    let skills = fixture.skills()?;
    assert_eq!(
        skills
            .all()
            .iter()
            .map(|skill| skill.source)
            .collect::<Vec<_>>(),
        [SkillSource::Space, SkillSource::Space]
    );
    assert!(skills.read("oficio", None, 0).is_ok());
    assert!(!own.exists(), "reading made the work's folder");
    put(&own, "oficio/SKILL.md", &skill("The work's own method."))?;
    put(&own, "solo/SKILL.md", &skill("Only this work has it."))?;
    let skills = fixture.skills()?;
    assert!(
        skills
            .read("oficio", None, 0)?
            .text
            .contains("The work's own method.")
    );
    assert!(
        skills
            .read("oficio", Some("references/rules.md"), 0)
            .is_err(),
        "the space's file is not the work's"
    );
    let sources: Vec<_> = skills
        .all()
        .into_iter()
        .map(|skill| (skill.name, skill.source))
        .collect();
    assert_eq!(
        sources,
        [
            ("oficio".to_owned(), SkillSource::Work),
            ("solo".to_owned(), SkillSource::Work),
            ("voz".to_owned(), SkillSource::Space),
        ]
    );
    Ok(())
}

const NOTE: &str = "\n\n[Truncated: bytes ";

/// Every part of the file, read the way the notes say: each from the offset the last one gave.
fn read_in_parts(skills: &Skills, path: &str) -> Result<String, Box<dyn Error>> {
    let mut whole = String::new();
    let mut at = 0;
    loop {
        let part = skills.read("oficio", Some(path), at)?.text;
        let Some(cut) = part.find(NOTE) else {
            whole.push_str(&part);
            return Ok(whole);
        };
        let next: usize = part[cut..]
            .split("offset ")
            .nth(1)
            .and_then(|rest| rest.split(' ').next())
            .ok_or("no offset")?
            .parse()?;
        assert_eq!(next, at + cut, "the note names where the part ends");
        whole.push_str(&part[..cut]);
        at = next;
    }
}

#[test]
fn a_long_file_comes_in_parts_that_say_where_to_go_on() -> Test {
    let fixture = fixture()?;
    let long = "áéíóú ".repeat(RESPONSE_LIMIT / 4);
    put(
        fixture.space.path(),
        "skills/oficio/references/long.md",
        &long,
    )?;
    let skills = fixture.skills()?;
    let first = skills.read("oficio", Some("references/long.md"), 0)?.text;
    assert!(first.find(NOTE).is_some_and(|cut| cut <= RESPONSE_LIMIT));
    assert_eq!(read_in_parts(&skills, "references/long.md")?, long);
    let beyond = skills.read("oficio", Some("references/long.md"), 10 * long.len())?;
    assert_eq!(beyond.text, "");
    Ok(())
}

#[test]
fn a_short_file_has_no_note_and_a_huge_one_is_refused() -> Test {
    let fixture = fixture()?;
    assert!(
        !fixture
            .skills()?
            .read("oficio", None, 0)?
            .text
            .contains("Truncated")
    );
    let huge = "a".repeat(usize::try_from(FILE_LIMIT)? + 1);
    put(
        fixture.space.path(),
        "skills/oficio/references/huge.md",
        &huge,
    )?;
    assert_eq!(
        fixture
            .skills()?
            .read("oficio", Some("references/huge.md"), 0)
            .err(),
        Some(SkillError::TooLarge)
    );
    Ok(())
}

#[test]
fn the_listing_takes_the_description_from_the_front_matter() -> Test {
    let fixture = fixture()?;
    put(
        fixture.space.path(),
        "skills/folded/SKILL.md",
        "---\nname: folded\ndescription: >\n  First line\n  second line.\n---\nBody\n",
    )?;
    put(
        fixture.space.path(),
        "skills/bare/SKILL.md",
        "# No front matter\n",
    )?;
    fs::create_dir_all(fixture.space.path().join("skills/empty"))?;
    let listed = fixture.skills()?.all();
    let by = |name: &str| listed.iter().find(|skill| skill.name == name);
    assert_eq!(
        by("folded").map(|skill| skill.description.as_str()),
        Some("First line second line.")
    );
    assert_eq!(by("bare").map(|skill| skill.description.as_str()), Some(""));
    assert!(
        by("empty").is_none(),
        "a folder without SKILL.md is not a skill"
    );
    assert_eq!(
        by("oficio").map(|skill| skill.mode),
        Some(SkillMode::WhenNeeded)
    );
    Ok(())
}

#[test]
fn the_prompt_indexes_the_skills_asks_for_the_always_ones_and_stays_short() -> Test {
    let fixture = fixture()?;
    let prompt = fixture.skills()?.index(1_500).text;
    assert!(prompt.contains("read_skill") && prompt.contains("which skills you used"));
    assert!(prompt.contains("\n- oficio: Use it to write or review fiction."));
    assert!(prompt.contains("\n- voz: Use it to keep the author's voice."));
    assert!(!prompt.contains("At the start of this turn"));
    fixture.mode("voz", SkillMode::Always)?;
    let prompt = fixture.skills()?.index(1_500).text;
    assert!(prompt.contains("At the start of this turn, read these with read_skill: voz."));
    assert!(
        prompt.contains("\n- voz:"),
        "an always skill is still in the index"
    );
    for number in 0..40 {
        put(
            fixture.space.path(),
            &format!("skills/extra-{number:02}/SKILL.md"),
            &skill(&"describes a long method ".repeat(20)),
        )?;
    }
    let prompt = fixture.skills()?.index(1_500).text;
    assert!(
        prompt.chars().count() <= 1_500 + 40,
        "{}",
        prompt.chars().count()
    );
    assert!(prompt.contains("more: list_skills"));
    assert!(prompt.contains('…'));
    Ok(())
}

#[test]
fn an_index_that_leaves_skills_out_says_so_and_knows_its_full_size() -> Test {
    let fixture = fixture()?;
    for number in 0..40 {
        put(
            fixture.space.path(),
            &format!("skills/extra-{number:02}/SKILL.md"),
            &skill(&"describes a long method ".repeat(20)),
        )?;
    }
    let index = fixture.skills()?.index(1_500);
    assert!(index.cut, "the index says it left some skills out");
    assert!(
        index.full.chars().count() > 1_500,
        "and its full size is known"
    );
    assert!(!fixture.skills()?.index(usize::MAX).cut);
    Ok(())
}

#[test]
fn a_space_without_skills_adds_nothing_to_the_prompt() -> Test {
    let space = tempfile::tempdir()?;
    put(
        space.path(),
        "vivarium.yml",
        "vivarium: 1\nkind: author-space\n",
    )?;
    fs::create_dir_all(space.path().join("tidewater"))?;
    let work = Directory::open(&space.path().join("tidewater"))?;
    let skills = Skills::open(&work)?;
    assert_eq!(skills.index(1_500).text, "");
    assert!(skills.all().is_empty());
    assert!(matches!(
        skills.read("oficio", None, 0),
        Err(SkillError::NoSkill(_))
    ));
    Ok(())
}

/// The `skills` entry of the space's settings, as the file holds it.
fn kept(root: &Path) -> Result<serde_json::Value, Box<dyn Error>> {
    let saved: serde_json::Value =
        serde_json::from_slice(&fs::read(root.join(".vivarium/space.json"))?)?;
    Ok(saved
        .get("skills")
        .cloned()
        .unwrap_or(serde_json::Value::Null))
}

#[test]
fn the_modes_are_kept_in_the_space_settings_and_the_default_is_not() -> Test {
    let fixture = fixture()?;
    let root = fixture.space.path();
    fixture.mode("oficio", SkillMode::Always)?;
    fixture.mode("voz", SkillMode::Never)?;
    assert_eq!(
        kept(root)?,
        serde_json::json!({ "oficio": "always", "voz": "never" })
    );
    fixture.mode("voz", SkillMode::WhenNeeded)?;
    assert_eq!(kept(root)?, serde_json::json!({ "oficio": "always" }));
    fixture.mode("oficio", SkillMode::WhenNeeded)?;
    assert_eq!(
        kept(root)?,
        serde_json::Value::Null,
        "the default is not written"
    );
    assert!(
        Skills::in_space(root)?
            .all()
            .iter()
            .all(|skill| skill.mode == SkillMode::WhenNeeded)
    );
    Ok(())
}

#[test]
fn choosing_a_mode_writes_nothing_inside_the_skills() -> Test {
    let fixture = fixture()?;
    let before = snapshot_of(&fixture.space.path().join("skills"))?;
    fixture.mode("oficio", SkillMode::Always)?;
    fixture.mode("voz", SkillMode::Never)?;
    assert_eq!(snapshot_of(&fixture.space.path().join("skills"))?, before);
    Ok(())
}

/// Every file below `folder` with its bytes, by path.
fn snapshot_of(folder: &Path) -> Result<BTreeMap<std::path::PathBuf, Vec<u8>>, Box<dyn Error>> {
    let mut found = BTreeMap::new();
    let mut pending = vec![folder.to_path_buf()];
    while let Some(next) = pending.pop() {
        for entry in fs::read_dir(next)? {
            let path = entry?.path();
            if path.is_dir() {
                pending.push(path);
            } else {
                found.insert(path.clone(), fs::read(path)?);
            }
        }
    }
    Ok(found)
}

#[test]
fn a_mode_for_a_skill_the_space_does_not_have_is_refused() -> Test {
    let fixture = fixture()?;
    for name in ["nada", "../oficio", ""] {
        assert!(fixture.mode(name, SkillMode::Never).is_err(), "{name:?}");
    }
    assert!(!fixture.space.path().join(".vivarium/space.json").exists());
    Ok(())
}

#[test]
fn a_mode_is_kept_beside_the_other_settings() -> Test {
    let fixture = fixture()?;
    put(
        fixture.space.path(),
        ".vivarium/space.json",
        "{\"models\":{\"chat\":\"claude\"},\"x-other\":1}",
    )?;
    fixture.mode("voz", SkillMode::Always)?;
    let saved: serde_json::Value = serde_json::from_slice(&fs::read(
        fixture.space.path().join(".vivarium/space.json"),
    )?)?;
    assert_eq!(saved["models"]["chat"], "claude");
    assert_eq!(saved["x-other"], 1);
    assert_eq!(saved["skills"]["voz"], "always");
    Ok(())
}

#[test]
fn settings_that_cannot_be_read_hide_every_skill_instead_of_offering_them() -> Test {
    let fixture = fixture()?;
    put(fixture.space.path(), ".vivarium/space.json", "{ not json")?;
    assert!(fixture.skills().is_err());
    Ok(())
}

fn with_guides(fixture: &Fixture) -> Test {
    let root = fixture.space.path();
    put(
        root,
        "escritura/guia-narrativa.md",
        "# Guía de narrativa\n\nCómo cierro una escena.\n",
    )?;
    put(
        root,
        "escritura/recursos.md",
        "---\ndescription: \"Recursos de revisión\"\n---\n\nLista.\n",
    )?;
    put(root, "escritura/notas.txt", "not a guide\n")?;
    put(root, "escritura/.oculta.md", "hidden\n")?;
    put(
        root,
        "origen.md",
        "# Origen\n\nDe dónde sale cada archivo.\n",
    )?;
    put(root, "AGENTS.md", "# Ria\n\nFor other agents.\n")?;
    put(root, "marca/guia.md", "# Marca\n")?;
    Ok(())
}

#[test]
fn the_guides_of_the_craft_are_listed_beside_the_skills_and_read_whole() -> Test {
    let fixture = fixture()?;
    with_guides(&fixture)?;
    let skills = fixture.skills()?;
    let listed: Vec<(String, SkillKind)> = skills
        .all()
        .into_iter()
        .map(|skill| (skill.name, skill.kind))
        .collect();
    assert_eq!(
        listed,
        [
            ("oficio".to_owned(), SkillKind::Skill),
            ("voz".to_owned(), SkillKind::Skill),
            ("escritura/guia-narrativa".to_owned(), SkillKind::Guide),
            ("escritura/recursos".to_owned(), SkillKind::Guide),
            ("origen".to_owned(), SkillKind::Guide),
        ]
    );
    let guide = skills
        .all()
        .into_iter()
        .find(|skill| skill.name == "escritura/recursos");
    assert_eq!(
        guide.map(|guide| guide.description).as_deref(),
        Some("Recursos de revisión")
    );
    assert!(
        skills
            .read("escritura/guia-narrativa", None, 0)?
            .text
            .contains("Cómo cierro una escena.")
    );
    assert!(
        skills
            .read("origen", None, 0)?
            .text
            .contains("De dónde sale")
    );
    Ok(())
}

#[test]
fn a_guide_takes_no_path_and_nothing_outside_the_guides_is_served() -> Test {
    let fixture = fixture()?;
    with_guides(&fixture)?;
    let skills = fixture.skills()?;
    assert_eq!(
        skills.read("origen", Some("../AGENTS.md"), 0).err(),
        Some(SkillError::BadPath)
    );
    for name in [
        "AGENTS",
        "AGENTS.md",
        "marca/guia",
        "escritura/notas",
        "escritura/.oculta",
        "escritura/../AGENTS",
        "escritura/../marca/guia",
        "../AGENTS",
        "/AGENTS",
    ] {
        assert!(
            matches!(skills.read(name, None, 0), Err(SkillError::NoSkill(_))),
            "{name} was served"
        );
    }
    assert!(
        skills
            .all()
            .iter()
            .all(|skill| !skill.name.contains("AGENTS") && !skill.name.contains("marca"))
    );
    Ok(())
}

#[test]
fn a_guide_that_is_a_link_is_not_followed() -> Test {
    let fixture = fixture()?;
    with_guides(&fixture)?;
    put(fixture.space.path(), "afuera.md", "outside\n")?;
    symlink(
        fixture.space.path().join("afuera.md"),
        fixture.space.path().join("escritura/enlace.md"),
    )?;
    let skills = fixture.skills()?;
    assert!(
        skills
            .all()
            .iter()
            .all(|skill| skill.name != "escritura/enlace")
    );
    assert!(skills.read("escritura/enlace", None, 0).is_err());
    Ok(())
}

#[test]
fn a_guide_has_the_same_modes_as_a_skill() -> Test {
    let fixture = fixture()?;
    with_guides(&fixture)?;
    fixture.mode("escritura/guia-narrativa", SkillMode::Always)?;
    fixture.mode("origen", SkillMode::Never)?;
    let skills = fixture.skills()?;
    let mode = |name: &str| {
        skills
            .all()
            .into_iter()
            .find(|skill| skill.name == name)
            .map(|skill| skill.mode)
    };
    assert_eq!(mode("escritura/guia-narrativa"), Some(SkillMode::Always));
    assert_eq!(mode("origen"), Some(SkillMode::Never));
    assert!(matches!(
        skills.read("origen", None, 0),
        Err(SkillError::NoSkill(_))
    ));
    assert!(skills.offered().iter().all(|skill| skill.name != "origen"));
    let prompt = skills.index(1_500).text;
    assert!(
        prompt.contains("read these with read_skill: escritura/guia-narrativa"),
        "{prompt}"
    );
    assert!(
        fixture
            .mode("escritura/no-existe", SkillMode::Always)
            .is_err()
    );
    Ok(())
}

#[test]
fn bringing_a_folder_in_does_not_move_a_guide() -> Test {
    // The guides are read where they are: choosing a mode writes only the space's settings.
    let fixture = fixture()?;
    with_guides(&fixture)?;
    let before = fs::read(fixture.space.path().join("escritura/guia-narrativa.md"))?;
    fixture.mode("escritura/guia-narrativa", SkillMode::Always)?;
    assert_eq!(
        fs::read(fixture.space.path().join("escritura/guia-narrativa.md"))?,
        before
    );
    Ok(())
}

#[test]
fn a_guide_is_summed_up_by_its_first_sentence_not_by_its_byline() -> Test {
    let text = "# El oficio\n\n14 de noviembre de 2026 · Olga\n\n## Cómo usar\n\nEste compendio reúne los criterios de revisión.\n";
    assert_eq!(
        summary(text),
        "Este compendio reúne los criterios de revisión."
    );
    Ok(())
}

/// A space of the size of the author's: five skills and five guides with long summaries.
#[test]
fn a_space_with_many_guides_keeps_its_index_inside_the_cap() -> Test {
    let fixture = fixture()?;
    let root = fixture.space.path();
    let long = "Informe para revisar los borradores de la obra, pedido tras leer un episodio y encontrarlo denso. No guarda decisiones: los criterios se apuntan en el registro.";
    for name in [
        "bocetos-del-espacio",
        "continuidad-del-espacio",
        "correccion-estilo-espanol",
    ] {
        put(root, &format!("skills/{name}/SKILL.md"), &skill(long))?;
    }
    for name in [
        "compendio-el-oficio-de-escribir",
        "escenas-prueba-ciega",
        "explicar-recordar-y-secundarios",
        "recursos-de-revision",
    ] {
        put(
            root,
            &format!("escritura/{name}.md"),
            &format!("# T\n\n{long}\n"),
        )?;
    }
    put(root, "origen.md", &format!("# O\n\n{long}\n"))?;
    let index = fixture.skills()?.index(1500);
    assert!(!index.cut, "nothing is left out");
    assert!(
        index.full.chars().count() <= 1500,
        "{}",
        index.full.chars().count()
    );
    assert!(
        index
            .full
            .contains("escritura/recursos-de-revision: Informe para revisar")
    );
    Ok(())
}

#[test]
fn a_skill_read_while_it_is_saved_is_still_on_offer() -> Test {
    let fixture = fixture()?;
    let skills = fixture.skills()?;
    let work = Directory::open(&fixture.space.path().join("tidewater"))?;
    let space = Directory::open(fixture.space.path())?;
    let manifest = Path::new("skills/voz").join(MANIFEST);
    let base = store::hash(skill("Use it to keep the author's voice.").as_bytes());

    let offered = store::read_mid_save(
        move || {
            skills
                .offered()
                .into_iter()
                .map(|skill| skill.name)
                .collect::<Vec<_>>()
        },
        || {
            let _files = store::review::lock_at(&work)?;
            Store::default().write_inside(&space, &manifest, b"# Voice\n", &base)?;
            Ok(())
        },
    )?;
    assert_eq!(offered, ["oficio", "voz"]);
    Ok(())
}

#[test]
fn a_guide_saved_while_they_are_listed_is_still_on_offer() -> Test {
    let fixture = fixture()?;
    put(fixture.space.path(), "escritura/guia.md", "# Guía\n")?;
    let skills = fixture.skills()?;
    let space = Directory::open(fixture.space.path())?;
    let base = store::hash("# Guía\n".as_bytes());

    let guides = store::read_mid_save(
        move || {
            skills
                .guides()
                .into_iter()
                .map(|guide| guide.name)
                .collect::<Vec<_>>()
        },
        || {
            let _files = store::review::lock_at(&space)?;
            let guide = Path::new("escritura/guia.md");
            Store::default().write_inside(&space, guide, b"# Voz\n", &base)?;
            Ok(())
        },
    )?;
    assert_eq!(guides, ["escritura/guia"]);
    Ok(())
}

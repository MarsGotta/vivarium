//! What a second look at a brought-in folder asked for: the originals of the whole space in its own archive and
//! the links to them, the links of every file of hers, the map of where things are, the sections of a file of
//! relationships, parts the guide lists, what is said of each character, proposals, texts in lines and titles.

use std::error::Error;

use super::migration_part_labels_tests::{EPISODE, GUIDE, converted, says};
use super::migration_real_tests::text;

type Test = Result<(), Box<dyn Error>>;

const VOICE: &str = "---\nname: voz-noria\ndescription: La voz de Noria\n---\n\n# La voz de Noria\n\nFrases cortas y sal.\n\n## Registro\n\n- **1 dic.** Primera prueba ciega.\n";

const LINKING_SKILL: &str = "# Otra\n\nLee [la voz](../voz-noria/SKILL.md), [su registro](../voz-noria/SKILL.md#registro) y [la guía](../../escritura/guia-narrativa.md#que-es).\n";

#[test]
fn the_originals_of_the_whole_space_go_to_its_own_archive_and_the_links_to_them_follow_the_units()
-> Test {
    let files = converted(&[
        ("skills/voz-noria/SKILL.md", VOICE),
        ("skills/otra/SKILL.md", LINKING_SKILL),
    ])?;
    for kept in [
        "archive/skills/voz-noria/SKILL.md",
        "archive/escritura/guia-narrativa.md",
    ] {
        assert!(files.contains_key(kept), "{kept} is in the space's archive");
    }
    assert!(
        !files
            .keys()
            .any(|path| path.starts_with("noria/archive/skills/"))
    );
    let skill = text(&files, "skills/otra/SKILL.md")?;
    assert!(
        says(
            &skill,
            &[
                "(../../voice/current/narrative.md)",
                "(../../voice/log.md)",
                "(../../practice/narrative-guide.md#que-es)"
            ]
        ),
        "{skill}"
    );
    Ok(())
}

#[test]
fn every_markdown_file_of_the_space_follows_the_links_but_the_saved_versions_stay_as_they_are()
-> Test {
    let link = "Mira [a Lena](../noria/biblia/01-lena-vidal.md).\n";
    let files = converted(&[
        ("redes/plan.md", link),
        (
            "AGENTS.md",
            "Mira [a Lena](noria/biblia/01-lena-vidal.md) y [la carpeta](noria/grafo/).\n",
        ),
        ("output/versiones/a.md", link),
    ])?;
    assert!(text(&files, "redes/plan.md")?.contains("(../noria/roots/characters/lena-vidal.md)"));
    let agents = text(&files, "AGENTS.md")?;
    assert!(
        agents.contains("(noria/roots/characters/lena-vidal.md)")
            && agents.contains("(noria/archive/grafo)"),
        "{agents}"
    );
    assert_eq!(text(&files, "output/versiones/a.md")?, link);
    Ok(())
}

#[test]
fn a_map_in_spanish_says_where_every_original_is_now_and_goes_when_the_last_conversion_is_undone()
-> Test {
    let files = converted(&[])?;
    let map = text(&files, "archive/donde-esta-cada-cosa.md")?;
    assert!(
        says(
            &map,
            &[
                "# Dónde está cada cosa",
                "## noria/biblia",
                "| `noria/biblia/01-lena-vidal.md` | Raíz `noria/roots/characters/lena-vidal.md` | `noria/archive/biblia/01-lena-vidal.md` |",
                "| `escritura/guia-narrativa.md` | Práctica `practice/narrative-guide.md` | `archive/escritura/guia-narrativa.md` |",
            ]
        ),
        "{map}"
    );
    Ok(())
}

const RELATIONS: &str = "# Relaciones\n\n## Cómo usarla\n\nLéelo antes de escribir.\n\n## Lena y Marta\n\nUn par de nivel dos.\n\n## Las parejas\n\n### Lena y Saúl\n\nHermanos.\n\n### Los del puerto y los demás\n\nUn grupo que nadie conoce.\n\n## Cuando se juntan más de dos\n\n| Trío | Qué pasa |\n| --- | --- |\n| Lena, Marta y Saúl | La barca |\n";

#[test]
fn no_section_of_the_file_of_relationships_is_lost_but_the_ones_about_the_document() -> Test {
    let files = converted(&[("noria/biblia/12-relaciones.md", RELATIONS)])?;
    let pair = text(&files, "noria/roots/relationships/lena-y-marta.md")?;
    assert!(pair.contains("Un par de nivel dos."), "{pair}");
    assert!(text(&files, "noria/roots/relationships/lena-y-saul.md")?.contains("Hermanos."));
    assert!(
        text(
            &files,
            "noria/roots/references/los-del-puerto-y-los-demas.md"
        )?
        .contains("Un grupo que nadie conoce.")
    );
    assert!(
        text(
            &files,
            "noria/roots/references/cuando-se-juntan-mas-de-dos.md"
        )?
        .contains("La barca")
    );
    let all: String = files
        .iter()
        .filter(|(path, _)| path.starts_with("noria/roots/"))
        .map(|(_, bytes)| String::from_utf8_lossy(bytes).into_owned())
        .collect();
    assert!(!all.contains("Léelo antes de escribir."));
    Ok(())
}

#[test]
fn the_parts_the_guide_lists_and_the_manuscript_does_not_have_are_empty_drafts_in_their_place()
-> Test {
    let episode = format!("{EPISODE}\n## Capítulo 3 · Rosa\n\nRosa abre la puerta.\n");
    let guide = format!(
        "{GUIDE}| Capítulo 3 (I) | 1 · La llegada | Lena Vidal | borrador | 20 dic 2026 | |\n| Capítulo 3 (II) | 1 · La llegada | Marta Beltrán | borrador | 21 dic 2026 | |\n| Capítulo 3 (III) | 1 · La llegada | Marta Beltrán | borrador | 22 dic 2026 | |\n"
    );
    let files = converted(&[
        ("noria/manuscrito/ep1-la-llegada.md", &episode),
        ("noria/manuscrito/00-guia-y-estado.md", &guide),
    ])?;
    let second = text(&files, "noria/branches/ep1-la-llegada/ch-03-rosa/part-2.md")?;
    assert!(
        says(
            &second,
            &[
                "status: draft",
                "x-vivarium-order: 2",
                "x-vivarium-planned: 2026-12-21",
                "marta-beltran.md"
            ]
        ),
        "{second}"
    );
    let third = text(&files, "noria/branches/ep1-la-llegada/ch-03-rosa/part-3.md")?;
    assert!(third.contains("x-vivarium-planned: 2026-12-22"));
    assert!(
        text(&files, "noria/branches/ep1-la-llegada/ch-03-rosa/part-1.md")?
            .contains("Rosa abre la puerta.")
    );
    Ok(())
}

const CAST: &str = "# Reparto\n\n## Lena Vidal\n\nPatrona.\n\n## Saúl Roca\n\nSu hermano.\n\n## Lo que ha hecho cada uno\n<!-- vivarium: referencia -->\n\nIntro de la tabla.\n\n| Personaje | En lo publicado |\n| --- | --- |\n| Lena | Sube al muelle |\n| Saúl | Llega de noche |\n| El pueblo | Mira |\n\n## Cómo reacciona cada uno\n<!-- vivarium: referencia -->\n\n### Del pasado a la escena\n\n#### Lena Vidal en escena\n\nCalla primero.\n\n#### Saúl Roca en escena\n\nMira el mar.\n\n#### Las gaviotas\n\nGritan.\n";

#[test]
fn what_a_reference_says_of_each_character_goes_to_the_character_and_the_reference_keeps_the_rest()
-> Test {
    let files = converted(&[("noria/biblia/08-reparto.md", CAST)])?;
    let lena = text(&files, "noria/roots/characters/lena-vidal.md")?;
    assert!(
        says(
            &lena,
            &[
                "## Lo que ha hecho cada uno",
                "**En lo publicado.** Sube al muelle",
                "## Cómo reacciona cada uno",
                "Calla primero."
            ]
        ),
        "{lena}"
    );
    let saul = text(&files, "noria/roots/characters/saul-roca.md")?;
    assert!(saul.contains("**En lo publicado.** Llega de noche"));
    let table = text(&files, "noria/roots/references/lo-que-ha-hecho-cada-uno.md")?;
    assert!(says(
        &table,
        &[
            "Intro de la tabla.",
            "El pueblo | Mira",
            "../characters/lena-vidal.md#lo-que-ha-hecho-cada-uno"
        ]
    ));
    assert!(!table.contains("Sube al muelle"));
    Ok(())
}

#[test]
fn a_decision_marked_as_a_proposal_comes_in_as_one() -> Test {
    let guide = "# Noria: manuscrito\n\n## Reglas ya decididas\n\n| Regla | Decisión |\n| --- | --- |\n| El ensayo | No sale entera (propuesta) |\n| Agua | Motivo de firma |\n";
    let files = converted(&[("noria/manuscrito/00-guia-y-estado.md", guide)])?;
    assert!(
        text(&files, "noria/notebook/decisions/el-ensayo.md")?
            .contains("x-vivarium-state: propuesta")
    );
    assert!(
        text(&files, "noria/notebook/decisions/agua.md")?.contains("x-vivarium-state: decidida")
    );
    Ok(())
}

#[test]
fn a_reference_is_named_by_its_title_then_its_first_heading_then_its_file() -> Test {
    let files = converted(&[
        (
            "noria/con-titulo.md",
            "---\ntitle: Uno\n---\n\n# Dos\n\nTexto.\n",
        ),
        ("noria/con-encabezado.md", "# Tres\n\nTexto.\n"),
        ("noria/sin-nada.md", "Solo texto.\n"),
    ])?;
    for name in ["uno", "tres", "sin-nada"] {
        assert!(
            files.contains_key(&format!("noria/roots/references/{name}.md")),
            "{name}"
        );
    }
    Ok(())
}

use super::{OutlineNode, outline_links, plan_excerpt, word_count};

/// Two episodes of two chapters each, as the Tidewater work has them: chapters count through the work, parts
/// inside their chapter, and each episode opens with an eve known by its title.
fn tree() -> Vec<OutlineNode> {
    let mut nodes = Vec::new();
    let mut add = |noun: &str,
                   number: Option<u32>,
                   by_siblings: bool,
                   title: Option<&str>,
                   parent: Option<usize>| {
        nodes.push(OutlineNode {
            noun: noun.to_owned(),
            number,
            by_siblings,
            title: title.map(str::to_owned),
            parent,
        });
        nodes.len() - 1
    };
    let mut chapter = 0;
    for (episode, title, eve) in [
        (1, "La noche del baile", "Lev"),
        (2, "Santa Clarisa", "Lucinda"),
    ] {
        let ep = add("episodio", Some(episode), false, Some(title), None);
        add("víspera", None, false, Some(eve), Some(ep));
        for who in ["Edith", "Aida"] {
            chapter += 1;
            let ch = add("capítulo", Some(chapter), false, Some(who), Some(ep));
            add("parte", Some(1), true, None, Some(ch));
            add("parte", Some(2), true, None, Some(ch));
        }
    }
    nodes
}

const EPISODE_1: usize = 0;
const EPISODE_2: usize = 8;
const CHAPTER_3: usize = 10;
const CHAPTER_3_PART_2: usize = 12;
const CHAPTER_4: usize = 13;
const CHAPTER_1: usize = 2;

/// What each link shows and the branch it names.
fn links(text: &str) -> Vec<(String, usize)> {
    let units: Vec<u16> = text.encode_utf16().collect();
    outline_links(text, &tree())
        .into_iter()
        .map(|link| {
            (
                String::from_utf16_lossy(&units[link.start..link.end]),
                link.target,
            )
        })
        .collect()
}

fn one(text: &str) -> Option<usize> {
    match links(text).as_slice() {
        [(_, target)] => Some(*target),
        _ => None,
    }
}

#[test]
fn a_noun_and_a_number_name_the_branch_that_has_them() {
    assert_eq!(one("Pasa en el capítulo 3."), Some(CHAPTER_3));
    assert_eq!(one("Capítulo 4 cierra el episodio."), Some(CHAPTER_4));
    assert_eq!(one("Mira el episodio 2."), Some(EPISODE_2));
    assert_eq!(links("Mira el episodio 2.")[0].0, "episodio 2");
}

#[test]
fn a_number_no_branch_has_is_left_plain() {
    assert!(links("Algo pasa en el capítulo 9 y en el episodio 7.").is_empty());
}

#[test]
fn the_noun_may_be_written_in_any_case() {
    assert_eq!(one("EPISODIO 1"), Some(EPISODE_1));
}

#[test]
fn a_part_alone_is_plain_when_every_chapter_has_one() {
    assert!(links("La parte II lo cuenta; en la parte (I) se calla.").is_empty());
}

#[test]
fn a_part_said_with_what_it_sits_in_names_that_part() {
    assert_eq!(
        one("Lo dice la Parte (II) del capítulo 3."),
        Some(CHAPTER_3_PART_2)
    );
    assert_eq!(
        links("la parte II del capítulo 3")[0].0,
        "parte II del capítulo 3"
    );
    assert!(links("la parte II del capítulo 9").is_empty());
}

#[test]
fn a_chapter_number_and_its_part_in_parentheses_name_the_part() {
    assert_eq!(one("En 3 (II) ella lo sabe."), Some(CHAPTER_3_PART_2));
    assert_eq!(links("En 3 (II) ella lo sabe.")[0].0, "3 (II)");
    assert_eq!(one("Mira capítulo 3 (II)."), Some(CHAPTER_3_PART_2));
}

#[test]
fn both_parts_of_a_chapter_name_the_chapter() {
    assert_eq!(one("Entre 4 (I y II) pasa todo."), Some(CHAPTER_4));
    assert_eq!(links("Entre 4 (I y II) pasa todo.")[0].0, "4 (I y II)");
}

#[test]
fn a_number_and_a_part_that_do_not_exist_are_left_plain() {
    assert!(links("En 3 (III) y en 9 (I) no.").is_empty());
}

#[test]
fn a_title_between_quotes_names_its_branch_and_only_the_title_is_linked() {
    let found = links("Se oye en «Santa Clarisa» antes de la víspera.");
    assert_eq!(found, vec![("Santa Clarisa".to_owned(), EPISODE_2)]);
}

#[test]
fn a_title_of_two_words_stands_alone_and_one_word_does_not() {
    assert_eq!(one("Vuelve a la noche del baile?"), None);
    assert_eq!(one("Vuelve a La noche del baile."), Some(EPISODE_1));
    assert!(links("Edith lo dice y Lev calla.").is_empty());
    assert_eq!(one("Dice «Lev» y se va."), Some(1));
    assert_eq!(one("Dice «Edith» y se va."), None);
}

#[test]
fn a_title_that_two_branches_share_is_left_plain() {
    let mut nodes = tree();
    nodes[CHAPTER_1].title = Some("Santa Clarisa".to_owned());
    assert!(outline_links("Va a «Santa Clarisa».", &nodes).is_empty());
}

#[test]
fn a_reference_goes_on_over_the_title_that_follows_it() {
    assert_eq!(
        links("Episodio 2 · Santa Clarisa"),
        vec![("Episodio 2 · Santa Clarisa".to_owned(), EPISODE_2)]
    );
    assert_eq!(
        links("Episodio 2 · Otra cosa"),
        vec![("Episodio 2".to_owned(), EPISODE_2)]
    );
}

#[test]
fn a_number_inside_a_longer_word_or_number_is_not_a_reference() {
    assert!(links("capítulos 3, capitulo3 y capítulo 31 y 13 (II) y 2004 (II)").is_empty());
}

#[test]
fn offsets_count_utf16_code_units() {
    let text = "😀 Mira el capítulo 3.";
    let found = outline_links(text, &tree());
    assert_eq!(found.len(), 1);
    // The emoji takes two code units.
    assert_eq!(found[0].start, 2 + 1 + "Mira el ".chars().count());
    assert_eq!(found[0].end - found[0].start, "capítulo 3".chars().count());
}

#[test]
fn links_never_overlap_and_come_in_order() {
    let text = "Capítulo 3 (II), episodio 1 y «Santa Clarisa», luego 4 (I y II).";
    let found = outline_links(text, &tree());
    assert_eq!(found.len(), 4);
    assert!(found.windows(2).all(|pair| pair[0].end <= pair[1].start));
}

/// A de-identified outline in the shape of the author's: a reading list, a table of the episodes with
/// a column for each of the three units, and a section for each episode.
const OUTLINE: &str = "# Escaleta

*Tidewater* cuenta, en dos episodios y cuatro capítulos, cómo Nora recupera las cartas.

## Cómo leerla

- **La confianza de Iris.** En el capítulo 3 decide fiarse de ella antes de hablar con Theo.
- **Cada capítulo se corta** justo después de lo que cambia algo entre ellas.

| Episodio | Víspera | Capítulo de Iris | Capítulo de Nora |
| --- | --- | --- | --- |
| 1 | Va dentro del capítulo 1 (Lev) | 1 · La noche del baile · Iris | 2 · La noche del baile · Nora |

## Episodio 2 · Santa Clarisa

- **3 (I).** Nora lo dice. **3 (II).** Iris calla; mira la parte (II) del capítulo 4.
- Mira el capítulo 4, el capítulo 5 y el episodio 7.
";

#[test]
fn an_outline_in_the_authors_shape_links_what_the_tree_has_and_leaves_the_rest() {
    let found = links(OUTLINE);
    let shown: Vec<&str> = found.iter().map(|(text, _)| text.as_str()).collect();
    assert_eq!(
        shown,
        [
            "capítulo 3",
            "capítulo 1",
            "La noche del baile",
            "La noche del baile",
            "Episodio 2 · Santa Clarisa",
            "3 (I)",
            "3 (II)",
            "parte (II) del capítulo 4",
            "capítulo 4",
        ]
    );
}

/// The outline of the author's own work, read from where `VIVARIUM_REAL_OUTLINE` points, with its tree
/// in `VIVARIUM_REAL_TREE` as one line for each branch: `noun|number|by_siblings|title|parent`. The
/// text is the author's and never part of the repository: when the variables are not set, this checks nothing.
#[test]
fn the_authors_real_outline_resolves_what_it_can() {
    let (Ok(outline), Ok(tree)) = (
        std::env::var("VIVARIUM_REAL_OUTLINE"),
        std::env::var("VIVARIUM_REAL_TREE"),
    ) else {
        return;
    };
    let text = std::fs::read_to_string(outline).unwrap_or_default();
    let nodes: Vec<OutlineNode> = std::fs::read_to_string(tree)
        .unwrap_or_default()
        .lines()
        .map(|line| {
            let cells: Vec<&str> = line.split('|').collect();
            OutlineNode {
                noun: cells[0].to_owned(),
                number: cells[1].parse().ok(),
                by_siblings: cells[2] == "true",
                title: Some(cells[3].to_owned()).filter(|title| !title.is_empty()),
                parent: cells[4].parse().ok(),
            }
        })
        .collect();
    let found = outline_links(&text, &nodes);
    let units: Vec<u16> = text.encode_utf16().collect();
    for link in &found {
        eprintln!(
            "{} -> {}",
            String::from_utf16_lossy(&units[link.start..link.end]),
            link.target
        );
    }
    eprintln!("resolved {}", found.len());
    assert!(!found.is_empty());
}

#[test]
fn the_plan_excerpt_starts_under_the_heading_that_names_a_plan() {
    let body = "**Cuándo.** La primera semana.\n\n## Plan del episodio\n\nSale de la [Escaleta](../x.md#a). Es **planificación**.\n\n### Qué mueve\n\n- **Víspera.** Kelly cambia de lado.\n";
    assert_eq!(
        plan_excerpt(body).as_deref(),
        Some("Sale de la Escaleta. Es planificación. Víspera. Kelly cambia de lado.")
    );
}

#[test]
fn the_plan_excerpt_without_a_plan_heading_starts_at_the_first_line_and_is_cut_at_a_word() {
    let body = format!("{}\n", "palabra ".repeat(80));
    let excerpt = plan_excerpt(&body).unwrap_or_default();
    assert!(excerpt.ends_with('…') && excerpt.chars().count() <= 241);
    assert_eq!(plan_excerpt("# Solo un título\n\n"), None);
}

#[test]
fn words_are_counted_in_the_prose() {
    assert_eq!(
        word_count("Nora no suelta las cartas.\n\n* * *\n\n«Ya», dijo."),
        7
    );
    assert_eq!(word_count(""), 0);
}

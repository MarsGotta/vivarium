//! The data sheet a root's text opens with: a table or a list of «key: value» lines whose keys are the
//! names of the kit's fields («Edad: 18 años, último curso»). Pure text rules: the engine decides what
//! to do with the pairs.

/// A pair the text opens with: the key as the author wrote it and its value, without emphasis marks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SheetPair {
    pub key: String,
    pub value: String,
}

/// Words that head a key–value table without being a key: the first row is then not a pair.
const HEADER_WORDS: [&str; 9] = [
    "campo",
    "dato",
    "datos",
    "concepto",
    "atributo",
    "clave",
    "propiedad",
    "ficha",
    "rasgo",
];

/// The longest key a sheet line can have: past it, the line is prose that happens to hold a colon.
const LONGEST_KEY: usize = 40;

/// The pairs the text opens with, in order: the first block after the headings that is a two-column
/// table or a list of «key: value» lines. Prose, or a block of anything else, has none.
#[must_use]
pub fn leading_pairs(body: &str) -> Vec<SheetPair> {
    let mut block: Vec<&str> = Vec::new();
    for line in body.lines() {
        let trimmed = line.trim();
        if block.is_empty() && (trimmed.is_empty() || trimmed.starts_with('#')) {
            continue;
        }
        if trimmed.is_empty() {
            break;
        }
        block.push(trimmed);
    }
    let table = block.first().is_some_and(|line| line.starts_with('|'));
    if table {
        table_pairs(&block)
    } else {
        block.iter().map_while(|line| list_pair(line)).collect()
    }
}

fn plain(text: &str) -> String {
    text.replace(['*', '_'], "").trim().to_owned()
}

fn cells(line: &str) -> Vec<String> {
    line.trim()
        .trim_matches('|')
        .split('|')
        .map(plain)
        .collect()
}

fn is_rule(line: &str) -> bool {
    let inner = line.trim().trim_matches('|');
    !inner.is_empty() && inner.chars().all(|c| matches!(c, '-' | ':' | '|' | ' '))
}

fn table_pairs(block: &[&str]) -> Vec<SheetPair> {
    if block.iter().any(|line| !line.starts_with('|')) {
        return Vec::new();
    }
    block
        .iter()
        .enumerate()
        .filter(|(_, line)| !is_rule(line))
        .filter_map(|(at, line)| {
            let cells = cells(line);
            let [key, value, ..] = cells.as_slice() else {
                return None;
            };
            let header = at == 0 && block.get(1).is_some_and(|next| is_rule(next));
            let generic = key.is_empty() || HEADER_WORDS.contains(&key.to_lowercase().as_str());
            let fits = !key.is_empty() && !value.is_empty() && key.chars().count() <= LONGEST_KEY;
            (!(header && generic) && fits).then(|| SheetPair {
                key: key.clone(),
                value: value.clone(),
            })
        })
        .collect()
}

/// `- **Edad:** 18`, `- Edad: 18` or `**Edad.** 18`.
fn list_pair(line: &str) -> Option<SheetPair> {
    let marked = line.starts_with(['-', '+']) || line.starts_with("* ") || line.starts_with("**");
    if !marked {
        return None;
    }
    let line = line.trim_start_matches(['-', '+', ' ']);
    let line = line.strip_prefix("* ").unwrap_or(line);
    let end = line.find([':', '.']).filter(|end| *end > 0)?;
    let key = plain(&line[..end]);
    let value = plain(line[end + 1..].trim_start_matches(['*', '_', ' ']));
    (!key.is_empty()
        && !value.is_empty()
        && key.chars().count() <= LONGEST_KEY
        && key.split_whitespace().count() <= 4
        && !key.contains('.'))
    .then_some(SheetPair { key, value })
}

/// A data sheet taken out of a root's text: its pairs, with each value as the author wrote it, and the
/// text without the sheet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TakenSheet {
    pub pairs: Vec<SheetPair>,
    pub body: String,
}

/// Headings that title a data sheet («## Ficha»): the two-column table right under one is the sheet.
const SHEET_HEADINGS: [&str; 2] = ["ficha", "datos"];

/// The key–value tables of the text, wherever they stand, taken out of it. A table is a sheet when its head is
/// generic («| Campo | Dato |») or a heading such as «Ficha» titles it; `loose` takes also a table whose first head
/// is generic («| Clave | En Nora |»), as a person's profile keeps them. A heading that names a sheet goes with it,
/// and any other heading goes only when nothing is left under it. A text without one has none.
#[must_use]
pub fn take_sheet(body: &str, loose: bool) -> Option<TakenSheet> {
    let mut rest = body.to_owned();
    let mut pairs = Vec::new();
    while let Some((found, next)) = take_one(&rest, loose) {
        pairs.extend(found);
        rest = next;
    }
    (!pairs.is_empty()).then_some(TakenSheet { pairs, body: rest })
}

/// The first sheet of the text and the text without it.
fn take_one(body: &str, loose: bool) -> Option<(Vec<SheetPair>, String)> {
    let lines: Vec<&str> = body.split_inclusive('\n').collect();
    let (start, end) = sheet_span(&lines, loose)?;
    let pairs: Vec<SheetPair> = lines[start..end]
        .iter()
        .skip(2)
        .filter_map(|line| raw_pair(line.trim()))
        .collect();
    if pairs.is_empty() {
        return None;
    }
    let (from, to) = cut_span(&lines, start, end);
    let head = lines[..from].concat();
    let tail = lines[to..].concat();
    let (head, tail) = (
        head.trim_end_matches(['\n', '\r']),
        tail.trim_start_matches(['\n', '\r']),
    );
    let rest = match (head.is_empty(), tail.is_empty()) {
        (true, _) => tail.to_owned(),
        (false, true) => format!("{head}\n"),
        (false, false) => format!("{head}\n\n{tail}"),
    };
    Some((pairs, rest))
}

fn is_heading(line: &str) -> bool {
    line.trim_start().starts_with('#')
}

fn heading_level(line: &str) -> usize {
    line.trim_start().chars().take_while(|c| *c == '#').count()
}

/// The line of the heading the block at `start` sits right under, when the nearest line above is one.
fn heading_above(lines: &[&str], start: usize) -> Option<usize> {
    let at = lines[..start]
        .iter()
        .rposition(|line| !line.trim().is_empty())?;
    is_heading(lines[at]).then_some(at)
}

fn names_a_sheet(heading: &str) -> bool {
    let words = heading
        .trim()
        .trim_start_matches('#')
        .trim()
        .trim_end_matches(':');
    SHEET_HEADINGS.contains(&plain(words).to_lowercase().as_str())
}

fn generic_word(cell: &str) -> bool {
    let word = cell.to_lowercase();
    HEADER_WORDS.contains(&word.as_str()) || word == "valor"
}

/// A head whose two cells are generic, or, when `loose`, one of them («| Clave | En Nora |», «| Punto | Ficha |»).
fn generic_head(line: &str, loose: bool) -> bool {
    let cells = cells(line);
    let generic = cells.iter().filter(|cell| generic_word(cell)).count();
    cells.len() == 2 && (generic == 2 || loose && generic == 1)
}

/// Where the sheet's table starts and ends, in lines: two columns, a head and its rule, and a generic head or
/// a heading that names a sheet above it.
fn sheet_span(lines: &[&str], loose: bool) -> Option<(usize, usize)> {
    let mut at = 0;
    while at < lines.len() {
        let starts = lines[at].trim_start().starts_with('|')
            && (at == 0 || !lines[at - 1].trim_start().starts_with('|'));
        if !starts {
            at += 1;
            continue;
        }
        let end = at
            + lines[at..]
                .iter()
                .take_while(|line| line.trim_start().starts_with('|'))
                .count();
        let titled = heading_above(lines, at).is_some_and(|heading| names_a_sheet(lines[heading]));
        let two = cells(lines[at]).len() == 2 && end - at > 2 && is_rule(lines[at + 1]);
        if two && (generic_head(lines[at], loose) || titled) {
            return Some((at, end));
        }
        at = end;
    }
    None
}

/// The lines to cut: the table, and the heading above it when it names a sheet («Ficha») or when nothing else is
/// left under it.
fn cut_span(lines: &[&str], start: usize, end: usize) -> (usize, usize) {
    let Some(heading) = heading_above(lines, start) else {
        return (start, end);
    };
    if names_a_sheet(lines[heading]) {
        return (heading, end);
    }
    let next = lines[end..].iter().find(|line| !line.trim().is_empty());
    let alone = next.is_none_or(|line| {
        is_heading(line) && heading_level(line) <= heading_level(lines[heading])
    });
    if alone { (heading, end) } else { (start, end) }
}

/// A row of the sheet: its key without emphasis, and its value as the author wrote it.
fn raw_pair(line: &str) -> Option<SheetPair> {
    let inner = line.trim().trim_matches('|');
    let (key, value) = inner.split_once('|')?;
    let key = plain(key);
    let value = value.trim().to_owned();
    (!key.is_empty() && !value.is_empty() && key.chars().count() <= LONGEST_KEY)
        .then_some(SheetPair { key, value })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(pairs: &[SheetPair]) -> Vec<&str> {
        pairs.iter().map(|pair| pair.key.as_str()).collect()
    }

    #[test]
    fn a_table_under_a_heading_is_a_sheet() {
        let body = "# Nora\n\n| Campo | Dato |\n| --- | --- |\n| Edad | 18 años, último curso |\n| **Papel** | Quien busca |\n\nEmpieza la temporada.\n";
        let pairs = leading_pairs(body);
        assert_eq!(keys(&pairs), ["Edad", "Papel"]);
        assert_eq!(pairs[0].value, "18 años, último curso");
    }

    #[test]
    fn the_first_row_is_a_pair_when_it_is_not_a_generic_header() {
        let pairs = leading_pairs("| Edad | 18 |\n|---|---|\n| Papel | Hermana |\n");
        assert_eq!(keys(&pairs), ["Edad", "Papel"]);
    }

    #[test]
    fn a_list_of_keys_and_values_is_a_sheet() {
        let pairs = leading_pairs("- **Edad:** 18 años\n- Papel: Hermana\n\nTexto.\n");
        assert_eq!(keys(&pairs), ["Edad", "Papel"]);
        assert_eq!(pairs[1].value, "Hermana");
    }

    #[test]
    fn paragraphs_a_bring_in_wrote_are_read_one_by_one() {
        let pairs = leading_pairs("**Edad.** 18 años\n**Papel.** Hermana\n");
        assert_eq!(keys(&pairs), ["Edad", "Papel"]);
    }

    #[test]
    fn a_sheet_under_its_heading_is_taken_out_with_the_heading_it_leaves_empty() {
        let body = "Empieza la temporada.\n\n## Ficha\n\n| Campo | Dato |\n| --- | --- |\n| Edad y curso | 18 años |\n| Familia | Rica. Madre: [Ana](../a.md) |\n\n## Por dentro\n\nQuiere lo correcto.\n";
        let taken = take_sheet(body, false);
        let pairs = taken.as_ref().map(|taken| keys(&taken.pairs));
        assert_eq!(pairs, Some(vec!["Edad y curso", "Familia"]));
        let taken = taken.unwrap_or(TakenSheet {
            pairs: Vec::new(),
            body: String::new(),
        });
        assert_eq!(taken.pairs[1].value, "Rica. Madre: [Ana](../a.md)");
        assert_eq!(
            taken.body,
            "Empieza la temporada.\n\n## Por dentro\n\nQuiere lo correcto.\n"
        );
    }

    #[test]
    fn a_heading_that_names_the_sheet_goes_with_it_and_another_stays_while_it_holds_text() {
        let body = "## Ficha\n\n| Campo | Dato |\n| --- | --- |\n| Pelo | Rubio |\n\nSe viste para que nadie dude.\n";
        let taken = take_sheet(body, false).map(|taken| taken.body);
        assert_eq!(taken.as_deref(), Some("Se viste para que nadie dude.\n"));
        let inner = "## Por dentro\n\nQuiere lo correcto.\n\n| Clave | En Nora |\n| --- | --- |\n| Lo que teme | El mar |\n\n**Por qué.** Calla.\n";
        let taken = take_sheet(inner, true).map(|taken| taken.body);
        assert_eq!(
            taken.as_deref(),
            Some("## Por dentro\n\nQuiere lo correcto.\n\n**Por qué.** Calla.\n")
        );
    }

    #[test]
    fn a_profile_gives_every_key_value_table_and_keeps_no_table() {
        let body = "Llega.\n\n## Ficha\n\n| Campo | Dato |\n| --- | --- |\n| Edad | 18 |\n\n## Por dentro\n\n| Clave | En Nora |\n| --- | --- |\n| Lo que quiere | Volver |\n| Lo que teme | El mar |\n";
        let taken = take_sheet(body, true);
        let pairs = taken.as_ref().map(|taken| keys(&taken.pairs));
        assert_eq!(pairs, Some(vec!["Edad", "Lo que quiere", "Lo que teme"]));
        assert_eq!(taken.map(|taken| taken.body).as_deref(), Some("Llega.\n"));
    }

    #[test]
    fn a_table_that_is_not_a_sheet_stays_where_it_is() {
        let analysis =
            "## Por dentro\n\n| Clave | En Nora |\n| --- | --- |\n| Lo que quiere | Volver |\n";
        assert!(
            take_sheet(analysis, false).is_none(),
            "only a person's profile is read loosely"
        );
        let drawing = "| | Nora | Iris |\n| --- | --- | --- |\n| Siente | Miedo | Amor |\n";
        assert!(take_sheet(drawing, true).is_none());
        assert!(take_sheet("Solo prosa.\n", true).is_none());
    }

    #[test]
    fn prose_is_not_a_sheet() {
        assert!(leading_pairs("Empieza la temporada sin nada: ni Iris ni Theo.\n").is_empty());
        assert!(leading_pairs("").is_empty());
    }
}

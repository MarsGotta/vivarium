//! The data sheet a root's text opens with: a table or a list of «key: value» lines whose keys are the
//! names of the kit's fields («Edad: 18 años, último curso»). Pure text rules: the engine decides what
//! to do with the pairs.

use crate::base::lines::split_cells;
use std::ops::Range;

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

/// A pair and where its value stands in the text, so that what reads it also writes it.
type Placed = (SheetPair, Range<usize>);

/// The pairs the text opens with, in order: the first block after the headings that is a two-column
/// table or a list of «key: value» lines. Prose, or a block of anything else, has none.
#[must_use]
pub fn leading_pairs(body: &str) -> Vec<SheetPair> {
    placed_pairs(body)
        .into_iter()
        .map(|(pair, _)| pair)
        .collect()
}

/// The text with other words as the value of the pair `key`, as [`leading_pairs`] gave the key; every
/// other byte stays. `None` when the text opens with no such pair.
#[must_use]
pub fn replace_pair(body: &str, key: &str, value: &str) -> Option<String> {
    let (_, at) = placed_pairs(body)
        .into_iter()
        .find(|(pair, _)| pair.key == key)?;
    let line = body[..at.start].rsplit('\n').next().unwrap_or_default();
    let written = if line.trim_start().starts_with('|') {
        value.replace('|', "\\|")
    } else {
        value.to_owned()
    };
    let mut next = body.to_owned();
    next.replace_range(at, &written);
    Some(next)
}

/// The lines of the block the text opens with, trimmed, each with where it starts.
fn leading_block(body: &str) -> Vec<(usize, &str)> {
    let mut block = Vec::new();
    let mut start = 0;
    for raw in body.split_inclusive('\n') {
        let line = raw.trim();
        let at = start + raw.len() - raw.trim_start().len();
        start += raw.len();
        if block.is_empty() && (line.is_empty() || line.starts_with('#')) {
            continue;
        }
        if line.is_empty() {
            break;
        }
        block.push((at, line));
    }
    block
}

fn placed_pairs(body: &str) -> Vec<Placed> {
    let block = leading_block(body);
    let table = block.first().is_some_and(|(_, line)| line.starts_with('|'));
    let shifted = |at: usize, (pair, value): Placed| (pair, at + value.start..at + value.end);
    if table {
        table_pairs(&block)
            .into_iter()
            .map(|(at, found)| shifted(at, found))
            .collect()
    } else {
        block
            .iter()
            .map_while(|(at, line)| list_pair(line).map(|found| shifted(*at, found)))
            .collect()
    }
}

fn plain(text: &str) -> String {
    text.replace(['*', '_'], "").trim().to_owned()
}

/// `part`, a slice of `line`, as the place it takes in it, without the space around it.
fn place_of(line: &str, part: &str) -> Range<usize> {
    let part = part.trim();
    let start = part.as_ptr() as usize - line.as_ptr() as usize;
    start..start + part.len()
}

/// Where each cell of a table's row stands in it.
fn cell_places(line: &str) -> Vec<Range<usize>> {
    let row = line.trim();
    split_cells(row)
        .ranges
        .into_iter()
        .map(|cell| place_of(line, &row[cell]))
        .collect()
}

fn cells(line: &str) -> Vec<String> {
    cell_places(line)
        .into_iter()
        .map(|at| plain(&line[at]).replace("\\|", "|"))
        .collect()
}

fn is_rule(line: &str) -> bool {
    let inner = line.trim().trim_matches('|');
    !inner.is_empty() && inner.chars().all(|c| matches!(c, '-' | ':' | '|' | ' '))
}

/// The pairs of a table, each with where its row starts and where its value stands in the row.
fn table_pairs(block: &[(usize, &str)]) -> Vec<(usize, Placed)> {
    if block.iter().any(|(_, line)| !line.starts_with('|')) {
        return Vec::new();
    }
    let ruled = block.get(1).is_some_and(|(_, next)| is_rule(next));
    block
        .iter()
        .enumerate()
        .filter(|(_, (_, line))| !is_rule(line))
        .filter_map(|(row, (at, line))| {
            let cells = cells(line);
            let [key, value, ..] = cells.as_slice() else {
                return None;
            };
            let generic = key.is_empty() || HEADER_WORDS.contains(&key.to_lowercase().as_str());
            let fits = !key.is_empty() && !value.is_empty() && key.chars().count() <= LONGEST_KEY;
            let pair = SheetPair {
                key: key.clone(),
                value: value.clone(),
            };
            let place = cell_places(line).get(1)?.clone();
            (!(row == 0 && ruled && generic) && fits).then_some((*at, (pair, place)))
        })
        .collect()
}

/// `- **Edad:** 18`, `- Edad: 18` or `**Edad.** 18`.
fn list_pair(line: &str) -> Option<Placed> {
    let marked = line.starts_with(['-', '+']) || line.starts_with("* ") || line.starts_with("**");
    if !marked {
        return None;
    }
    let words = line.trim_start_matches(['-', '+', ' ']);
    let words = words.strip_prefix("* ").unwrap_or(words);
    let end = words.find([':', '.']).filter(|end| *end > 0)?;
    let key = plain(&words[..end]);
    let place = place_of(line, value_after(&words[..end], &words[end + 1..]));
    let value = plain(&line[place.clone()]);
    (!key.is_empty()
        && !value.is_empty()
        && key.chars().count() <= LONGEST_KEY
        && key.split_whitespace().count() <= 4
        && !key.contains('.'))
    .then_some((SheetPair { key, value }, place))
}

/// What a line says after its key, without the mark that closes the key's emphasis, or the whole
/// line's: «**Edad:** 18», «_Edad: 18_».
fn value_after<'a>(key: &str, rest: &'a str) -> &'a str {
    let open = &key[..key.len() - key.trim_start_matches(['*', '_']).len()];
    if key.trim_end().ends_with(open) {
        return rest;
    }
    rest.strip_prefix(open)
        .or_else(|| rest.trim_end().strip_suffix(open))
        .unwrap_or(rest)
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
/// generic («| Campo | Dato |») or a heading such as «Ficha» titles it. An analysis table («| Clave | En Nora |») is
/// text, whatever the root: it stays where it is (the author's decision of 20 December 2026, one source for each
/// fact). A heading that names a sheet goes with it, and any other heading goes only when nothing is left under it.
/// A text without a sheet has none.
#[must_use]
pub fn take_sheet(body: &str) -> Option<TakenSheet> {
    let mut rest = body.to_owned();
    let mut pairs = Vec::new();
    while let Some((found, next)) = take_one(&rest) {
        pairs.extend(found);
        rest = next;
    }
    (!pairs.is_empty()).then_some(TakenSheet { pairs, body: rest })
}

/// The first sheet of the text that gives a pair, and the text without the pairs.
fn take_one(body: &str) -> Option<(Vec<SheetPair>, String)> {
    let lines: Vec<&str> = body.split_inclusive('\n').collect();
    let mut from = 0;
    while let Some((start, end)) = sheet_span(&lines, from) {
        let (pairs, left) = part_rows(&lines[start..end]);
        if !pairs.is_empty() {
            let rest = match left {
                Some(table) => [lines[..start].concat(), table, lines[end..].concat()].concat(),
                None => without(&lines, cut_span(&lines, start, end)),
            };
            return Some((pairs, rest));
        }
        from = end;
    }
    None
}

/// The pairs of a sheet's table, and the table of what is left of it when some row says something
/// that is no pair. A head that names no column is a row like the others.
fn part_rows(table: &[&str]) -> (Vec<SheetPair>, Option<String>) {
    let (head, rule) = (table[0], table[1]);
    let named = cells(head)
        .first()
        .is_none_or(|key| key.is_empty() || generic_word(key));
    let first = raw_pair(head).filter(|_| !named);
    let kept_head = match &first {
        Some(_) => {
            let eol = &head[head.trim_end_matches(['\n', '\r']).len()..];
            format!("| | |{eol}")
        }
        None => head.to_owned(),
    };
    // A head of her words that is no pair stays, with rows or without.
    let mut left = !named && first.is_none();
    let mut pairs: Vec<SheetPair> = first.into_iter().collect();
    let mut kept = vec![kept_head.as_str(), rule];
    for row in &table[2..] {
        match raw_pair(row) {
            Some(pair) => pairs.push(pair),
            None if cells(row).iter().all(String::is_empty) => {}
            None => {
                left = true;
                kept.push(row);
            }
        }
    }
    (pairs, left.then(|| kept.concat()))
}

/// The text without those lines, with one blank line where they stood.
fn without(lines: &[&str], (from, to): (usize, usize)) -> String {
    let head = lines[..from].concat();
    let tail = lines[to..].concat();
    let (head, tail) = (
        head.trim_end_matches(['\n', '\r']),
        tail.trim_start_matches(['\n', '\r']),
    );
    match (head.is_empty(), tail.is_empty()) {
        (true, _) => tail.to_owned(),
        (false, true) => format!("{head}\n"),
        (false, false) => format!("{head}\n\n{tail}"),
    }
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

/// A head whose two cells are both generic («| Campo | Dato |»).
fn generic_head(line: &str) -> bool {
    let cells = cells(line);
    cells.len() == 2 && cells.iter().all(|cell| generic_word(cell))
}

/// Where the next sheet's table starts and ends, in lines from `at` on: two columns, a head and its rule, and a
/// generic head or a heading that names a sheet above it.
fn sheet_span(lines: &[&str], mut at: usize) -> Option<(usize, usize)> {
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
        if two && (generic_head(lines[at]) || titled) {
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
    let places = cell_places(line);
    let (key, value) = (places.first()?, places.get(1)?.start..places.last()?.end);
    let key = plain(&line[key.clone()]);
    let value = line[value].replace("\\|", "|");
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
        let taken = take_sheet(body);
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
        let taken = take_sheet(body).map(|taken| taken.body);
        assert_eq!(taken.as_deref(), Some("Se viste para que nadie dude.\n"));
        let inner = "## Por dentro\n\nQuiere lo correcto.\n\n| Clave | En Nora |\n| --- | --- |\n| Lo que teme | El mar |\n\n**Por qué.** Calla.\n";
        // An analysis table is not a sheet: it stays in the text.
        assert!(take_sheet(inner).is_none());
    }

    #[test]
    fn a_second_analysis_table_stays_in_the_text_and_only_the_sheet_is_taken() {
        let body = "Llega.\n\n## Ficha\n\n| Campo | Dato |\n| --- | --- |\n| Edad | 18 |\n\n## Por dentro\n\n| Clave | En Nora |\n| --- | --- |\n| Lo que quiere | Volver |\n| Lo que teme | El mar |\n";
        let taken = take_sheet(body);
        let pairs = taken.as_ref().map(|taken| keys(&taken.pairs));
        assert_eq!(pairs, Some(vec!["Edad"]));
        assert_eq!(
            taken.map(|taken| taken.body).as_deref(),
            Some(
                "Llega.\n\n## Por dentro\n\n| Clave | En Nora |\n| --- | --- |\n| Lo que quiere | Volver |\n| Lo que teme | El mar |\n"
            )
        );
    }

    #[test]
    fn a_table_that_is_not_a_sheet_stays_where_it_is() {
        let analysis =
            "## Por dentro\n\n| Clave | En Nora |\n| --- | --- |\n| Lo que quiere | Volver |\n";
        assert!(take_sheet(analysis).is_none());
        let drawing = "| | Nora | Iris |\n| --- | --- | --- |\n| Siente | Miedo | Amor |\n";
        assert!(take_sheet(drawing).is_none());
        assert!(take_sheet("Solo prosa.\n").is_none());
    }

    #[test]
    fn a_row_that_is_no_pair_stays_in_the_text_under_its_heading() {
        let body = "## Ficha\r\n\r\n| Campo | Dato |\r\n| --- | --- |\r\n| Edad | 18 |\r\n| | y medio |\r\n| Lo que nadie debe saber de su hermana mayor | Que volvió |\r\n| Barca | |\r\n| | |\r\n\r\nTexto.\r\n";
        let taken = take_sheet(body).map(|taken| (taken.pairs.len(), taken.body));
        assert_eq!(
            taken,
            Some((
                1,
                body.replace("| Edad | 18 |\r\n", "")
                    .replace("| | |\r\n", "")
            ))
        );
    }

    #[test]
    fn a_head_that_names_no_column_is_a_row_of_the_sheet() {
        let body = "## Ficha\n\n| Nombre | Nora |\n| --- | --- |\n| Edad | 18 |\n";
        let taken = take_sheet(body);
        let pairs = taken.as_ref().map(|taken| keys(&taken.pairs));
        assert_eq!(pairs, Some(vec!["Nombre", "Edad"]));
        // What is left of such a sheet gets a head of its own, so that no row is said twice.
        let kept = take_sheet(&format!("{body}| Barca | |\n")).map(|taken| taken.body);
        assert_eq!(
            kept.as_deref(),
            Some("## Ficha\n\n| | |\n| --- | --- |\n| Barca | |\n")
        );
    }

    #[test]
    fn a_head_of_her_words_that_is_no_pair_stays() {
        let body = "## Ficha\n\n| Nombre | |\n| --- | --- |\n| Edad | 18 |\n";
        let taken = take_sheet(body).map(|taken| taken.body);
        assert_eq!(
            taken.as_deref(),
            Some("## Ficha\n\n| Nombre | |\n| --- | --- |\n")
        );
    }

    #[test]
    fn a_later_sheet_is_taken_past_one_that_gives_no_pair() {
        let body = "## Ficha\n\n| Campo | Dato |\n| --- | --- |\n| Edad | |\n\n## Datos\n\n| Campo | Dato |\n| --- | --- |\n| Pelo | Rubio |\n";
        let taken = take_sheet(body).map(|taken| taken.body);
        assert_eq!(
            taken.as_deref(),
            Some("## Ficha\n\n| Campo | Dato |\n| --- | --- |\n| Edad | |\n")
        );
    }

    #[test]
    fn a_value_is_written_in_its_own_cell_and_every_other_byte_stays() {
        let body = "# Nora\r\n\r\n| Campo | Dato |\r\n| --- | --- |\r\n| Iris | **Iris** y su hermana |\r\n| Papel | Iris |\r\n\r\nIris.\r\n";
        assert_eq!(
            replace_pair(body, "Iris", "Theo | Lena"),
            Some(body.replace("**Iris** y su hermana", "Theo \\| Lena"))
        );
        let written = replace_pair(body, "Papel", "Theo | Lena").unwrap_or_default();
        assert_eq!(leading_pairs(&written)[1].value, "Theo | Lena");
        assert_eq!(replace_pair(body, "Edad", "18"), None);
    }

    #[test]
    fn a_value_of_a_list_keeps_the_emphasis_of_its_key() {
        for (line, changed) in [
            ("- **Edad:** 18 años", "- **Edad:** 19"),
            ("- **Edad**: _18_ años", "- **Edad**: 19"),
            ("**Edad.** 18 años", "**Edad.** 19"),
            ("- _Edad: 18 años_", "- _Edad: 19_"),
            ("- Edad:  18 años  ", "- Edad:  19  "),
        ] {
            assert_eq!(replace_pair(line, "Edad", "19").as_deref(), Some(changed));
        }
    }

    #[test]
    fn prose_is_not_a_sheet() {
        assert!(leading_pairs("Empieza la temporada sin nada: ni Iris ni Theo.\n").is_empty());
        assert!(leading_pairs("").is_empty());
    }
}

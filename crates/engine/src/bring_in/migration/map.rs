//! The map of where everything went: for the author's other assistants, a table of every original the conversions
//! moved and what it is now. It is made from the journals of the conversions, and nothing else.

use std::collections::BTreeMap;

use super::links::writes_of;
use super::units::{Unit, Write, destination};

/// Where the map is, relative to the space.
pub(crate) const PATH: &str = "archive/donde-esta-cada-cosa.md";

/// What a file the conversion made is, in the author's words.
fn kind_of(target: &str) -> &'static str {
    if target.contains("/roots/") {
        "Raíz"
    } else if target.contains("/branches/") {
        "Rama"
    } else if target.contains("/notebook/") {
        "Cuaderno"
    } else if target.starts_with("voice/") {
        "Voz"
    } else if target.starts_with("practice/") {
        "Práctica"
    } else {
        "Documento"
    }
}

/// The row of one original: what it became, and where the original is kept.
fn row_of(original: &str, folder: &str, units: &[Unit]) -> String {
    let mut now: Vec<String> = writes_of(original, units)
        .into_iter()
        .map(|write: &Write| format!("{} `{}`", kind_of(&write.target), write.target))
        .collect();
    now.sort();
    now.dedup();
    let now = if now.is_empty() {
        "Solo en el archivo".to_owned()
    } else {
        now.join("<br>")
    };
    format!(
        "| `{original}` | {now} | `{}` |",
        destination(units, folder, original)
    )
}

/// The map: every original of every conversion, grouped by the folder it was in. None when nothing was moved.
pub(crate) fn render(journals: &[(String, Vec<Unit>)]) -> Option<String> {
    let mut groups: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (folder, units) in journals {
        for original in units.iter().flat_map(|unit| &unit.moves) {
            let dir = original.rsplit_once('/').map_or("", |(dir, _)| dir);
            groups
                .entry(dir.to_owned())
                .or_default()
                .push(row_of(original, folder, units));
        }
    }
    if groups.is_empty() {
        return None;
    }
    let mut text = String::from(
        "# Dónde está cada cosa\n\nLo que había antes de traer el espacio a Vivarium y dónde está ahora: en qué se convirtió y dónde se guarda el original, tal como estaba. Se hace sola, a partir de lo que hizo cada traída.\n",
    );
    for (dir, mut rows) in groups {
        let name = if dir.is_empty() {
            "(raíz del espacio)"
        } else {
            &dir
        };
        text.push_str(&format!(
            "\n## {name}\n\n| Original | Ahora | Archivo |\n| --- | --- | --- |\n"
        ));
        rows.sort();
        rows.dedup();
        for row in rows {
            text.push_str(&row);
            text.push('\n');
        }
    }
    Some(text)
}

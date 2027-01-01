//! What a table of «who knows what» becomes: a secret for each of its rows, with what its cells say.

use super::{Pending, Planner};
use crate::bring_in::migration::plan;
use crate::bring_in::migration::units::{RootBody, Unit};

/// A cell of a table of «who knows what»: the names it gives when it is only a list of them, or words about who knows.
pub(super) struct KnowledgeCell {
    /// Whether its column says who knows, and not who does not.
    knows: bool,
    names: Vec<String>,
    /// The column and the cell as text, for a cell that says more than names.
    said: String,
}

/// The names a list gives: «Lena, Marta y Saúl».
fn names_in(cell: &str) -> Vec<String> {
    cell.split([',', ';', '/'])
        .flat_map(|part| part.split(" y "))
        .flat_map(|part| part.split(" e "))
        .map(|name| name.trim().trim_matches(['*', '_']).trim().to_owned())
        .filter(|name| !name.is_empty())
        .collect()
}

/// Whether a piece of a list is written as a name: every word of it opens with a capital.
fn is_name(piece: &str) -> bool {
    piece
        .split_whitespace()
        .all(|word| word.starts_with(char::is_uppercase))
}

impl Planner<'_> {
    /// The table of «who knows what» of a file of the bible: one Secret root for each row, with who knows it
    /// and who does not as the roots' own lines. There is no copy of it in the notebook: the work's view of
    /// who knows what is computed from these roots.
    pub(super) fn knowledge_entries(&mut self, file: &str, text: &str) {
        let mut writes = Vec::new();
        let mut pending = Vec::new();
        for section in vivarium_core::sections(text, 0)
            .iter()
            .filter(|section| plan::is_knowledge_section(&section.title, self.kit))
        {
            for row in vivarium_core::rows_of(text, section.body.0, section.body.1) {
                let (cells, rest) = self.knowledge_row(&row);
                let body = RootBody::Text { text: rest };
                let (_, write) = self.root_write("Secret", &row.name, file, body);
                pending.push(Pending {
                    at: (self.units.len(), writes.len()),
                    kind: "Secret",
                    between: Vec::new(),
                    know: Vec::new(),
                    not_know: Vec::new(),
                    cells,
                    name: row.name.clone(),
                    guessed: false,
                });
                writes.push(write);
            }
        }
        if !writes.is_empty() {
            self.pending.extend(pending);
            self.units.push(Unit {
                to: Vec::new(),
                label: "Descubrimientos".to_owned(),
                moves: Vec::new(),
                writes,
            });
        }
    }

    /// What a row of that table says: its cells about who knows, and the rest of its columns as the text.
    fn knowledge_row(&self, row: &vivarium_core::Row) -> (Vec<KnowledgeCell>, String) {
        let words = &self.kit.bring_in;
        let is = |wanted: &[String], column: &str| {
            wanted
                .iter()
                .any(|word| plan::fold(word) == plan::fold(column))
        };
        let mut cells = Vec::new();
        let mut rest = Vec::new();
        for (column, value) in &row.fields {
            let said = format!("**{column}.** {value}");
            let knows = is(&words.known_columns, column);
            if knows || is(&words.unknown_columns, column) {
                let names = names_in(value);
                cells.push(KnowledgeCell { knows, names, said });
            } else {
                rest.push(said);
            }
        }
        (cells, rest.join("\n\n"))
    }

    /// Reads the cells of a secret's row now that every character is planned. A cell that is a list of names says who
    /// knows; any other («Lena, desde el capítulo 2») is the author's words about it, and nobody is made to know a
    /// thing from them. Returns the text of every cell the fields do not say whole: her words, and the lists with a
    /// name no root answers to.
    pub(super) fn read_cells(&self, pending: &mut Pending) -> String {
        let mut said = Vec::new();
        for cell in std::mem::take(&mut pending.cells) {
            let found = |name: &String| self.character_named(name).is_some();
            if !cell.names.iter().all(found) {
                said.push(cell.said);
            }
            if !cell.names.iter().all(|name| found(name) || is_name(name)) {
                continue;
            }
            if cell.knows {
                pending.know.extend(cell.names);
            } else {
                pending.not_know.extend(cell.names);
            }
        }
        said.join("\n\n")
    }
}

//! The author's preference rules, kept as Markdown in the author space: a rule, the scene kind it
//! applies to, and a before and an after example. A correction the author makes becomes a proposed
//! rule (or a proposal to strengthen one) that only the author's acceptance turns into a rule.

use std::collections::BTreeSet;

use crate::craft::fold_plain;
use crate::style::sections;
use unicode_segmentation::UnicodeSegmentation;

/// One rule, accepted or proposed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Preference {
    /// A stable id, `p1`, `p2`…
    pub id: String,
    /// The rule in the author's words.
    pub rule: String,
    /// The kind of scene it applies to; empty means every scene.
    pub scene: String,
    /// What the author did not want.
    pub before: String,
    /// What they wanted instead.
    pub after: String,
    /// More examples, before and after.
    pub more: Vec<(String, String)>,
    /// The day it was written down.
    pub since: String,
    /// How many corrections stand behind it.
    pub times: usize,
    /// Whether it still waits for the author.
    pub proposed: bool,
    /// The rule a proposal strengthens, when it does not stand alone.
    pub strengthens: Option<String>,
    /// Where it comes from, in a few words.
    pub origin: String,
}

/// What an author's correction teaches.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Learning {
    /// The kind of scene, when the author said.
    pub scene: String,
    /// What the proposal said.
    pub before: String,
    /// What the author made of it; empty when they rejected it.
    pub after: String,
    /// The reason they gave, if any.
    pub reason: String,
    /// The day.
    pub date: String,
    /// Where it happened.
    pub origin: String,
}

/// The file a new space starts its preferences with.
#[must_use]
pub fn new_preferences_file() -> String {
    "---\ntype: Preferences\n---\n\n# Preferencias\n\nLo que has corregido y quieres que se recuerde. Cada regla dice a qué escenas se aplica y trae un antes y un después.\n".to_owned()
}

fn field(lines: &[&str], key: &str) -> Option<String> {
    lines.iter().find_map(|line| {
        let line = line.trim().trim_start_matches('-').trim();
        let (name, value) = line.split_once(':')?;
        (fold_plain(name.trim()) == key).then(|| value.trim().to_owned())
    })
}

/// Every rule of the file, in its order.
#[must_use]
pub fn preferences(file: &str) -> Vec<Preference> {
    sections(file)
        .into_iter()
        .filter_map(|(title, range)| {
            let body = &file[range];
            let lines: Vec<&str> = body.lines().collect();
            let id = field(&lines, "id")?;
            let more = lines
                .iter()
                .filter_map(|line| {
                    let line = line.trim().trim_start_matches('-').trim();
                    let (name, value) = line.split_once(':')?;
                    (fold_plain(name.trim()) == "otro ejemplo").then(|| {
                        let (before, after) = value.split_once('→').unwrap_or((value, ""));
                        (unquote(before), unquote(after))
                    })
                })
                .collect();
            Some(Preference {
                id,
                rule: title,
                scene: field(&lines, "escena").unwrap_or_default(),
                before: field(&lines, "antes")
                    .map(|v| unquote(&v))
                    .unwrap_or_default(),
                after: field(&lines, "despues")
                    .map(|v| unquote(&v))
                    .unwrap_or_default(),
                more,
                since: field(&lines, "desde").unwrap_or_default(),
                times: field(&lines, "veces")
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(1),
                proposed: field(&lines, "estado").is_some_and(|v| fold_plain(&v) == "propuesta"),
                strengthens: field(&lines, "refuerza").filter(|v| !v.is_empty()),
                origin: field(&lines, "origen").unwrap_or_default(),
            })
        })
        .collect()
}

fn unquote(text: &str) -> String {
    text.trim()
        .trim_start_matches('«')
        .trim_end_matches('»')
        .trim()
        .to_owned()
}

fn quoted(text: &str) -> String {
    format!("«{}»", text.replace(['\n', '\r'], " ").trim())
}

fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn render(preference: &Preference) -> String {
    let mut out = format!("## {}\n", one_line(&preference.rule));
    out.push_str(&format!("- Id: {}\n", preference.id));
    if preference.proposed {
        out.push_str("- Estado: propuesta\n");
    }
    if let Some(target) = &preference.strengthens {
        out.push_str(&format!("- Refuerza: {target}\n"));
    }
    out.push_str(&format!("- Escena: {}\n", one_line(&preference.scene)));
    if !preference.before.is_empty() {
        out.push_str(&format!("- Antes: {}\n", quoted(&preference.before)));
    }
    if !preference.after.is_empty() {
        out.push_str(&format!("- Después: {}\n", quoted(&preference.after)));
    }
    for (before, after) in &preference.more {
        out.push_str(&format!(
            "- Otro ejemplo: {} → {}\n",
            quoted(before),
            quoted(after)
        ));
    }
    if !preference.since.is_empty() {
        out.push_str(&format!("- Desde: {}\n", preference.since));
    }
    out.push_str(&format!("- Veces: {}\n", preference.times));
    if !preference.origin.is_empty() {
        out.push_str(&format!("- Origen: {}\n", one_line(&preference.origin)));
    }
    out
}

/// The id the next rule takes.
#[must_use]
pub fn next_id(file: &str) -> String {
    let top = preferences(file)
        .iter()
        .filter_map(|p| p.id.strip_prefix('p')?.parse::<usize>().ok())
        .max()
        .unwrap_or(0);
    format!("p{}", top + 1)
}

/// The file with `preference` added at its end.
#[must_use]
pub fn add_preference(file: &str, preference: &Preference) -> String {
    format!("{}\n\n{}", file.trim_end(), render(preference))
}

/// The start and end of the section of the rule `id`, heading included.
fn extent(file: &str, id: &str) -> Option<(usize, usize)> {
    sections(file).into_iter().find_map(|(_, range)| {
        let lines: Vec<&str> = file[range.clone()].lines().collect();
        (field(&lines, "id").as_deref() == Some(id)).then(|| {
            let start = file[..range.start].rfind("## ").unwrap_or(range.start);
            (start, range.end)
        })
    })
}

/// The file with the rule `id` written as `preference`, or the file as it was when it has none.
#[must_use]
pub fn replace_preference(file: &str, id: &str, preference: &Preference) -> String {
    let Some((start, end)) = extent(file, id) else {
        return file.to_owned();
    };
    let rest = &file[end..];
    let gap = if rest.is_empty() { "" } else { "\n" };
    format!("{}{}{gap}{rest}", &file[..start], render(preference))
}

/// The file without the rule `id`.
#[must_use]
pub fn remove_preference(file: &str, id: &str) -> String {
    let Some((start, end)) = extent(file, id) else {
        return file.to_owned();
    };
    format!(
        "{}\n\n{}",
        file[..start].trim_end(),
        file[end..].trim_start_matches('\n')
    )
    .trim_end()
    .to_owned()
        + "\n"
}

fn weight(text: &str) -> BTreeSet<String> {
    text.unicode_words()
        .map(fold_plain)
        .filter(|word| word.chars().count() > 3)
        .collect()
}

fn alike(a: &str, b: &str) -> bool {
    let (a, b) = (weight(a), weight(b));
    let shared = a.intersection(&b).count();
    shared >= 2 && shared * 2 >= a.len().min(b.len())
}

/// What a correction makes: the proposal to add, either a new rule or a strengthening of the one it
/// resembles. A correction without a reason says what the author preferred.
#[must_use]
pub fn proposal_from(file: &str, learning: &Learning) -> Preference {
    let known = preferences(file);
    let rule = if learning.reason.trim().is_empty() {
        let after: String = one_line(&learning.after).chars().take(80).collect();
        format!("Prefiere «{after}»")
    } else {
        one_line(&learning.reason)
    };
    let strengthens = known
        .iter()
        .find(|p| {
            !p.proposed
                && (p.scene.is_empty()
                    || learning.scene.is_empty()
                    || same_scene(&p.scene, &learning.scene))
                && alike(&p.rule, &rule)
        })
        .map(|p| p.id.clone());
    Preference {
        id: next_id(file),
        rule,
        scene: learning.scene.clone(),
        before: learning.before.clone(),
        after: learning.after.clone(),
        more: Vec::new(),
        since: learning.date.clone(),
        times: 1,
        proposed: true,
        strengthens,
        origin: learning.origin.clone(),
    }
}

/// The rules that apply to a kind of scene: those for that kind and those for every scene, never the
/// ones still proposed. Without a kind, every accepted rule.
#[must_use]
pub fn rules_for(file: &str, scene: Option<&str>) -> Vec<Preference> {
    preferences(file)
        .into_iter()
        .filter(|p| !p.proposed)
        .filter(|p| scene.is_none_or(|scene| p.scene.is_empty() || same_scene(&p.scene, scene)))
        .collect()
}

/// Whether two scene kinds are the same word, with any capitals or accents.
#[must_use]
pub fn same_scene(a: &str, b: &str) -> bool {
    fold_plain(a.trim()) == fold_plain(b.trim())
}

/// Accepts a proposal: it becomes a rule, or its example and its count go into the rule it
/// strengthens. `scene` is what the author chose for it, when they changed it.
#[must_use]
pub fn accept_proposal(file: &str, id: &str, scene: Option<&str>) -> String {
    let all = preferences(file);
    let Some(proposal) = all.iter().find(|p| p.id == id && p.proposed) else {
        return file.to_owned();
    };
    let mut proposal = proposal.clone();
    if let Some(scene) = scene {
        proposal.scene = scene.trim().to_owned();
    }
    if let Some(target) = proposal
        .strengthens
        .as_deref()
        .and_then(|target| all.iter().find(|p| p.id == target && !p.proposed))
    {
        let mut stronger = target.clone();
        stronger.times += 1;
        if stronger.before.is_empty() && stronger.after.is_empty() {
            stronger.before = proposal.before.clone();
            stronger.after = proposal.after.clone();
        } else if !proposal.before.is_empty() || !proposal.after.is_empty() {
            stronger
                .more
                .push((proposal.before.clone(), proposal.after.clone()));
        }
        let strengthened = replace_preference(file, &target.id, &stronger);
        return remove_preference(&strengthened, id);
    }
    proposal.proposed = false;
    proposal.strengthens = None;
    replace_preference(file, id, &proposal)
}

/// Reads a log the author kept of what they learned or prefer, a table or a list, into proposed
/// rules: each row or item becomes one, and none is accepted until the author says so.
#[must_use]
pub fn from_learnings(text: &str, origin: &str) -> Vec<Preference> {
    let mut columns: Vec<String> = Vec::new();
    let mut found = Vec::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.starts_with('|') {
            found.extend(table_row(line, &mut columns));
        } else {
            found.extend(list_item(line));
        }
    }
    for (index, preference) in found.iter_mut().enumerate() {
        preference.id = format!("p{}", index + 1);
        preference.proposed = true;
        preference.times = 1;
        preference.origin = origin.to_owned();
    }
    found
}

/// The rule a row of a table holds; the first row names the columns and the second only separates.
fn table_row(line: &str, columns: &mut Vec<String>) -> Option<Preference> {
    let cells: Vec<String> = line
        .trim_matches('|')
        .split('|')
        .map(|cell| cell.trim().to_owned())
        .collect();
    if cells
        .iter()
        .all(|cell| cell.chars().all(|c| matches!(c, '-' | ':' | ' ')))
    {
        return None;
    }
    if columns.is_empty() {
        *columns = cells.iter().map(|cell| fold_plain(cell)).collect();
        return None;
    }
    let pick = |names: &[&str]| {
        let at = columns
            .iter()
            .position(|column| names.iter().any(|name| column.contains(name)))?;
        cells.get(at).filter(|cell| !cell.is_empty()).cloned()
    };
    let rule = pick(&[
        "regla",
        "aprendizaje",
        "preferencia",
        "leccion",
        "correccion",
    ])
    .or_else(|| {
        cells
            .iter()
            .max_by_key(|cell| cell.chars().count())
            .cloned()
    })
    .filter(|rule| !rule.is_empty())?;
    Some(Preference {
        rule,
        scene: pick(&["escena", "tipo"]).unwrap_or_default(),
        before: pick(&["antes"]).map(|v| unquote(&v)).unwrap_or_default(),
        after: pick(&["despues"]).map(|v| unquote(&v)).unwrap_or_default(),
        since: pick(&["fecha"]).unwrap_or_default(),
        ..Preference::default()
    })
}

/// The rule a bullet holds; `before → after` inside it gives the two examples.
fn list_item(line: &str) -> Option<Preference> {
    let item = line
        .strip_prefix("- ")
        .or_else(|| line.strip_prefix("* "))?
        .trim();
    if item.is_empty() {
        return None;
    }
    let (before, after) = item.split_once('→').unwrap_or(("", ""));
    Some(Preference {
        rule: item.to_owned(),
        before: before.trim().to_owned(),
        after: after.trim().to_owned(),
        ..Preference::default()
    })
}

/// A preferences file whose rules are all proposals made of the author's earlier log.
#[must_use]
pub fn proposals_file(preferences: &[Preference]) -> String {
    preferences
        .iter()
        .fold(new_preferences_file(), |file, preference| {
            add_preference(&file, preference)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(file: &str, rule: &str, scene: &str) -> String {
        let id = next_id(file);
        add_preference(
            file,
            &Preference {
                id,
                rule: rule.to_owned(),
                scene: scene.to_owned(),
                before: "Te quiero muchísimo, dijo".into(),
                after: "Se quedó callada".into(),
                since: "2026-12-01".into(),
                times: 1,
                ..Preference::default()
            },
        )
    }

    #[test]
    fn a_learnings_log_becomes_proposals_only() {
        let table = "| Fecha | Escena | Aprendizaje | Antes | Después |\n|---|---|---|---|---|\n| 2026-11-20 | intimidad | Sin diálogo críptico | «Eso lo sabes» | «Ya sabes lo de Marc» |\n";
        let list = "# Aprendizajes\n\n- Evitar reproches fuera de lugar\n- Menos «despacio» → quitar la mitad\n";
        let from_table = from_learnings(table, "aprendizajes.md");
        assert_eq!(from_table.len(), 1);
        assert_eq!(from_table[0].scene, "intimidad");
        assert_eq!(from_table[0].rule, "Sin diálogo críptico");
        let from_list = from_learnings(list, "aprendizajes.md");
        assert_eq!(from_list.len(), 2);
        assert_eq!(from_list[1].after, "quitar la mitad");
        let file = proposals_file(&from_list);
        assert_eq!(preferences(&file).len(), 2);
        assert!(preferences(&file).iter().all(|p| p.proposed));
        assert!(rules_for(&file, None).is_empty());
    }

    #[test]
    fn rules_round_trip_with_their_examples() {
        let file = rule(
            &new_preferences_file(),
            "Nada de reproches fuera de lugar",
            "intimidad",
        );
        let all = preferences(&file);
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].id, "p1");
        assert_eq!(all[0].scene, "intimidad");
        assert_eq!(all[0].before, "Te quiero muchísimo, dijo");
        assert_eq!(all[0].after, "Se quedó callada");
        assert!(!all[0].proposed);
        assert!(file.starts_with("---\ntype: Preferences\n---"));
    }

    #[test]
    fn a_rule_applies_to_its_scene_kind_and_to_every_scene() {
        let file = rule(&new_preferences_file(), "Diálogo claro", "");
        let file = rule(&file, "Sin reproches", "Intimidad");
        let file = rule(&file, "Golpes cortos", "pelea");
        let names = |scene| {
            rules_for(&file, Some(scene))
                .into_iter()
                .map(|p| p.id)
                .collect::<Vec<_>>()
        };
        assert_eq!(names("intimidad"), ["p1", "p2"]);
        assert_eq!(names("pelea"), ["p1", "p3"]);
        assert_eq!(rules_for(&file, None).len(), 3);
    }

    #[test]
    fn a_correction_proposes_a_rule_and_a_similar_one_is_strengthened() {
        let file = rule(
            &new_preferences_file(),
            "Diálogo críptico: que se entienda",
            "conversación",
        );
        let learning = Learning {
            scene: "conversación".into(),
            before: "Eso lo sabes".into(),
            after: "Ya sabes lo que pasó con Marc".into(),
            reason: "Diálogo críptico que no se entiende".into(),
            date: "2026-12-12".into(),
            origin: "Cierre de la parte 3".into(),
        };
        let proposal = proposal_from(&file, &learning);
        assert!(proposal.proposed);
        assert_eq!(proposal.strengthens.as_deref(), Some("p1"));
        let with = add_preference(&file, &proposal);
        assert_eq!(preferences(&with).len(), 2);
        assert_eq!(rules_for(&with, Some("conversación")).len(), 1);
        let accepted = accept_proposal(&with, "p2", None);
        let all = preferences(&accepted);
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].times, 2);
        assert_eq!(all[0].more.len(), 1);

        let other = Learning {
            reason: "Frases que empiezan siempre igual".into(),
            scene: String::new(),
            ..learning
        };
        let new = proposal_from(&accepted, &other);
        assert_eq!(new.strengthens, None);
        let both = add_preference(&accepted, &new);
        let done = accept_proposal(&both, &new.id, Some("pelea"));
        assert_eq!(preferences(&done)[1].scene, "pelea");
        assert!(!preferences(&done)[1].proposed);
        assert_eq!(preferences(&remove_preference(&done, &new.id)).len(), 1);
    }
}

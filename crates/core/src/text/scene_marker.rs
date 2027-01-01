//! The comment that keeps what is known of a scene, and the break it travels with. It is a leaf: the
//! blocks ask whether a row is a break with its marker before there is any document.

use std::ops::Range;

use crate::base::lines::{is_thematic_row, lines};

const OPEN: &str = "<!--";
const CLOSE: &str = "-->";
const TAG: &str = "scene:";

/// What the author says about a scene. Every slot is optional and the author's own words.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SceneMeta {
    /// When the scene happens in the story, as the author writes it («2026-11-15 20:30», «la víspera»).
    pub when: Option<String>,
    /// Where it happens.
    pub place: Option<String>,
    /// Who is present, by the names the author uses.
    pub present: Vec<String>,
    /// What kind of scene it is, by the id the kit gives («intimacy», «conversation»), or the author's word.
    pub kind: Option<String>,
    /// Lines this version does not know, kept as written.
    pub extra: Vec<(String, String)>,
}

/// The marker's key for who the author accepted from the AI's proposals: present, but never written
/// by the author in the list of who is there. It is one of the lines the marker keeps as written, so
/// every older flow keeps it.
const AI_PRESENT_KEY: &str = "present-ai";

/// The marker's key for who the author confirmed is in the scene, whatever the names say.
const CONFIRMED_KEY: &str = "present-yes";
/// The marker's key for who the author said is not in the scene, whatever the names say.
const SET_ASIDE_KEY: &str = "present-not";

/// What the author said about one character in one scene, over what the text shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Said {
    /// They are in the scene.
    There,
    /// They are not in the scene.
    NotThere,
}

impl SceneMeta {
    fn names_under(&self, wanted: &str) -> Vec<String> {
        self.extra
            .iter()
            .filter(|(key, _)| key == wanted)
            .flat_map(|(_, value)| value.split(','))
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .map(str::to_owned)
            .collect()
    }

    /// The names the author confirmed are in the scene.
    #[must_use]
    pub fn confirmed_present(&self) -> Vec<String> {
        self.names_under(CONFIRMED_KEY)
    }

    /// The names the author said are not in the scene.
    #[must_use]
    pub fn set_aside_present(&self) -> Vec<String> {
        self.names_under(SET_ASIDE_KEY)
    }

    /// This meta with what the author says about `name` in the scene: confirmed, set aside, or (with
    /// `None`) nothing, which leaves the names to decide. The author's own list is never touched.
    #[must_use]
    pub fn with_said(&self, name: &str, said: Option<Said>) -> Self {
        let name = clean(&name.replace(',', " "));
        let mut meta = self.clone();
        for (key, wanted) in [
            (CONFIRMED_KEY, Some(Said::There)),
            (SET_ASIDE_KEY, Some(Said::NotThere)),
        ] {
            let mut names = self.names_under(key);
            names.retain(|kept| *kept != name);
            if said == wanted && !name.is_empty() {
                names.push(name.clone());
            }
            meta.extra.retain(|(found, _)| found != key);
            if !names.is_empty() {
                meta.extra.push((key.to_owned(), names.join(", ")));
            }
        }
        meta
    }

    /// The names the author accepted from the AI as present in the scene.
    #[must_use]
    pub fn ai_present(&self) -> Vec<String> {
        self.extra
            .iter()
            .filter(|(key, _)| key == AI_PRESENT_KEY)
            .flat_map(|(_, value)| value.split(','))
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .map(str::to_owned)
            .collect()
    }

    /// This meta with `name` also accepted from the AI; as it was when the name is already there.
    #[must_use]
    pub fn with_ai_present(&self, name: &str) -> Self {
        let name = clean(&name.replace(',', " "));
        let mut names = self.ai_present();
        if !name.is_empty() && !names.contains(&name) {
            names.push(name);
        }
        let mut meta = self.clone();
        meta.extra.retain(|(key, _)| key != AI_PRESENT_KEY);
        if !names.is_empty() {
            meta.extra
                .push((AI_PRESENT_KEY.to_owned(), names.join(", ")));
        }
        meta
    }
}

pub(crate) struct Marker {
    pub(crate) id: String,
    pub(crate) meta: SceneMeta,
    /// Where the comment starts and ends inside the text it was read from.
    pub(crate) at: Range<usize>,
}

/// Whether a row over a marker is a break. Any space may stand before it: the marker proves what it is,
/// and rows of asterisks centred with hard or em spaces were given theirs. With no marker they are text.
pub(crate) fn is_marked_break(row: &str) -> bool {
    is_thematic_row(row.trim_start())
}

/// Where the marker starts in a block's text: after the break's line when the block opens with one.
fn marker_start(block: &str) -> Option<usize> {
    let first = block.lines().next()?;
    if block.len() > first.len() && is_marked_break(first) {
        return lines(block).into_iter().next().map(|line| line.end);
    }
    Some(0)
}

/// The marker a block's text holds: a comment alone, or a comment on the line after a break.
pub(crate) fn read_marker(block: &str) -> Option<Marker> {
    let start = marker_start(block)?;
    let inner = block[start..].strip_prefix(OPEN)?;
    let end = inner.find(CLOSE)?;
    if !inner[end + CLOSE.len()..].trim().is_empty() {
        return None;
    }
    let body = inner[..end].trim_start().strip_prefix(TAG)?;
    let mut rows = body.lines();
    let id = rows.next()?.split_whitespace().next()?.to_owned();
    if !id
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
    {
        return None;
    }
    Some(Marker {
        id,
        meta: read_meta(rows),
        at: start..start + OPEN.len() + end + CLOSE.len(),
    })
}

/// What the lines of a marker say, one `key: value` each.
fn read_meta<'a>(rows: impl Iterator<Item = &'a str>) -> SceneMeta {
    let mut meta = SceneMeta::default();
    for row in rows {
        let Some((key, value)) = row.split_once(':') else {
            // A line the author wrote by hand with no `key:` is kept as it is, under no key.
            if !row.trim().is_empty() {
                meta.extra.push((String::new(), row.trim().to_owned()));
            }
            continue;
        };
        let (key, value) = (key.trim(), value.trim());
        match key {
            "" => {}
            "when" => meta.when = non_empty(value),
            "place" => meta.place = non_empty(value),
            "kind" => meta.kind = non_empty(value),
            "present" => {
                meta.present = value
                    .split(',')
                    .map(str::trim)
                    .filter(|name| !name.is_empty())
                    .map(str::to_owned)
                    .collect();
            }
            _ => meta.extra.push((key.to_owned(), value.to_owned())),
        }
    }
    meta
}

fn non_empty(value: &str) -> Option<String> {
    (!value.is_empty()).then(|| value.to_owned())
}

/// Whether a block's text is a scene break, with or without its marker.
pub(crate) fn is_break_with_marker(rows: &[&str]) -> bool {
    rows.len() > 1 && is_marked_break(rows[0]) && read_marker(&rows.join("\n")).is_some()
}

/// Whether a block's text is a scene marker alone.
pub(crate) fn is_marker_alone(block: &str) -> bool {
    !is_marked_break(block.lines().next().unwrap_or_default()) && read_marker(block).is_some()
}

/// The comment written for a scene: one line when the author said nothing else.
#[must_use]
pub(crate) fn marker_comment(id: &str, meta: &SceneMeta, eol: &str) -> String {
    let mut rows: Vec<String> = Vec::new();
    let mut put = |key: &str, value: &str| {
        let value = clean(value);
        if value.is_empty() {
            return;
        }
        rows.push(if key.is_empty() {
            value
        } else {
            format!("{key}: {value}")
        });
    };
    put("when", meta.when.as_deref().unwrap_or_default());
    put("place", meta.place.as_deref().unwrap_or_default());
    let names: Vec<String> = meta
        .present
        .iter()
        .map(|name| clean(&name.replace(',', " ")))
        .filter(|name| !name.is_empty())
        .collect();
    put("present", &names.join(", "));
    put("kind", meta.kind.as_deref().unwrap_or_default());
    for (key, value) in &meta.extra {
        // A hand-written line has no key: it goes back as it was.
        if key.is_empty() {
            put("", value);
        } else {
            put(key, value);
        }
    }
    if rows.is_empty() {
        return format!("{OPEN} {TAG} {id} {CLOSE}");
    }
    format!("{OPEN} {TAG} {id}{eol}{}{eol}{CLOSE}", rows.join(eol))
}

/// A value on one line that cannot close the comment.
fn clean(value: &str) -> String {
    value
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace(CLOSE, "-- >")
}

//! What the outline of a work is, as its kit and its form draw it.

use serde::Deserialize;
use vivarium_core::Kit;

use crate::kit::{file_of, traits};

/// What a kit's outline is, as the kit file writes it (P19, «La escaleta en cada especie»): its name, the types its
/// views stand on (the stations of the Recorrido, the groups under them, the eve and the unit), the axis the stations
/// follow, the root types its lines are, its three state words and the words its reading rules are headed with.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct OutlineConfig {
    pub(crate) name: String,
    #[serde(default)]
    pub(crate) help: String,
    pub(crate) stations: String,
    #[serde(default)]
    pub(crate) groups: Option<String>,
    #[serde(default)]
    pub(crate) eve: Option<String>,
    #[serde(default)]
    pub(crate) eve_hint: Option<String>,
    pub(crate) unit: String,
    /// Whether each unit says who tells it: a poem has no point of view.
    #[serde(default)]
    pub(crate) point_of_view: bool,
    pub(crate) axis: OutlineAxis,
    #[serde(default)]
    pub(crate) axis_hint: String,
    #[serde(default)]
    pub(crate) lines: String,
    #[serde(default)]
    pub(crate) line_types: Vec<String>,
    pub(crate) states: [String; 3],
    #[serde(default)]
    pub(crate) rules: Vec<String>,
}

/// What orders the stations of the Recorrido, left to right.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) enum OutlineAxis {
    /// The story's own days, when every station says them.
    StoryDate,
    /// The order the work is read in.
    ReadingOrder,
    /// The pages, which follow the reading order.
    Pages,
}

/// The kit's outline as the work's form shapes it: the form's own values over the kit's. None when the kit has no
/// outline or its file does not read as one.
pub(crate) fn outline(kit: &Kit, form: Option<&str>) -> Option<OutlineConfig> {
    let mut base = file_of(kit)?.outline.clone()?;
    let shaped = form
        .and_then(|form| base.get("forms")?.get(form).cloned())
        .and_then(|value| value.as_object().cloned());
    if let (Some(object), Some(shaped)) = (base.as_object_mut(), shaped) {
        object.remove("forms");
        for (key, value) in shaped {
            object.insert(key, value);
        }
    }
    let mut outline: OutlineConfig = serde_json::from_value(base).ok()?;
    // A work whose levels are not the ones the kit's outline is drawn with gets its own.
    if traits(&kit.id).own_levels || !reachable(kit, &outline.stations) {
        divided(&mut outline, kit);
    }
    Some(outline)
}

/// Whether a branch of this type can be reached from the ones the work starts with.
fn reachable(kit: &Kit, wanted: &str) -> bool {
    let mut seen: Vec<&String> = kit.top_types.iter().collect();
    let mut at = 0;
    while let Some(id) = seen.get(at).copied() {
        let children = kit.node_type(id).map_or(&[][..], |kind| &kind.children);
        for child in children {
            if !seen.contains(&child) {
                seen.push(child);
            }
        }
        at += 1;
    }
    seen.iter().any(|id| *id == wanted)
}

/// A free work's outline has its own levels: the outer one are its stations, the inner its units.
fn divided(outline: &mut OutlineConfig, kit: &Kit) {
    let Some(first) = kit.top_types.first() else {
        return;
    };
    outline.stations.clone_from(first);
    let mut unit = first;
    let mut seen = vec![first];
    while let Some(child) = kit.node_type(unit).and_then(|kind| kind.children.first()) {
        if seen.contains(&child) {
            break;
        }
        seen.push(child);
        unit = child;
    }
    outline.unit.clone_from(unit);
}

//! The Escaleta's two views (P19, DocEscaleta and DocEscaletaTablero): the Recorrido, the work's stations left to right
//! with what stands under each, and the Tablero, a column per station with its units as cards. Everything comes from the
//! tree (the stations, their groups and units, their status and point of view), from what the core recognises in the
//! outline's text (the premise, the reading rules, the lines whose lead names a branch, the days, what is kept for the
//! end) and from the roots. What none of them says shows empty or is left out; nothing is invented. The kit's data
//! decides what the outline is called and what it stands on.

mod change;
mod days;
mod lines;
mod snapshot;
mod stations;
mod text;

use serde::Serialize;
use ts_rs::TS;

use crate::payload::{Run, TypeInfo};

pub use change::{OutlineChange, OutlineReceipt, SchemeStation, ThreadAt};
pub(crate) use snapshot::{Snapshot, SnapshotInput};
pub(crate) use stations::heading;
pub(crate) use text::{OutlineInput, move_check, read};

/// Where a station or a unit stands, said by its shape in the views: full, half or empty (`.vv-st`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum OutlineState {
    /// Published: every unit of a station, or the unit.
    Published,
    /// Under way: a station with something published or written, a unit with words.
    Draft,
    /// Still to write.
    ToWrite,
}

/// A stretch of a sentence of the outline, with its marks and the root it names when it is a name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OutlineSegment {
    /// The words.
    pub text: String,
    /// Whether they are in italic.
    pub italic: bool,
    /// Whether they are in bold.
    pub bold: bool,
    /// The root they name.
    pub root: Option<String>,
}

/// Someone who tells part of the work: a point of view, with its thread tone (1 to 4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OutlineNarrator {
    /// The root.
    pub root: String,
    /// Its name.
    pub name: String,
    /// Its thread tone, 1 to 4.
    pub tone: u8,
}

/// A group of a station (a chapter), with who tells it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OutlineGroup {
    /// The branch.
    pub id: String,
    /// Its number as written, when its type numbers it.
    pub number: Option<String>,
    /// Its label.
    pub label: String,
    /// Who tells it.
    pub narrator: Option<String>,
    /// Their thread tone.
    pub tone: Option<u8>,
}

/// A root a unit's line names, for its initials.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OutlineRoot {
    /// The root.
    pub id: String,
    /// Its name.
    pub name: String,
}

/// A unit of a station (a part or an eve): what the strip of the open station and the Tablero's cards show.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OutlineUnit {
    /// The branch.
    pub id: String,
    /// Whether it is the station's eve.
    pub eve: bool,
    /// The group it is in, by its place in the station's groups.
    pub group: Option<u32>,
    /// How the outline names it in short: «7 (I)», or its type's label for an eve («Víspera»).
    pub code: String,
    /// Its name on a card of the strip: «7 (I)», «Víspera · Lucía».
    pub title: String,
    /// Its name on a card of the Tablero: «Parte (I)», «Víspera · Lucía».
    pub card: String,
    /// Where it stands.
    pub state: OutlineState,
    /// The day it was published, as `YYYY-MM-DD`.
    pub published_on: Option<String>,
    /// The day it is planned for, as `YYYY-MM-DD`.
    pub planned: Option<String>,
    /// Who tells it.
    pub narrator: Option<String>,
    /// Their thread tone.
    pub tone: Option<u8>,
    /// Its one line, from the outline's paragraph whose lead names it.
    pub line: Vec<Run>,
    /// That paragraph, as the editor names it: a double click edits it in place.
    pub line_block: Option<String>,
    /// The roots its line names.
    pub roots: Vec<OutlineRoot>,
    /// The lines of the Recorrido it names, by their place in the view's lines.
    pub lines: Vec<u32>,
    /// Whether it is where the author resumes.
    pub current: bool,
    /// Whether it can move: nothing in it is published.
    pub movable: bool,
    /// How long its text takes to read; none when it has no words.
    pub reading_minutes: Option<u32>,
}

/// Someone a unit can be told by: a root of a type that is present in scenes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OutlineVoice {
    /// The root.
    pub root: String,
    /// Its name.
    pub name: String,
}

/// The kind of thread an author adds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OutlineThreadType {
    /// The root type.
    pub id: String,
    /// Its name, as the kit writes it.
    pub label: String,
}

/// Where a line of the Recorrido appears at one station.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OutlineMark {
    /// The line, by its place in the view's lines.
    pub line: u32,
    /// 2 when the outline's section or the station's own plan names it, 1 when only the text of its units does.
    pub strength: u8,
    /// What the outline keeps for the end about it, at the last station, or the turning point a reading rule names
    /// at this one.
    pub key: Option<String>,
    /// Whether the key is a turning point («La red no sale entera ni una vez») and not what is kept for the end.
    pub turning: bool,
}

/// A station of the Recorrido (an episode), with everything that stands under it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OutlineStation {
    /// The branch.
    pub id: String,
    /// Its number as written.
    pub number: Option<String>,
    /// Its name under the stop: its title, or its label.
    pub name: String,
    /// Its heading over the strip: «Episodio 4 · La carta perdida».
    pub heading: String,
    /// Where it stands.
    pub state: OutlineState,
    /// Its first story day, as `YYYY-MM-DD`.
    pub from: Option<String>,
    /// Its last story day, when it spans more than one.
    pub to: Option<String>,
    /// Its groups, in reading order.
    pub groups: Vec<OutlineGroup>,
    /// Whether it has an eve.
    pub has_eve: bool,
    /// Who tells its eve, when something says it.
    pub eve_narrator: Option<String>,
    /// Its units, in reading order.
    pub units: Vec<OutlineUnit>,
    /// What the outline says it tells: the first paragraph of its section.
    pub summary: String,
    /// Where each line appears in it.
    pub marks: Vec<OutlineMark>,
}

/// A line of the Recorrido: a root of the kit's line types.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OutlineLine {
    /// The root.
    pub root: String,
    /// Its name.
    pub name: String,
    /// What it is, in the kit's words: «hilo», «personaje».
    pub kind: String,
    /// Its thread tone, 1 to 4.
    pub tone: u8,
    /// Whether it is drawn until the author chooses: the first four the outline names that appear somewhere.
    pub shown: bool,
}

/// One of the outline's own reading rules.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OutlineRuleView {
    /// The paragraph or list it is in, as the editor names it.
    pub block_id: String,
    /// Its name in bold.
    pub title: Option<String>,
    /// What follows.
    pub body: Vec<Run>,
}

/// The outline's reading rules («Cómo leerla»).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OutlineRulesView {
    /// The heading's words.
    pub title: String,
    /// The rules.
    pub rules: Vec<OutlineRuleView>,
}

/// The Escaleta as its views draw it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OutlineView {
    /// Who a unit can be told by.
    pub people: Vec<OutlineVoice>,
    /// What the author places at stations when she adds a thread: the kit's first line type, when it has one.
    pub thread_type: Option<OutlineThreadType>,
    /// What a thread does at a station, from the lightest to the key moment.
    pub mark_words: Vec<String>,
    /// What the work calls its outline: the author's name for it, or the kit's («Escaleta», «Índice»).
    pub name: String,
    /// What the «?» beside the name says.
    pub help: String,
    /// The work's title.
    pub title: String,
    /// The work in one sentence, where the outline or the Semilla says it.
    pub premise: Vec<OutlineSegment>,
    /// The outline's paragraph it comes from.
    pub premise_block: Option<String>,
    /// The type of the stations.
    pub station_type: TypeInfo,
    /// The type of their groups, when the kit has one.
    pub group_type: Option<TypeInfo>,
    /// The type of their eves, when the kit has one.
    pub eve_type: Option<TypeInfo>,
    /// The type of their units: what «Añadir» adds.
    pub unit_type: TypeInfo,
    /// What the row of the eves says under its name: «la cuenta un secundario».
    pub eve_hint: Option<String>,
    /// What orders the stations: «por fecha de la historia».
    pub axis_hint: String,
    /// What the lines are, in the kit's words: «Tramas y personajes».
    pub lines_label: String,
    /// The three state words: published, under way, to write.
    pub states: Vec<String>,
    /// The words a key moment's tooltip opens with: «Se guarda para el final».
    pub kept_label: String,
    /// Who tells the work, in the order they first do: the legend of the points of view.
    pub narrators: Vec<OutlineNarrator>,
    /// The stations, left to right.
    pub stations: Vec<OutlineStation>,
    /// The lines the author can draw.
    pub lines: Vec<OutlineLine>,
    /// The station being written: «Estás aquí».
    pub here: Option<u32>,
    /// How many groups the stations hold.
    pub groups: u32,
    /// How many units.
    pub units: u32,
    /// How many of them are published.
    pub published: u32,
    /// The story's first day.
    pub from: Option<String>,
    /// The story's last day.
    pub to: Option<String>,
    /// The outline's reading rules, when it has them.
    pub rules: Option<OutlineRulesView>,
}

/// How a move breaks the story's chronology.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum OutlineBreak {
    /// What moves happens before the days of the place it lands in.
    BeforePlace,
    /// It happens after them.
    AfterPlace,
    /// It would be read after something that happens later.
    BeforePrevious,
    /// It would be read before something that happens earlier.
    AfterNext,
}

/// What Vivarium says before a part lands somewhere else: whether the move breaks the story's chronology, and the days
/// that say so. Nothing is written.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OutlineMoveCheck {
    /// How it breaks it; none when it keeps it, or when the days that would say so are not known.
    pub breaks: Option<OutlineBreak>,
    /// How the outline names what moves: «7 (I)».
    pub part: String,
    /// Its first story day.
    pub from: Option<String>,
    /// Its last story day.
    pub to: Option<String>,
    /// The station it lands in.
    pub place: Option<String>,
    /// That station's first day.
    pub place_from: Option<String>,
    /// Its last day.
    pub place_to: Option<String>,
    /// The unit beside it whose day breaks the order.
    pub neighbour: Option<String>,
    /// That unit's day.
    pub neighbour_day: Option<String>,
}

/// What the work calls its outline, and what its kit calls it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OutlineNaming {
    /// The name the work's screens use.
    pub name: String,
    /// The kit's name, which an empty name goes back to.
    pub kit_name: String,
}

pub(crate) fn declarations(config: &ts_rs::Config) -> [String; 21] {
    [
        OutlineState::decl(config),
        OutlineSegment::decl(config),
        OutlineNarrator::decl(config),
        OutlineGroup::decl(config),
        OutlineRoot::decl(config),
        OutlineUnit::decl(config),
        OutlineMark::decl(config),
        OutlineStation::decl(config),
        OutlineLine::decl(config),
        OutlineRuleView::decl(config),
        OutlineRulesView::decl(config),
        OutlineView::decl(config),
        OutlineBreak::decl(config),
        OutlineMoveCheck::decl(config),
        OutlineNaming::decl(config),
        OutlineVoice::decl(config),
        OutlineThreadType::decl(config),
        change::OutlineChange::decl(config),
        change::ThreadAt::decl(config),
        change::SchemeStation::decl(config),
        change::OutlineReceipt::decl(config),
    ]
}

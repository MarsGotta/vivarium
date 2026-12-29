//! «Dónde estamos» as its view draws it (canvas DocDonde, spec P19): what is to be written today, the run of the
//! work's plans, the delivery calendar, what came out and what was decided this week, what is pending and the
//! note of the last session. Everything is read from the work's files and versions, or recognised in
//! `where-we-are.md`; nothing is asked of a model and nothing is written. Every day is the author's own: the
//! moment and her offset from UTC come from the app, and the engine never asks for the time.

use std::path::Path;

use serde::Serialize;
use ts_rs::TS;
use vivarium_core::{
    CalendarDay as Day, Document, Kit, Numerals, Status, field, split, word_count,
};

use super::Engine;
use crate::error::EngineError;
use crate::payload::TypeInfo;
use crate::point_of_view::Narrators;
use crate::store::{self, Directory};
use crate::tree::{self, Node};

mod since;
mod text;

pub(super) use since::{Opening, SinceItem};

/// A day as the view says it; the interface only names it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WhereDay {
    /// The day as `YYYY-MM-DD`, for whatever needs to tell days apart; never shown as such.
    pub date: String,
    /// The day of the month.
    pub day: u32,
    /// The month, 1 to 12.
    pub month: u32,
    /// The day of the week, Sunday first (0).
    pub weekday: u8,
    /// How many days before today it is: 0 today, 1 yesterday, negative for a day still to come.
    pub days_ago: i32,
}

/// A moment as the view says it: its day and its time on the author's clock.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ViewMoment {
    pub day: WhereDay,
    /// «23:40».
    pub time: String,
    /// The hour alone, for «a la 1:05».
    pub hour: u32,
}

/// «Hoy toca»: the part to write today and how far it is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TodayPart {
    /// What «Seguir escribiendo» and «Preparar» open.
    pub branch_id: String,
    /// How a line names it in short: «8 (III)».
    pub name: String,
    /// Who tells it, when its file or the one around it says.
    pub point_of_view: Option<String>,
    /// Its type, for «Preparar la parte».
    pub level: TypeInfo,
    /// The plan around it, as its file holds it: the view takes the item that names the part.
    pub plan: Option<String>,
    /// The words a plan names the part by: «8 (III)», «Parte (III)».
    pub plan_names: Vec<String>,
    /// When the author last wrote in it, when it is where she left off.
    pub left_at: Option<ViewMoment>,
    /// The words it holds.
    pub words: u32,
    /// «unas N palabras»: the usual length of the published parts, to the nearest hundred; none when none is published.
    pub usual_words: Option<u32>,
    /// How long its text takes to read.
    pub reading_minutes: u32,
}

/// Where a stop of the run stands, drawn by shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum StopState {
    /// Everything in it is published.
    Published,
    /// It holds what is written now.
    Current,
    /// Still to come.
    Ahead,
}

/// One stop of the run: a branch that holds a plan, such as an episode.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SeasonStop {
    pub branch_id: String,
    /// What the dot says: its number, or its place in the run.
    pub number: String,
    pub state: StopState,
}

/// «La temporada»: the work's plans in order and how much of it is out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Season {
    /// What the kit calls the run, «La temporada»; none when it names nothing (the view says the work's title).
    pub whole: Option<String>,
    /// The type of the stops, «episodio».
    pub level: Option<TypeInfo>,
    pub stops: Vec<SeasonStop>,
    /// The place of the current stop, from 1.
    pub current: Option<u32>,
    /// How many parts are published, and how many the work has.
    pub published: u32,
    pub total: u32,
    /// The outline, when the work has one: «Abrir la escaleta».
    pub outline_id: Option<String>,
}

/// «Esta semana»: the parts published from six days ago to today, and on how many days.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Week {
    pub parts: u32,
    pub days: u32,
}

/// «A este ritmo Pleamar sale el 6 de enero».
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Forecast {
    /// The last stop's title, or its label; the last part's name when the work has no plans.
    pub name: String,
    pub day: WhereDay,
}

/// Where the author stands against her calendar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum BufferState {
    /// «Sin colchón: vas al día».
    OnTime,
    /// Parts ready for the days after today.
    Ahead,
    /// Parts not out whose day has passed.
    Behind,
}

/// How a day of the strip is drawn: by shape, never by colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum StripState {
    /// Something came out that day: a full dot.
    Published,
    /// Today.
    Today,
    /// A day to come with a part planned: an empty dot.
    Planned,
    /// A day gone with a part planned that is not out: a dashed dot.
    Missed,
    /// Nothing planned and nothing out.
    Quiet,
}

/// One day of the strip.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct StripDay {
    pub day: WhereDay,
    pub state: StripState,
    /// Whether something came out that day (today included).
    pub published: bool,
    /// The parts out or planned that day.
    pub names: Vec<String>,
}

/// The delivery calendar from Cuaderno › Entregas: the plan's line, the buffer and the strip of days.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DeliveryPlan {
    /// The parts planned from today on.
    pub parts: u32,
    /// How many a day, when every day of the plan holds the same.
    pub per_day: Option<u32>,
    /// The last day planned, when one is today or later.
    pub until: Option<WhereDay>,
    pub buffer: BufferState,
    /// The parts ahead or behind.
    pub buffer_parts: u32,
    /// From six days ago to the last day planned.
    pub days: Vec<StripDay>,
}

/// «Desde el miércoles 9»: what came out and what was decided, newest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Since {
    pub from: WhereDay,
    pub items: Vec<SinceItem>,
}

/// Where a decision's old version is still told.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PendingDecisions {
    /// How many decisions are still to be carried into the text.
    pub count: u32,
    /// The newest one.
    pub decision_id: String,
    /// The first place that still tells what it replaced.
    pub place: crate::decisions::RetiredPlace,
    /// The day it was decided.
    pub decided: Option<WhereDay>,
}

/// «Hilos que se abrieron».
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PendingThreads {
    /// How many threads are open.
    pub count: u32,
    /// The one planted last.
    pub root_id: String,
    pub name: String,
    /// The part it was planted in.
    pub planted_in: Option<String>,
}

/// What is pending: decisions, threads and what the author practises.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Pending {
    pub decisions: Option<PendingDecisions>,
    pub threads: Option<PendingThreads>,
    /// The practice guide's line for now.
    pub practice: Option<String>,
}

/// The note the last session closed with, recognised in the text: its newest paragraph that opens with a day.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CloseNote {
    /// The paragraph after its bold opening, in Markdown.
    pub text: String,
    /// The day its opening names.
    pub day: WhereDay,
}

/// «Dónde estamos» as its view draws it.
#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WhereWeAreView {
    /// Today, for the heading: «Martes 15 de diciembre».
    pub today: WhereDay,
    /// The work comes out together: what counts is what is approved, month by month.
    pub together: bool,
    /// When the last cycle close was made: «la última, lun 14 dic a las 23:40».
    pub last_close: Option<ViewMoment>,
    pub today_part: Option<TodayPart>,
    pub season: Option<Season>,
    pub week: Option<Week>,
    pub forecast: Option<Forecast>,
    pub plan: Option<DeliveryPlan>,
    pub since: Since,
    pub pending: Pending,
    pub note: Option<CloseNote>,
    /// Every block of the text the view does not use, in order, with the ids the editor holds when the document is
    /// the open one: «Notas», drawn and edited in place as every view's.
    pub notes: Vec<crate::payload::Block>,
}

/// The types the view sends, for the generated bindings.
pub(crate) fn declarations(cfg: &ts_rs::Config) -> [String; 20] {
    [
        WhereDay::decl(cfg),
        ViewMoment::decl(cfg),
        TodayPart::decl(cfg),
        StopState::decl(cfg),
        SeasonStop::decl(cfg),
        Season::decl(cfg),
        Week::decl(cfg),
        Forecast::decl(cfg),
        BufferState::decl(cfg),
        StripState::decl(cfg),
        StripDay::decl(cfg),
        DeliveryPlan::decl(cfg),
        Opening::decl(cfg),
        SinceItem::decl(cfg),
        Since::decl(cfg),
        PendingDecisions::decl(cfg),
        PendingThreads::decl(cfg),
        Pending::decl(cfg),
        CloseNote::decl(cfg),
        WhereWeAreView::decl(cfg),
    ]
}

/// The furthest the strip of days reaches past its first day.
const STRIP_DAYS: i64 = 28;

/// The author's clock: today, and how a moment reads on it.
pub(super) struct Clock<'a> {
    zone: &'a dyn Fn(i64) -> i32,
    today: Day,
}

impl<'a> Clock<'a> {
    pub(super) fn new(now: u32, zone: &'a dyn Fn(i64) -> i32) -> Self {
        let at = i64::from(now);
        Self {
            zone,
            today: Day::of_moment(at, zone(at)),
        }
    }

    fn day(&self, day: Day) -> WhereDay {
        let (_, month, of_month) = day.civil();
        WhereDay {
            date: day.iso(),
            day: of_month,
            month,
            weekday: day.weekday(),
            days_ago: i32::try_from(self.today.since(day)).unwrap_or(i32::MAX),
        }
    }

    fn moment(&self, seconds: u32) -> ViewMoment {
        let at = i64::from(seconds);
        let offset = (self.zone)(at);
        let (hour, minute) = vivarium_core::clock_time(at, offset);
        ViewMoment {
            day: self.day(Day::of_moment(at, offset)),
            time: format!("{hour}:{minute:02}"),
            hour,
        }
    }
}

impl Engine {
    /// «Dónde estamos» as its view draws it, on the author's clock: `now` in seconds since 1970 and `zone` her
    /// offset from UTC, in seconds east, at any moment. Nothing is written and nothing asks a model.
    ///
    /// # Errors
    /// When the app was not launched on a space or the work is not there.
    pub fn where_we_are_view(
        &self,
        work_id: &str,
        now: u32,
        zone: &dyn Fn(i64) -> i32,
    ) -> Result<WhereWeAreView, EngineError> {
        let work = self.work(work_id)?;
        let space = self.root()?;
        let directory = Directory::open(&work)?;
        let kit = self.work_kit(&work);
        let clock = Clock::new(now, zone);
        let nodes = tree::scan_open(&directory, &kit);
        let tellers = self.narrator_names(&work, &directory, &nodes);
        let together = !crate::kit::installments(&kit, &work);
        let mut read = Read::of(&directory, &kit, nodes, tellers);
        if together {
            read.count_approvals(&directory);
        }
        let follow = tree::last_changed(&work, &read.nodes, &kit);
        let today = read.today_index(follow.map(|(at, _)| at));
        let document = self.where_document(work_id, &directory);
        let (note, notes) = document.as_deref().map_or((None, Vec::new()), |document| {
            text::recognised(document, &kit.bring_in.retired.months, clock.today)
        });
        Ok(WhereWeAreView {
            today: clock.day(clock.today),
            together,
            last_close: last_close(&space, &work).map(|at| clock.moment(at)),
            today_part: today.map(|at| read.today_part(&directory, at, follow, &clock)),
            season: read.season(today, crate::kit::whole_name(&kit), outline_id(&directory)),
            week: read.week(window(together, clock.today), clock.today),
            forecast: read.forecast(&clock).filter(|_| !together),
            plan: read.plan(&clock),
            since: since::since(
                &read,
                &self.decided(&directory, &work),
                window(together, clock.today),
                &clock,
            ),
            pending: self.pending(work_id, (&space, &directory, &work), (&read, &clock)),
            note: note.map(|(text, day)| CloseNote {
                text,
                day: clock.day(day),
            }),
            notes: document.as_deref().map_or_else(Vec::new, |document| {
                let shown = super::blocks_of(document);
                notes
                    .iter()
                    .filter_map(|&at| shown.get(at).cloned())
                    .collect()
            }),
        })
    }

    /// `where-we-are.md` as the editor holds it, when it is the open document, so that a note names the paragraph the
    /// editor edits; else as it is saved.
    fn where_document(
        &self,
        work_id: &str,
        directory: &Directory,
    ) -> Option<std::sync::Arc<vivarium_core::Document>> {
        let state = super::lock(&self.state);
        let open = state
            .open
            .as_ref()
            .filter(|open| open.work_id == work_id && text::is_where_we_are(&open.branch_id));
        match open {
            Some(open) => Some(open.document.clone()),
            None => text::saved(directory).map(std::sync::Arc::new),
        }
    }

    /// The names of who tells each branch of the work, from its file or the one around it.
    fn narrator_names(&self, work: &Path, directory: &Directory, nodes: &[Node]) -> NarratorNames {
        let told = Narrators::read(directory, nodes);
        let catalogue = crate::roots::catalogue(work, &self.root_types_for(work)).ok();
        (0..nodes.len())
            .map(|at| {
                let (id, _) = told.of(at)?;
                let found = catalogue
                    .as_ref()
                    .and_then(|found| found.roots.iter().find(|root| root.id == id));
                Some(found.map_or_else(|| id.to_owned(), |root| root.name.clone()))
            })
            .collect()
    }

    /// The decisions the author recorded, for the days they were decided on.
    fn decided(&self, directory: &Directory, work: &Path) -> Vec<crate::decisions::PlotDecision> {
        crate::kit::decisions(self.kit_for(work))
            .map(|config| crate::decisions::plot_decisions(directory, &config))
            .unwrap_or_default()
    }

    fn pending(
        &self,
        work_id: &str,
        (space, directory, work): (&Path, &Directory, &Path),
        (read, clock): (&Read, &Clock<'_>),
    ) -> Pending {
        let kit = self.kit_for(work);
        Pending {
            decisions: text::pending_decisions(directory, kit, clock),
            threads: self
                .work_timeline(work_id, None, None)
                .ok()
                .and_then(|timeline| text::newest_thread(&timeline, read)),
            practice: practice_now(space, kit),
        }
    }
}

type NarratorNames = Vec<Option<String>>;

/// From when what came out is told: the week that ends today, or the month of a work that comes out together.
fn window(together: bool, today: Day) -> Day {
    if together {
        today.first_of_month()
    } else {
        vivarium_core::week_start(today)
    }
}

/// A field of a branch file's front matter.
fn prose_field(directory: &Directory, id: &str, key: &str) -> Option<String> {
    let source = String::from_utf8(directory.read(Path::new(id)).ok()?).ok()?;
    field(split(&source).front, key)
}

/// The work's tree and what the view needs of each branch, read once.
pub(super) struct Read {
    pub(super) nodes: Vec<Node>,
    /// The branches that are what gets published (or, when the work publishes nothing, its texts), in order.
    pub(super) units: Vec<usize>,
    words: Vec<u32>,
    tellers: NarratorNames,
}

impl Read {
    fn of(directory: &Directory, kit: &Kit, nodes: Vec<Node>, tellers: NarratorNames) -> Self {
        let publishes = nodes.iter().any(|node| kit.is_publishable(&node.level.id));
        let units: Vec<usize> = (0..nodes.len())
            .filter(|&at| {
                nodes[at].dir.is_none() && (!publishes || kit.is_publishable(&nodes[at].level.id))
            })
            .collect();
        let words = nodes
            .iter()
            .map(|node| {
                if node.dir.is_some() {
                    return 0;
                }
                directory
                    .read(Path::new(&node.id))
                    .ok()
                    .and_then(|bytes| String::from_utf8(bytes).ok())
                    .map_or(0, |source| word_count(split(&source).body))
            })
            .collect();
        Self {
            nodes,
            units,
            words,
            tellers,
        }
    }

    /// In a work that comes out together an approved text has come out, the day it says it was approved, and
    /// what holds the texts are the stops of the run.
    fn count_approvals(&mut self, directory: &Directory) {
        for &at in &self.units {
            let node = &mut self.nodes[at];
            if !node.firm {
                continue;
            }
            node.published_on = prose_field(directory, &node.id, crate::publication::APPROVED_ON);
            node.saved_status = Some(Status::Stable);
        }
        let holders: Vec<usize> = self
            .units
            .iter()
            .filter_map(|&at| self.nodes[at].parent)
            .collect();
        for at in holders {
            self.nodes[at].level.holds_plan = true;
        }
    }

    /// The day the branch was published, when it is.
    pub(super) fn published_on(&self, at: usize) -> Option<Day> {
        let node = &self.nodes[at];
        node.published()
            .then(|| node.published_on.as_deref().and_then(Day::from_iso))
            .flatten()
    }

    /// The day the branch is planned for, when it has one.
    pub(super) fn planned(&self, at: usize) -> Option<Day> {
        self.nodes[at].planned.as_deref().and_then(Day::from_iso)
    }

    /// Whether the branch is still being written: neither approved, scheduled nor published.
    fn drafting(&self, at: usize) -> bool {
        !matches!(
            self.nodes[at].saved_status,
            Some(Status::Approved | Status::Scheduled | Status::Stable)
        )
    }

    /// The part to write today: the one still being written with the earliest day planned; else the one the
    /// author last wrote in, when it is still being written; else the first still being written.
    fn today_index(&self, follow: Option<usize>) -> Option<usize> {
        let drafts: Vec<usize> = self
            .units
            .iter()
            .copied()
            .filter(|&at| self.drafting(at))
            .collect();
        drafts
            .iter()
            .filter_map(|&at| Some((self.planned(at)?, at)))
            .min()
            .map(|(_, at)| at)
            .or_else(|| follow.filter(|at| drafts.contains(at)))
            .or_else(|| drafts.first().copied())
    }

    /// How a line names a branch in short: «8 (III)» for a part its chapter numbers, its label otherwise.
    pub(super) fn name(&self, at: usize) -> String {
        let node = &self.nodes[at];
        let parent = node
            .parent
            .and_then(|parent| self.nodes[parent].number_text());
        match (node.number_text(), &node.title, parent) {
            (Some(own), None, Some(parent))
                if node.level.numbering.numerals == Numerals::RomanParenthesized =>
            {
                format!("{parent} ({own})")
            }
            _ => node.label.clone(),
        }
    }

    pub(super) fn teller(&self, at: usize) -> Option<&str> {
        self.tellers.get(at)?.as_deref()
    }

    fn today_part(
        &self,
        directory: &Directory,
        at: usize,
        follow: Option<(usize, u32)>,
        clock: &Clock<'_>,
    ) -> TodayPart {
        let node = &self.nodes[at];
        let name = self.name(at);
        let mut plan_names = vec![name.clone()];
        if node.label != name {
            plan_names.push(node.label.clone());
        }
        let published: Vec<u32> = self
            .units
            .iter()
            .filter(|&&unit| self.nodes[unit].published())
            .map(|&unit| self.words[unit])
            .collect();
        TodayPart {
            reading_minutes: directory
                .read(Path::new(&node.id))
                .ok()
                .and_then(|bytes| String::from_utf8(bytes).ok())
                .map_or(0, |source| {
                    crate::engine::reading_minutes(&Document::parse(source))
                }),
            branch_id: node.id.clone(),
            name,
            point_of_view: self.teller(at).map(str::to_owned),
            level: TypeInfo::from(&node.level),
            plan: tree::plan_of(&self.nodes, at)
                .and_then(|plan| prose(directory, &self.nodes[plan].id)),
            plan_names,
            left_at: follow
                .filter(|(followed, _)| *followed == at && self.words[at] > 0)
                .map(|(_, seconds)| clock.moment(seconds)),
            words: self.words[at],
            usual_words: vivarium_core::typical_length(&published),
        }
    }

    /// The branches that hold a plan, in order: the stops of the run.
    pub(super) fn holders(&self) -> Vec<usize> {
        (0..self.nodes.len())
            .filter(|&at| self.nodes[at].level.holds_plan)
            .collect()
    }

    /// Whether everything a branch that holds a plan holds is published, and it holds something.
    pub(super) fn complete(&self, holder: usize) -> bool {
        let mut inside = self
            .units
            .iter()
            .filter(|&&at| tree::plan_of(&self.nodes, at) == Some(holder))
            .peekable();
        inside.peek().is_some() && inside.all(|&at| self.nodes[at].published())
    }

    fn season(
        &self,
        today: Option<usize>,
        whole: Option<String>,
        outline_id: Option<String>,
    ) -> Option<Season> {
        let holders = self.holders();
        if self.units.is_empty() && holders.is_empty() {
            return None;
        }
        let current = today
            .and_then(|at| tree::plan_of(&self.nodes, at))
            .or_else(|| holders.iter().copied().find(|&at| !self.complete(at)));
        let stops = holders
            .iter()
            .enumerate()
            .map(|(place, &at)| SeasonStop {
                branch_id: self.nodes[at].id.clone(),
                number: self.nodes[at]
                    .number_text()
                    .unwrap_or_else(|| (place + 1).to_string()),
                state: if self.complete(at) {
                    StopState::Published
                } else if Some(at) == current {
                    StopState::Current
                } else {
                    StopState::Ahead
                },
            })
            .collect();
        Some(Season {
            whole,
            level: holders
                .first()
                .map(|&at| TypeInfo::from(&self.nodes[at].level)),
            stops,
            current: holders
                .iter()
                .position(|&at| Some(at) == current)
                .and_then(|place| u32::try_from(place + 1).ok()),
            published: count(self.units.iter().filter(|&&at| self.nodes[at].published())),
            total: count(self.units.iter()),
            outline_id,
        })
    }

    /// Every day a part came out, one per part.
    pub(super) fn published_days(&self) -> Vec<Day> {
        self.units
            .iter()
            .filter_map(|&at| self.published_on(at))
            .collect()
    }

    fn week(&self, from: Day, today: Day) -> Option<Week> {
        let (parts, days) = vivarium_core::came_out(&self.published_days(), from, today);
        (parts > 0).then_some(Week { parts, days })
    }

    fn forecast(&self, clock: &Clock<'_>) -> Option<Forecast> {
        let published = self.published_days();
        let (parts, _) = vivarium_core::week(&published, clock.today);
        let left = count(self.units.iter().filter(|&&at| !self.nodes[at].published()));
        let day =
            vivarium_core::forecast(clock.today, left, parts, published.contains(&clock.today))?;
        let name = match self.holders().last() {
            Some(&last) => self.nodes[last]
                .title
                .clone()
                .unwrap_or_else(|| self.nodes[last].label.clone()),
            None => self.name(*self.units.last()?),
        };
        Some(Forecast {
            name,
            day: clock.day(day),
        })
    }

    /// The parts not out that have a day: each with its day, whether its text is ready, and where it is.
    fn planned_parts(&self) -> Vec<(Day, bool, usize)> {
        self.units
            .iter()
            .filter(|&&at| !self.nodes[at].published())
            .filter_map(|&at| {
                let ready = matches!(
                    self.nodes[at].saved_status,
                    Some(Status::Approved | Status::Scheduled)
                );
                Some((self.planned(at)?, ready, at))
            })
            .collect()
    }

    fn plan(&self, clock: &Clock<'_>) -> Option<DeliveryPlan> {
        let planned = self.planned_parts();
        if planned.is_empty() {
            return None;
        }
        let days: Vec<Day> = planned.iter().map(|(day, _, _)| *day).collect();
        let rhythm = vivarium_core::rhythm(&days, clock.today);
        let ready: Vec<(Day, bool)> = planned
            .iter()
            .map(|(day, ready, _)| (*day, *ready))
            .collect();
        let (buffer, buffer_parts) = match vivarium_core::buffer(&ready, clock.today) {
            vivarium_core::Buffer::OnTime => (BufferState::OnTime, 0),
            vivarium_core::Buffer::Ahead(parts) => (BufferState::Ahead, parts),
            vivarium_core::Buffer::Behind(parts) => (BufferState::Behind, parts),
        };
        let last = rhythm.map_or(clock.today, |found| found.until.max(clock.today));
        Some(DeliveryPlan {
            parts: rhythm.map_or(0, |found| found.parts),
            per_day: rhythm.and_then(|found| found.per_day),
            until: rhythm.map(|found| clock.day(found.until)),
            buffer,
            buffer_parts,
            days: self.strip(&planned, last, clock),
        })
    }

    fn strip(&self, planned: &[(Day, bool, usize)], last: Day, clock: &Clock<'_>) -> Vec<StripDay> {
        let first = vivarium_core::week_start(clock.today);
        let last = last.min(first.plus(STRIP_DAYS - 1));
        (0..=last.since(first))
            .map(|offset| {
                let day = first.plus(offset);
                let out: Vec<String> = self
                    .units
                    .iter()
                    .filter(|&&at| self.published_on(at) == Some(day))
                    .map(|&at| self.name(at))
                    .collect();
                let due: Vec<String> = planned
                    .iter()
                    .filter(|(planned, _, _)| *planned == day)
                    .map(|&(_, _, at)| self.name(at))
                    .collect();
                let state = strip_state(day, clock.today, !out.is_empty(), !due.is_empty());
                StripDay {
                    day: clock.day(day),
                    state,
                    published: !out.is_empty(),
                    names: out.into_iter().chain(due).collect(),
                }
            })
            .collect()
    }
}

fn strip_state(day: Day, today: Day, out: bool, due: bool) -> StripState {
    if day == today {
        StripState::Today
    } else if out {
        StripState::Published
    } else if due && day > today {
        StripState::Planned
    } else if due {
        StripState::Missed
    } else {
        StripState::Quiet
    }
}

fn count<T>(items: impl Iterator<Item = T>) -> u32 {
    u32::try_from(items.count()).unwrap_or(u32::MAX)
}

/// The text of a branch after its front matter, when it says something.
fn prose(directory: &Directory, id: &str) -> Option<String> {
    let source = String::from_utf8(directory.read(Path::new(id)).ok()?).ok()?;
    let body = split(&source).body.trim();
    (!body.is_empty()).then(|| body.to_owned())
}

/// The outline's file, when the work has one.
fn outline_id(directory: &Directory) -> Option<String> {
    const OUTLINE: &str = "outline.md";
    directory
        .read(Path::new(OUTLINE))
        .ok()
        .map(|_| OUTLINE.to_owned())
}

/// When the newest cycle close that saved something in the work was made.
fn last_close(space: &Path, work: &Path) -> Option<u32> {
    let folder = work.strip_prefix(space).ok()?.to_str()?;
    store::last_close(space, folder)
}

/// What the author's practice guide says she practises now, when the kit keeps a guide and it says.
fn practice_now(space: &Path, kit: &Kit) -> Option<String> {
    let config = crate::kit::preparation(kit)?;
    let guide = Directory::open(space)
        .ok()?
        .read(Path::new(&config.practice_guide))
        .ok()?;
    vivarium_core::practice_now(&String::from_utf8(guide).ok()?, &config.practice_now)
}

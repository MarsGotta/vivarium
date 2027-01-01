//! «Dónde estamos» as its view draws it (canvas DocDonde, spec P19): what is to be written today, the run of the
//! work's plans, the delivery calendar, what came out and what was decided this week, what is pending and the
//! note of the last session. Everything is read from the work's files and versions, or recognised in
//! `where-we-are.md`; nothing is asked of a model and nothing is written. Every day is the author's own: the
//! moment and her offset from UTC come from the app, and the engine never asks for the time.

mod since;
mod text;

pub(crate) use since::{Opening, SinceItem};

use std::path::Path;

use serde::Serialize;
use ts_rs::TS;
use vivarium_core::Kit;

use crate::base::error::EngineError;
use crate::engine::Engine;
use crate::kit;
use crate::notebook::decisions::Recorded;
use crate::store::Directory;
use crate::story::where_we_are::{
    BufferState, Clock, CloseNote, DeliveryPlan, Forecast, NarratorNames, Pending,
    PendingDecisions, PendingThreads, Read, Season, SeasonStop, StopState, StripDay, StripPart,
    StripState, TodayPart, ViewMoment, Week, WhereDay, last_close, outline_id, practice_now,
    window,
};
use crate::text::blocks;
use crate::text::payload::Block;
use crate::tree::{self, Node};
use crate::writing::point_of_view::{Narrators, names_of};

/// «Desde el miércoles 9»: what came out and what was decided, newest first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Since {
    pub from: WhereDay,
    pub items: Vec<SinceItem>,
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
    pub notes: Vec<Block>,
}

/// The types the view sends, for the generated bindings.
pub(crate) fn declarations(cfg: &ts_rs::Config) -> [String; 21] {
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
        StripPart::decl(cfg),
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

/// The blocks of `document` at `places`, as the editor holds them.
fn blocks_at(document: &vivarium_core::Document, places: &[usize]) -> Vec<Block> {
    let shown = blocks::blocks_of(document);
    places
        .iter()
        .filter_map(|&at| shown.get(at).cloned())
        .collect()
}

/// What of `where-we-are.md` the view shows: the note the last session closed with, and what goes under «Notas».
fn noted(
    document: Option<&vivarium_core::Document>,
    kit: &Kit,
    clock: &Clock<'_>,
) -> (Option<CloseNote>, Vec<Block>) {
    let Some(document) = document else {
        return (None, Vec::new());
    };
    let months = &kit.bring_in.retired.months;
    let (note, notes) = crate::story::where_we_are::text::recognised(document, months, clock.today);
    let note = note.and_then(|(at, text, day)| {
        Some(CloseNote {
            block_id: document.blocks().get(at)?.id.clone(),
            text,
            day: clock.day(day),
        })
    });
    (note, blocks_at(document, &notes))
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
        let opened = self.opened_work(&work)?;
        let (directory, kit) = (opened.directory().clone(), opened.kit());
        let clock = Clock::new(now, zone);
        let told = Narrators::opened(&opened);
        let count = opened.nodes().len();
        let tellers = names_of(&work, (0..count).map(|at| told.of(at).map(|(id, _)| id)));
        let together = !opened.files().installments(kit);
        let mut read = Read::of(&opened, tellers);
        if together {
            read.count_approvals(&opened);
        }
        let follow = tree::last_changed(&work, &read.nodes, kit);
        let today = read.today_index(follow.map(|(at, _)| at));
        let document = self.where_document(work_id, &directory);
        let (note, notes) = noted(document.as_deref(), kit, &clock);
        let recorded = kit::decisions(kit).map(|config| Recorded::read(&directory, &config));
        let decided = recorded.as_ref().map(Recorded::decisions);
        Ok(WhereWeAreView {
            today: clock.day(clock.today),
            together,
            last_close: last_close(&space, &work).map(|at| clock.moment(at)),
            today_part: today.map(|at| read.today_part(&directory, at, follow, &clock)),
            season: read.season(today, kit::whole_name(kit), outline_id(&directory)),
            week: read.week(window(together, clock.today), clock.today),
            forecast: read.forecast(&clock).filter(|_| !together),
            plan: read.plan(&clock),
            since: since::since(
                &read,
                &decided.unwrap_or_default(),
                window(together, clock.today),
                &clock,
            ),
            pending: self.pending(
                work_id,
                (&space, &directory, recorded.as_ref()),
                (&read, &clock),
            ),
            note,
            notes,
        })
    }

    /// `where-we-are.md` as the editor holds it, when it is the open document, so that a note names the paragraph the
    /// editor edits; else as it is saved.
    fn where_document(
        &self,
        work_id: &str,
        directory: &Directory,
    ) -> Option<std::sync::Arc<vivarium_core::Document>> {
        let state = self.state();
        let open = state.open.as_ref().filter(|open| {
            open.work_id() == work_id
                && crate::story::where_we_are::text::is_where_we_are(open.branch_id())
        });
        match open {
            Some(open) => Some(open.document().clone()),
            None => crate::story::where_we_are::text::saved(directory).map(std::sync::Arc::new),
        }
    }

    fn pending(
        &self,
        work_id: &str,
        (space, directory, recorded): (&Path, &Directory, Option<&Recorded>),
        (read, clock): (&Read, &Clock<'_>),
    ) -> Pending {
        let kit = &self.work_kit(directory.path());
        Pending {
            decisions: recorded
                .and_then(|recorded| text::pending_decisions(directory, kit, clock, recorded)),
            threads: self
                .work_timeline(work_id, None, None)
                .ok()
                .and_then(|timeline| text::newest_thread(&timeline, read)),
            practice: practice_now(space, kit),
        }
    }
}

/// The names of who tells each branch of the work, from its file or the one around it.
pub(crate) fn narrator_names(work: &Path, directory: &Directory, nodes: &[Node]) -> NarratorNames {
    let told = Narrators::read(directory, nodes);
    names_of(
        work,
        (0..nodes.len()).map(|at| told.of(at).map(|(id, _)| id)),
    )
}

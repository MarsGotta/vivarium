//! `read_setups`: what the story planted and has not paid, and what it pays without having planted,
//! each with the scene it stands in. Derived from the roots that track return and the scenes.

use serde_json::{Value, json};

use crate::story::setups::{self, SetupKind};
use crate::team::tools::calls::can_read;
use crate::team::tools::story::{Ctx, clip};
use crate::tree::opened::OpenedWork;

const MAX_ITEMS: usize = 40;
const QUOTE_CHARS: usize = 240;

pub(crate) fn read(ctx: &Ctx<'_>) -> Value {
    let mut found = setups::read(
        &OpenedWork::with_kit(ctx.work.clone(), &ctx.server.kit),
        &ctx.host.root_types,
    );
    found
        .items
        .retain(|item| !ctx.never.contains(&item.root_id));
    if !found.supported {
        return json!({ "supported": false, "items": [] });
    }
    let items = found
        .items
        .iter()
        .take(MAX_ITEMS)
        .map(|item| {
            // The sentence is the author's prose: only a part this run may read is quoted.
            let quote = can_read(ctx.server, ctx.work, &item.branch_id)
                .then(|| clip(&item.quote, QUOTE_CHARS).0);
            json!({
                "kind": match item.kind {
                    SetupKind::PaidWithoutSetup => "paidWithoutSetup",
                    SetupKind::PlantedNotPaid => "plantedNotPaid",
                },
                "root": item.root_id, "name": item.name, "type": item.type_id,
                "branch": item.branch_id, "part": item.part_label,
                "scene": { "index": item.scene_index, "id": item.scene_id, "place": item.place },
                "quote": quote,
            })
        })
        .collect::<Vec<_>>();
    json!({
        "supported": true,
        "items": items,
        "itemsTotal": found.items.len(),
        "truncated": found.items.len() > MAX_ITEMS,
        "note": "paidWithoutSetup: a thread, object or promise the author closed and the work names in one scene only, so nothing planted it. plantedNotPaid: one still open, named in one scene only, with parts told after it. If the part closing plants something that must come back, or pays something, propose the thread or the planting with propose_change on that root's body.",
    })
}

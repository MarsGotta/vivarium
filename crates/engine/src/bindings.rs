use ts_rs::{Config, TS};

use crate::payload::{
    AddOption, AddedBranch, ApiError, Block, BlockEdit, BranchNode, BranchStatus, BranchView, ErrorCode, Gender, LevelInfo, NodeStatus,
    OutsideChange, Run, SaveReceipt, SpaceStatus, WorkSummary, WorkView,
};

const HEADER: &str = "// Generated from the Rust payload types by `cargo run -p vivarium-app --example export_bindings`.\n\
// Do not edit by hand: change the Rust type and generate this file again.\n";

fn declarations(cfg: &Config) -> Vec<String> {
    vec![
        ErrorCode::decl(cfg),
        ApiError::decl(cfg),
        Gender::decl(cfg),
        LevelInfo::decl(cfg),
        NodeStatus::decl(cfg),
        BranchStatus::decl(cfg),
        WorkSummary::decl(cfg),
        SpaceStatus::decl(cfg),
        BranchNode::decl(cfg),
        WorkView::decl(cfg),
        Run::decl(cfg),
        Block::decl(cfg),
        BranchView::decl(cfg),
        BlockEdit::decl(cfg),
        SaveReceipt::decl(cfg),
        AddOption::decl(cfg),
        AddedBranch::decl(cfg),
        OutsideChange::decl(cfg),
    ]
}

/// The TypeScript declarations of every payload type, as the file the UI imports.
#[must_use]
pub fn bindings() -> String {
    let cfg = Config::new();
    let body: Vec<String> = declarations(&cfg).into_iter().map(|decl| format!("export {decl}\n")).collect();
    format!("{HEADER}\n{}", body.join("\n"))
}

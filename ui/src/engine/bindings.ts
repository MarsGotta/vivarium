// Generated from the Rust payload types by `cargo run -p vivarium-app --example export_bindings`.
// Do not edit by hand: change the Rust type and generate this file again.

export type ErrorCode = "notASpace" | "notFound" | "externalEditConflict" | "saveFailed" | "invalid" | "io";

export type ApiError = { 
/**
 * The stable code.
 */
code: ErrorCode, 
/**
 * Details for logs, never shown as they are.
 */
detail: string | null, };

export type Gender = "masculine" | "feminine";

export type LevelInfo = { 
/**
 * The kit's identifier for the level.
 */
id: string, 
/**
 * The capitalized name that starts a label.
 */
label: string, 
/**
 * The singular noun, lower case.
 */
noun: string, 
/**
 * The plural noun, lower case.
 */
plural: string, 
/**
 * The noun's gender.
 */
gender: Gender, };

export type NodeStatus = "draft" | "published" | "empty";

export type BranchStatus = "draft" | "published";

export type WorkSummary = { 
/**
 * The work's folder name, opaque to the UI.
 */
id: string, 
/**
 * The title in its `index.md`.
 */
title: string, 
/**
 * The name of the work's kit.
 */
kitName: string | null, };

export type SpaceStatus = { "kind": "none" } | { "kind": "notASpace", 
/**
 * The folder's name.
 */
folder: string, } | { "kind": "space", 
/**
 * The folder's name.
 */
folder: string, 
/**
 * The works it holds.
 */
works: Array<WorkSummary>, };

export type BranchNode = { 
/**
 * The branch's identifier, opaque to the UI.
 */
id: string, 
/**
 * The identifier of the branch it sits in.
 */
parentId: string | null, 
/**
 * How many branches it sits inside.
 */
depth: number, 
/**
 * Its level.
 */
level: LevelInfo, 
/**
 * Its label, such as «Parte (II)».
 */
label: string, 
/**
 * What the row says about it.
 */
status: NodeStatus | null, 
/**
 * Whether it holds other branches.
 */
container: boolean, };

export type WorkView = { 
/**
 * The work's identifier.
 */
id: string, 
/**
 * Its title.
 */
title: string, 
/**
 * The name of its kit.
 */
kitName: string | null, 
/**
 * The kit's levels, outermost first.
 */
levels: Array<LevelInfo>, 
/**
 * Its branches in tree order.
 */
nodes: Array<BranchNode>, };

export type Run = { 
/**
 * The text.
 */
text: string, 
/**
 * Whether it is bold.
 */
bold: boolean, 
/**
 * Whether it is italic.
 */
italic: boolean, };

export type Block = { "kind": "paragraph", 
/**
 * The block's identifier.
 */
id: string, 
/**
 * Its text.
 */
runs: Array<Run>, } | { "kind": "fixed", 
/**
 * The block's identifier.
 */
id: string, 
/**
 * Its source text.
 */
text: string, 
/**
 * Whether it is a thematic break.
 */
rule: boolean, };

export type BranchView = { 
/**
 * The branch's identifier.
 */
id: string, 
/**
 * Its level.
 */
level: LevelInfo, 
/**
 * Its label.
 */
label: string, 
/**
 * The labels from the outermost branch to this one.
 */
trail: Array<string>, 
/**
 * The status its file records.
 */
status: BranchStatus | null, 
/**
 * Its prose.
 */
blocks: Array<Block>, 
/**
 * A token for the bytes read, opaque to the UI.
 */
revision: string, 
/**
 * When the file last changed, in seconds since 1970.
 */
modifiedAt: number, };

export type BlockEdit = { "kind": "paragraph", 
/**
 * The block's identifier.
 */
id: string | null, 
/**
 * Its text.
 */
runs: Array<Run>, } | { "kind": "fixed", 
/**
 * The block's identifier.
 */
id: string, };

export type SaveReceipt = { 
/**
 * A token for the bytes now on disk.
 */
revision: string, };

export type AddOption = { 
/**
 * The branch the new one goes into.
 */
parentId: string, 
/**
 * That branch's label.
 */
parentLabel: string, 
/**
 * That branch's number.
 */
parentNumber: string, 
/**
 * That branch's level.
 */
parentLevel: LevelInfo, 
/**
 * The level of the new branch.
 */
level: LevelInfo, };

export type AddedBranch = { 
/**
 * Its identifier.
 */
id: string, };

export type OutsideChange = { 
/**
 * The work.
 */
workId: string, 
/**
 * The branch.
 */
branchId: string, 
/**
 * When the file last changed, in seconds since 1970.
 */
modifiedAt: number, };

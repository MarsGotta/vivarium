// Generated from the Rust payload types by `cargo run -p vivarium-app --example export_bindings`.
// Do not edit by hand: change the Rust type and generate this file again.

export type ErrorCode = "notASpace" | "notFound" | "externalEditConflict" | "saveFailed" | "invalid" | "io";

export type ApiError = { code: ErrorCode, detail: string | null, };

export type Gender = "masculine" | "feminine";

export type LevelInfo = { id: string, label: string, noun: string, plural: string, gender: Gender, };

export type NodeStatus = "draft" | "published" | "empty";

export type BranchStatus = "draft" | "published";

export type WorkSummary = { id: string, title: string, kitName: string | null, };

export type SpaceStatus = { "kind": "none" } | { "kind": "notASpace", folder: string, } | { "kind": "space", folder: string, works: Array<WorkSummary>, };

export type BranchNode = { id: string, parentId: string | null, depth: number, level: LevelInfo, label: string, status: NodeStatus | null, container: boolean, };

export type WorkView = { id: string, title: string, kitName: string | null, levels: Array<LevelInfo>, nodes: Array<BranchNode>, };

export type Run = { text: string, bold: boolean, italic: boolean, };

export type Block = { "kind": "paragraph", id: string, runs: Array<Run>, } | { "kind": "fixed", id: string, text: string, rule: boolean, };

export type BranchView = { id: string, level: LevelInfo, label: string, trail: Array<string>, status: BranchStatus | null, blocks: Array<Block>, revision: string, modifiedAt: number, };

export type BlockEdit = { "kind": "paragraph", id: string | null, runs: Array<Run>, } | { "kind": "fixed", id: string, };

export type SaveReceipt = { revision: string, };

export type AddOption = { parentId: string, parentLabel: string, parentNumber: string, parentLevel: LevelInfo, level: LevelInfo, };

export type AddedBranch = { id: string, };

export type OutsideChange = { workId: string, branchId: string, modifiedAt: number, };

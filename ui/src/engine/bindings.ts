// Generated from the Rust payload types by `cargo run -p vivarium-app --example export_bindings`.
// Do not edit by hand: change the Rust type and generate this file again.

export type ErrorCode = "notASpace" | "notFound" | "externalEditConflict" | "saveFailed" | "staleComment" | "invalid" | "io";

export interface ApiError {
/**
 * The stable code.
 */
code: ErrorCode,
/**
 * Details for logs, never shown as they are.
 */
detail: string | null, }

export type Gender = "masculine" | "feminine";

export interface LevelInfo {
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
gender: Gender, }

export type NodeStatus = "draft" | "published" | "empty";

export type BranchStatus = "draft" | "published";

export interface WorkSummary {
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
kitName: string | null,
/**
 * The day of the work's next planned delivery, as `YYYY-MM-DD`, when a branch that is not
 * published has one. A day that has passed is kept: nothing here knows what day it is.
 */
nextPlanned: string | null, }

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
works: WorkSummary[], };

export interface BranchNode {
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
container: boolean, }

export interface WorkView {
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
levels: LevelInfo[],
/**
 * Review choices supplied by this work's kit.
 */
reviewLenses: ReviewLens[],
/**
 * Its branches in tree order.
 */
nodes: BranchNode[],
/**
 * Whether the author space keeps versions: it has a repository at its root. When it does not, no
 * version is recorded and there is nothing to list.
 */
keepsVersions: boolean, }

export interface Run {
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
italic: boolean, }

export type Block = { "kind": "paragraph",
/**
 * The block's identifier.
 */
id: string,
/**
 * Its text.
 */
runs: Run[], } | { "kind": "fixed",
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

export type CommentAuthor = "ai" | "author" | "vivarium";

export type CommentLabel = "norma" | "oficio" | "voz" | "continuidad" | "gusto";

export type CommentStatus = "open" | "accepted" | "rejected";

export type CommentReason = "error" | "estilo";

export interface CommentMessage {
/**
 * Who wrote it.
 */
author: CommentAuthor,
/**
 * Its text.
 */
text: string,
/**
 * When it was written.
 */
at: string, }

export interface Comment {
/**
 * The comment's identifier.
 */
id: string,
/**
 * Who wrote the comment.
 */
author: CommentAuthor,
/**
 * Its editorial label, if any.
 */
label: CommentLabel | null,
/**
 * The work-relative root contradicted by this comment, if supplied.
 */
root: string | null,
/**
 * The original quote.
 */
quote: string,
/**
 * Context before the quote.
 */
prefix: string,
/**
 * Context after the quote.
 */
suffix: string,
/**
 * The rationale or personal note.
 */
rationale: string,
/**
 * The suggested replacement, if any.
 */
proposal: string | null,
/**
 * Whether the proposal from a discussion replaced an earlier one.
 * Absent when the proposal did not come from a discussion.
 */
proposalUpdated?: boolean,
/**
 * Whether the author has made a decision.
 */
status: CommentStatus,
/**
 * Why the author declined it, if given.
 */
reason: CommentReason | null,
/**
 * When it was created.
 */
createdAt: string,
/**
 * Messages recorded with it.
 */
thread: CommentMessage[], }

export interface CommentRange {
/**
 * The paragraph's id.
 */
blockId: string,
/**
 * First code unit.
 */
start: number,
/**
 * One past the last code unit.
 */
end: number, }

export interface CommentPlacement {
/**
 * The comment's id.
 */
id: string,
/**
 * The ranges still covering the quote.
 */
ranges: CommentRange[], }

export interface CommentEditState {
/**
 * Where the open comments are in the edited document.
 */
placements: CommentPlacement[],
/**
 * The revision recorded at an acceptance boundary, when one is in the editor history.
 */
checkpoint: string | null, }

export interface CommentCard {
/**
 * The saved comment.
 */
comment: Comment,
/**
 * Each paragraph range it highlights. An open comment without ranges is detached.
 */
ranges: CommentRange[], }

export type CommentAction = { "kind": "note",
/**
 * The id for this note.
 */
id: string,
/**
 * The current selection.
 */
ranges: CommentRange[],
/**
 * The note.
 */
text: string, } | { "kind": "accept",
/**
 * The open comment.
 */
id: string,
/**
 * The anchor as shown.
 */
ranges: CommentRange[],
/**
 * The original text shown on the card.
 */
quote: string,
/**
 * The replacement shown on the card.
 */
proposal: string,
/**
 * The author's edited wording, when accepting from the chat card.
 */
replacement?: string, } | { "kind": "reject",
/**
 * The open comment.
 */
id: string,
/**
 * The replacement shown on the card, if it had one.
 */
proposal: string | null,
/**
 * The reason, if selected.
 */
reason: CommentReason | null, };

export interface CommentReceipt {
/**
 * The updated branch revision.
 */
revision: string,
/**
 * Reading time when acceptance changed the prose.
 */
reading_minutes: number | null,
/**
 * Updated cards in prose order.
 */
cards: CommentCard[],
/**
 * The updated editor document, if acceptance changed the prose.
 */
blocks: Block[] | null,
/**
 * Whether a pending decision still needs to finish writing its record.
 */
recorded: boolean, }

export interface CommentCreated {
/**
 * The work.
 */
workId: string,
/**
 * The branch the comment is anchored in.
 */
branchId: string,
/**
 * The saved comment.
 */
comment: Comment, }

export interface BranchView {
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
trail: string[],
/**
 * The status its file records.
 */
status: BranchStatus | null,
/**
 * The day it is planned to be delivered, as `YYYY-MM-DD`, when its file holds one.
 */
planned: string | null,
/**
 * Whether this branch is the kit’s publishable level.
 */
publishable: boolean,
/**
 * Its prose.
 */
blocks: Block[],
/**
 * Reading time of the saved prose in minutes.
 */
readingMinutes: number,
/**
 * A token for the bytes read, opaque to the UI.
 */
revision: string,
/**
 * When the file last changed, in seconds since 1970.
 */
modifiedAt: number,
/**
 * Review cards, absent if the leaves could not be read.
 */
comments: CommentCard[] | null, }

export interface WhereWeAre {
/**
 * The prose of `where-we-are.md` after its front matter.
 */
text: string,
/**
 * Whether a finished cycle close wrote it and the file is still as that close saved it; when
 * not, it was edited.
 */
closed: boolean,
/**
 * When it was written or last edited, in seconds since 1970.
 */
at: number, }

export interface Follow {
/**
 * The branch's identifier.
 */
branchId: string,
/**
 * Its level.
 */
level: LevelInfo,
/**
 * Its label, such as «Parte (II)».
 */
label: string,
/**
 * When its file last changed, in seconds since 1970.
 */
modifiedAt: number, }

export interface Resume {
/**
 * "Dónde estamos", when the work has it.
 */
whereWeAre: WhereWeAre | null,
/**
 * The branch whose file changed last, when the work has a branch.
 */
follow: Follow | null, }

export type BlockEdit = { "kind": "paragraph",
/**
 * The block's identifier.
 */
id: string | null,
/**
 * Its text.
 */
runs: Run[], } | { "kind": "fixed",
/**
 * The block's identifier.
 */
id: string,
/**
 * The block's text as the editor holds it.
 */
text: string, };

export interface SaveReceipt {
/**
 * A token for the bytes now on disk.
 */
revision: string,
/**
 * Reading time of the saved prose in minutes.
 */
readingMinutes: number, }

export interface PlannedReceipt {
/**
 * A token for the bytes now on disk.
 */
revision: string,
/**
 * The day the branch is planned to be delivered now, as `YYYY-MM-DD`, when it has one.
 */
planned: string | null, }

export interface CopyReceipt {
/**
 * Reading time in minutes.
 */
minutes: number,
/**
 * Whether the copy was recorded in the work's decision log.
 */
recorded: boolean, }

export interface AddParent {
/**
 * The branch's identifier.
 */
id: string,
/**
 * Its label.
 */
label: string,
/**
 * Its number.
 */
number: string,
/**
 * Its level.
 */
level: LevelInfo, }

export interface AddOption {
/**
 * The branch the new one goes into; none when it goes at the top of the work.
 */
parent: AddParent | null,
/**
 * The level of the new branch.
 */
level: LevelInfo, }

export interface AddedBranch {
/**
 * Its identifier.
 */
id: string, }

export interface OutsideChange {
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
modifiedAt: number, }

export type NormKind = "dash" | "quotes" | "dots" | "space";

export interface NormPiece {
/**
 * Where the replacement starts in the block's shown text.
 */
start: number,
/**
 * Where it ends.
 */
end: number,
/**
 * The text that goes there.
 */
replacement: string, }

export interface NormSlip {
/**
 * The block the slip is in.
 */
blockId: string,
/**
 * Which slip it is.
 */
kind: NormKind,
/**
 * Where the underline starts in the block's shown text, in UTF-16 code units.
 */
markStart: number,
/**
 * Where the underline ends.
 */
markEnd: number,
/**
 * The replacements that fix it.
 */
pieces: NormPiece[], }

export interface NormReport {
/**
 * A token for the bytes the check read, opaque to the UI.
 */
revision: string,
/**
 * The slips, in the order the blocks hold them.
 */
slips: NormSlip[], }

export interface VersionInfo {
/**
 * A token for the version, opaque to the UI: it is never shown.
 */
id: string,
/**
 * When it was made, in seconds since 1970.
 */
at: number,
/**
 * Its name: the first line of its message.
 */
subject: string,
/**
 * Whether Vivarium recorded it by itself, after a pause, at a close or on leaving. When not, it
 * has a name of its own.
 */
automatic: boolean, }

export interface VersionList {
/**
 * When the branch's file last changed, in seconds since 1970.
 */
modifiedAt: number,
/**
 * The versions that changed the branch's file, newest first.
 */
versions: VersionInfo[], }

export interface VersionText {
/**
 * A token for the version, opaque to the UI: it is never shown.
 */
id: string,
/**
 * The version's prose, as the editor holds it.
 */
blocks: Block[], }

export interface PublishInfo {
/**
 * How many of the branch's comments are open.
 */
openComments: number,
/**
 * How many minutes the branch's prose takes to read.
 */
readingMinutes: number, }

export type PublishOutcome = "marked" | "alreadyPublished";

export interface PublishReceipt {
/**
 * What was done.
 */
outcome: PublishOutcome,
/**
 * A token for the bytes now on disk, opaque to the UI.
 */
revision: string,
/**
 * Reading time of the saved prose in minutes.
 */
readingMinutes: number,
/**
 * The file's prose when it changed outside and must be shown in place of the old text.
 */
blocks: Block[] | null,
/**
 * The comments when a different revision has to be shown.
 */
comments: CommentCard[] | null, }

export type CloseStatus = "pending" | "accepted" | "rejected";

export type CloseDecision = { "kind": "accept",
/**
 * The author's replacement if they made an edit.
 */
edited: string | null, } | { "kind": "reject",
/**
 * The author's reason in their own words, if provided.
 */
reason: string | null, };

export interface CloseProposal {
/**
 * Identifies this proposal in the close and the decision log.
 */
id: string,
/**
 * Work-relative file identifier.
 */
target: string,
/**
 * The root's title, when this proposal is for a root.
 */
title: string | null,
/**
 * The root's type label, when known to the kit.
 */
rootType: string | null,
/**
 * The heading surrounding the quote, when present.
 */
section: string | null,
/**
 * Exact saved text that the replacement would change.
 */
quote: string,
/**
 * The replacement initially proposed by the agent.
 */
replacement: string,
/**
 * The author's replacement when they edited and accepted the proposal.
 */
edited: string | null,
/**
 * The author's decision, if any.
 */
status: CloseStatus, }

export interface CycleClose {
/**
 * The branch's recorded publication date, when present.
 */
published: string | null,
/**
 * The label of the branch's immediate parent, when it has one.
 */
parent: string | null,
/**
 * The subject of the close's named version.
 */
version: string,
/**
 * Whether the space keeps versions.
 */
keepsVersions: boolean,
/**
 * Whether an existing close can be resumed without another run.
 */
prepared: boolean,
/**
 * The proposals received so far.
 */
proposals: CloseProposal[], }

export interface RootCatalogue {
/**
 * Types in the kit's order.
 */
types: RootType[],
/**
 * Files in name order.
 */
roots: RootSummary[],
/**
 * Groups, including empty ones, read from the type folders.
 */
groups: RootGroup[], }

export interface RootCell {
/**
 * The original decoded value, if present.
 */
value: string | null,
/**
 * The title of a referenced document or the value itself.
 */
label: string,
/**
 * Whether the cell can be edited independently.
 */
editable: boolean, }

export interface RootEdits {
/**
 * The prose blocks, when the author edited them.
 */
blocks: BlockEdit[] | null,
/**
 * The changed scalar fields.
 */
fields: RootFieldEdit[],
/**
 * The changed list items.
 */
records: RootRecordEdit[],
/**
 * Aliases explicitly added to the root.
 */
aliases: string[], }

export interface RootField {
/**
 * The OKF key at the top level of the front matter.
 */
key: string,
/**
 * The card label.
 */
label: string,
/**
 * Guidance for a new root.
 */
hint: string,
/**
 * A sequence of strings or mappings.
 */
structured: boolean,
/**
 * Whether this structured field accepts manual edits.
 */
editable: boolean,
/**
 * The named columns to show together for each record.
 */
columns: string[],
/**
 * Labels for the editable columns.
 */
columnLabels: string[],
/**
 * Documents suggested in each editable column.
 */
references: RootReference[],
/**
 * Text between the columns of a record.
 */
separator: string | null, }

export interface RootFieldEdit {
/**
 * The field's kit key.
 */
key: string,
/**
 * The new text.
 */
value: string, }

export interface RootGroup {
/**
 * The directory's work-relative identifier.
 */
id: string,
/**
 * The type whose roots this directory holds.
 */
typeId: string,
/**
 * The group's display name.
 */
name: string, }

export interface RootRecordEdit {
/**
 * The field's kit key.
 */
key: string,
/**
 * The item's position in the sequence. A position at the end appends it.
 */
row: number,
/**
 * String values for the changed cells. Null leaves a cell as it is.
 */
values: (string | null)[], }

export type RootReference = "root" | "branch";

export interface RootSummary {
/**
 * The root's identifier within the work.
 */
id: string,
/**
 * Revision seen when listing the root, used to guard a move.
 */
revision: string,
/**
 * Type from the file or the folder when the file is unreadable.
 */
typeId: string,
/**
 * The title or file stem.
 */
name: string,
/**
 * Names that are also searchable.
 */
aliases: string[],
/**
 * Names kept when the title changed.
 */
formerNames: string[],
/**
 * The work-relative group folder, when this root is grouped.
 */
groupId: string | null,
/**
 * The position among siblings, if explicitly ordered.
 */
order: number | null,
/**
 * The header could not be read.
 */
malformed: boolean, }

export interface RootType {
/**
 * The OKF type name.
 */
id: string,
/**
 * Singular and plural labels shown in the app.
 */
label: string,
/**
 * The navigator's group heading.
 */
plural: string,
/**
 * The icon shown in the navigator and card.
 */
icon: string,
/**
 * The folder under the work's roots directory.
 */
folder: string,
/**
 * The fields drawn by the template.
 */
fields: RootField[],
/**
 * The hint in the empty prose area.
 */
proseHint: string,
/**
 * The appearance of a node in the map.
 */
mapStyle: MapStyle,
/**
 * Whether a type starts hidden in the general map's filters.
 */
mapHidden: boolean, }

export type MapStyle = "plain" | "shaded" | "dashed";

export interface RootValue {
/**
 * The field's definition from the template.
 */
field: RootField,
/**
 * Values for this field as shown in the card.
 */
values: string[],
/**
 * Structured values, with one entry per item and one cell per declared column.
 */
records: RootCell[][],
/**
 * Whether this value can be changed independently.
 */
editable: boolean, }

export interface RootView {
/**
 * Its navigator summary.
 */
summary: RootSummary,
/**
 * Its OKF status, when the file is readable.
 */
status: string | null,
/**
 * Whether aliases can be appended to the header.
 */
aliasEditable: boolean,
/**
 * Card rows in the template's order.
 */
fields: RootValue[],
/**
 * The editor's blocks.
 */
blocks: Block[],
/**
 * The read-only text for a malformed root.
 */
unreadable: string | null,
/**
 * The file token a save must match.
 */
revision: string, }

export interface MentionDraft {
/**
 * The branch still open in the editor.
 */
branchId: string,
/**
 * Saved base over which the changes apply.
 */
revision: string,
/**
 * Paragraph ids in order, with gaps for read-only blocks.
 */
order: (string | null)[],
/**
 * Paragraphs whose text differs from the saved editor revision.
 */
changed: MentionParagraph[], }

export interface MentionMark {
/**
 * The root it opens.
 */
rootId: string,
/**
 * The editor block.
 */
blockId: string,
/**
 * Start of the name.
 */
start: number,
/**
 * End of the name.
 */
end: number, }

export interface MentionParagraph {
/**
 * The editor block.
 */
blockId: string,
/**
 * Its position in the branch.
 */
index: number,
/**
 * The text shown, without Markdown markers.
 */
text: string, }

export interface MentionRow {
/**
 * The branch to open.
 */
branchId: string,
/**
 * The branch revision these positions refer to.
 */
revision: string,
/**
 * Its compact location in the tree.
 */
location: string,
/**
 * The original sentence.
 */
sentence: string,
/**
 * The former title this occurrence still uses, when applicable.
 */
formerName: string | null,
/**
 * Text before, within and after a highlighted former name in the sentence.
 */
excerpt: [string, string, string] | null,
/**
 * The position of its paragraph in the branch.
 */
paragraph: number,
/**
 * Start of the occurrence in its paragraph.
 */
start: number,
/**
 * End of the occurrence in its paragraph.
 */
end: number, }

export interface PreviewRoot {
/**
 * The root's title.
 */
name: string,
/**
 * Its type name from the kit.
 */
typeLabel: string,
/**
 * The root's status.
 */
status: string | null,
/**
 * Its first prose paragraph.
 */
prose: string, }

export interface RootMentions {
/**
 * Individual occurrences.
 */
rows: MentionRow[],
/**
 * Number of grouping branches.
 */
groups: number,
/**
 * Some occurrences live outside the grouping level.
 */
ungrouped: boolean,
/**
 * Singular name for the grouping level.
 */
noun: string,
/**
 * Plural name for the grouping level.
 */
plural: string, }

export type ClaudeStatus = { "kind": "missing" } | { "kind": "outdated" } | { "kind": "signedOut" } | { "kind": "connected", account: string | null, } | { "kind": "error" };

export interface ReviewLens { id: string, label: string, }

export type ReviewStage = "cancelled" | "readingBranch" | "readingContext" | "reviewing" | "done" | "missing" | "outdated" | "signedOut" | "mcpUnavailable" | "usageLimit" | "integrityError" | "error";

export interface ReviewSelection { revision: string, ranges: CommentRange[], }

export interface ReviewProgress { workId: string, branchId: string, stage: ReviewStage, commentId: string | null, lens: string | null, commentsByLens: number[], }

export interface DiscussionRequest { revision: string, id: string, text: string | null, }

export type HealthFinding = { "kind": "missingFile", path: string, } | { "kind": "malformedRoot", path: string, } | { "kind": "brokenLink", rootId: string, rootName: string, target: string, editable: boolean, } | { "kind": "repeatedAlias", alias: string, roots: string[], };

export type Presence = "absent" | "draft" | "published";

export interface RepeatedWord { word: string, count: number, }

export interface IndexedCraft { minutes: number, rhythm: number[][], dialogue: number, repeats: RepeatedWord[], }

export interface CraftRow { id: string, label: string, status: BranchStatus | null, craft: IndexedCraft, }

export interface RootMetrics { id: string, typeId: string, name: string, icon: string | null, count: number, presence: Presence[], latest: string | null, plantedAt: string | null, }

export interface MetricType { id: string, singular: string, plural: string, }

export interface WorkMetrics { roots: RootMetrics[], parts: CraftRow[], groups: string[], groupLabel: string, partLabel: string, types: MetricType[], }

export interface MetricsDraft { branchId: string, base: string, edits: BlockEdit[], }

export interface MapGroup { id: string, label: string, trail: string, }

export type MapKnowledge = "unknown" | "draft" | "known";

export interface MapFact { rootId: string, name: string, typeId: string, state: MapKnowledge, }

export interface MapNode { root: RootSummary, facts: MapFact[], mentions: number, groups: number, }

export type MapEdgeKind = "link" | "relationship" | "draft";

export interface MapEdge { from: string, to: string, kind: MapEdgeKind, label: string | null, typeId: string | null, relationshipId: string | null, }

export interface MapView { nodes: MapNode[], edges: MapEdge[], types: RootType[], groups: MapGroup[], groupId: string | null, suggestedGroup: string | null, groupLevel: LevelInfo | null, }

export type Appearance = "light" | "dark" | "system";

export interface SpellingSettings { enabled: boolean, words: string[], }

export type SpellingEdit = { "kind": "enable", enabled: boolean, } | { "kind": "add", word: string, } | { "kind": "remove", word: string, };

export interface SpellingParagraph { id: string, text: string, }

export interface SpellingRange { start: number, end: number, word: string, }

export interface SpellingResult { id: string, ranges: SpellingRange[], }

export interface SpellingCheck { context: string, enabled: boolean, results: SpellingResult[], }

export interface ListenSettings { voice: string | null, speed: number, }

export interface SpeechVoice { id: string, name: string, language: string, }

export type SpeechControl = { "kind": "speak", id: number, text: string, voice: string, speed: number, } | { "kind": "pause", id: number, } | { "kind": "resume", id: number, } | { "kind": "stop", id: number, };

export type SpeechPhase = "started" | "finished" | "failed";

export interface SpeechEvent { id: number, phase: SpeechPhase, }

export interface ChatBranch { id: string, label: string, }

export type ChatStage = "thinking" | "done" | "stopped" | "usageLimit" | "disconnected" | "error" | "integrityError";

export type ChatDecision = "open" | "accepted" | "rejected";

export interface ChatPending { replacement: string | null, result: string | null, at: string, applied: boolean, }

export interface ChatProposal { id: string, target: string, label: string, quote: string, replacement: string, rationale: string, status: ChatDecision, revision: string, field: string | null, pending: ChatPending | null, }

export interface ChatTurn { id: string, branch: ChatBranch, quote: string | null, question: string, model: string | null, reading: string[], answer: string, stage: ChatStage, resetAt: number | null, proposals: ChatProposal[], branchProposals: string[], }

export interface Conversation { id: string, title: string, updatedAt: string, turns: ChatTurn[], }

export type ChatRequest = { "kind": "send", conversationId: string | null, branchId: string, text: string, selection: ReviewSelection | null, } | { "kind": "retry", conversationId: string, };

export type ChatAction = { "kind": "accept", shown: ChatProposal, replacement: string, } | { "kind": "reject" };

export interface ChatUpdate { workId: string, conversation: Conversation, }

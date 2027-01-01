// Generated from the Rust payload types by `cargo run -p vivarium-app --example export_bindings`.
// Do not edit by hand: change the Rust type and generate this file again.

export type ErrorCode = "notASpace" | "notFound" | "externalEditConflict" | "saveFailed" | "staleComment" | "folderTaken" | "locked" | "busy" | "invalid" | "io" | "mediaHeic" | "mediaUnsupported" | "mediaTooBig";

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

export interface TypeInfo {
/**
 * The identifier written in `x-vivarium-level`.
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
gender: Gender,
/**
 * What its number counts.
 */
numbering: NumberingMode,
/**
 * How its number is written.
 */
numerals: NumeralStyle,
/**
 * Whether its nodes are published.
 */
publishable: boolean,
/**
 * Whether its nodes hold the plan of what they contain.
 */
holdsPlan: boolean,
/**
 * Whether its nodes mark a span of days of the story.
 */
spansDays: boolean,
/**
 * Whether its nodes are the columns of metrics, mentions and relation counts.
 */
groups: boolean,
/**
 * Whether its nodes hold scenes.
 */
hasScenes: boolean,
/**
 * Whether its nodes are verse: a line break is a line of the poem.
 */
verse: boolean,
/**
 * The types suggested for what goes inside a node of this type.
 */
children: string[], }

export type NumberingMode = "none" | "siblings" | "work";

export type NumeralStyle = "arabic" | "romanParenthesized";

export type TypeOrigin = "kit" | "changed" | "custom";

export interface WorkType {
/**
 * The type.
 */
info: TypeInfo,
/**
 * Where it comes from.
 */
origin: TypeOrigin,
/**
 * How many branches have it.
 */
inUse: number, }

export interface WorkTypes {
/**
 * The kit's types and the work's own, in the order the kit gives them and the work's after.
 */
types: WorkType[], }

export type NodeStatus = "draft" | "approved" | "scheduled" | "published" | "empty";

export type BranchStatus = "draft" | "approved" | "scheduled" | "published";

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
 * The kit label of the form selected when the tree was created.
 */
formName: string | null,
/**
 * The first line of the current state of the work.
 */
whereWeAre: string | null,
/**
 * Whether a previously seen work could no longer be found.
 */
missing: boolean,
/**
 * The day of the work's next planned delivery, as `YYYY-MM-DD`, when a branch that is not
 * published has one. A day that has passed is kept: nothing here knows what day it is.
 */
nextPlanned: string | null,
/**
 * Every planned delivery of the work's branches that are not published, earliest first.
 */
deliveries: PlannedDelivery[],
/**
 * What the author says it is at, when they said it. A tree that says nothing is an idea.
 */
state: TreeState | null,
/**
 * Whether the author put it away.
 */
archived: boolean,
/**
 * The day they did, as `YYYY-MM-DD`, when the file says it.
 */
archivedOn: string | null,
/**
 * Whether one of its branches holds text: said only of a tree whose state nobody said.
 */
begun: boolean,
/**
 * What its form calls its outermost branches, in the plural: «capítulos».
 */
branches: string | null,
/**
 * How many branches the outermost level holds, with its noun, such as «3 episodios».
 */
outline: string | null,
/**
 * Where the author last wrote: the labels of that branch and the ones around it, such as
 * «Episodio 3 · Capítulo 5 · Parte (II)».
 */
following: string | null,
/**
 * The same branch as the library names it and goes back to it.
 */
followed: Followed | null,
/**
 * When the author was last in the work in Vivarium, in seconds since 1970: none when she never opened it here.
 */
openedAt: number | null, }

export interface Followed {
/**
 * The branch on one short line: «8 · Aida (III)», «Un largo invierno».
 */
short: string,
/**
 * The title the author gave it, when it has one.
 */
title: string | null,
/**
 * The label its type gives its number, in lower case, when its type numbers it: «parte (III)».
 */
numbered: string | null,
/**
 * The gender of its type's noun, which the article before `numbered` agrees with.
 */
gender: Gender,
/**
 * When she last wrote there, in seconds since 1970; 0 when nothing says.
 */
at: number, }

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
 * The displayed location of the author folder.
 */
path: string,
/**
 * The works it holds.
 */
works: WorkSummary[],
/**
 * Whether the space keeps versions, and whether the author was asked.
 */
versions: VersionsState, };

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
level: TypeInfo,
/**
 * Its label, such as «Parte (II)».
 */
label: string,
/**
 * How a line names it in short, «8 · Aida (III)», «Víspera · Kelly»: a numbered branch with no title of its own
 * goes with the label of the branch it sits in.
 */
short: string,
/**
 * The same with less room, «8 (III)»: numbers where the levels have them.
 */
code: string,
/**
 * What the row says about it.
 */
status: NodeStatus | null,
/**
 * Whether what it says is settled, so that its facts are firm: published, or approved where the
 * work comes out together.
 */
firm: boolean,
/**
 * Whether it holds other branches.
 */
container: boolean,
/**
 * A draft leaf that can be reordered.
 */
movable: boolean,
/**
 * The day it is planned to be delivered, as `YYYY-MM-DD`: only for a branch of the publishable
 * level that is not published.
 */
planned: string | null,
/**
 * The name the author gave it (`x-vivarium-name`); none when it has not been named.
 */
name: string | null,
/**
 * Its title, as the author wrote it: her name for it, a title of its own, or a label of its own.
 */
title: string | null,
/**
 * Its number as it is written («7», «II»), when its type numbers: the quiet prefix of its title.
 */
numberText: string | null,
/**
 * Whether it has a type of its own. A branch with none is a group when it holds others, a text
 * when it does not.
 */
typed: boolean,
/**
 * Whether its type is publishable: what is drafted, reviewed and published.
 */
publishable: boolean,
/**
 * A folder with no `branch.md` of its own: a group with no text to open. Its file is made when
 * the author names it or gives it a type.
 */
headless: boolean,
/**
 * Whether it lives in a folder, so it can hold branches: its label keeps the place of the arrow
 * whether or not something is inside it now.
 */
folder: boolean, }

export type DocumentKind = "zeed" | "tone" | "outline" | "whereWeAre";

export interface WorkDocument {
/**
 * The identifier that opens it as a branch does: its file name in the work.
 */
id: string,
/**
 * Which document it is.
 */
kind: DocumentKind,
/**
 * What the work calls it, when its kit or the author names it (P19: the outline is «Escaleta», «Índice» or the
 * author's own word); none for the documents the interface names in its own words.
 */
name: string | null, }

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
 * The types the work's nodes may have: the kit's, and the ones the work added.
 */
types: TypeInfo[],
/**
 * The readings this work's kit offers under «Que la lea la IA».
 */
readings: ReviewReading[],
/**
 * Whether the kit tells the story's own time: only then has the work a timeline to show.
 */
storyTime: boolean,
/**
 * Whether the kit says who tells each text: a book of poems has no point of view to choose.
 */
pointOfView: boolean,
/**
 * What the menu that inserts a block says and does in a branch, when the kit says it.
 */
insert: InsertWords | null,
/**
 * Whether only its text goes out when it is published; else all but lists of tasks, views and forms.
 */
textOnly: boolean,
/**
 * Whether it comes out in installments, each published on its own; else together, each text approved.
 */
installments: boolean,
/**
 * The states in which a text's facts are firm here.
 */
firmStatuses: BranchStatus[],
/**
 * Its branches in tree order.
 */
nodes: BranchNode[],
/**
 * The branches the author archived, newest first.
 */
archived: ArchivedBranch[],
/**
 * The documents at its root that exist, in the order the navigator lists them.
 */
documents: WorkDocument[],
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
italic: boolean,
/**
 * Whether it is struck through.
 */
strike: boolean,
/**
 * Whether it is inline code.
 */
code: boolean,
/**
 * Where it links to, when it is the text of a link.
 */
link: string | null, }

export type Block = { "kind": "paragraph",
/**
 * The block's identifier.
 */
id: string,
/**
 * Its text.
 */
runs: Run[], } | { "kind": "rich",
/**
 * The block's identifier.
 */
id: string,
/**
 * The block.
 */
node: RichBlock, } | { "kind": "media",
/**
 * The block's identifier.
 */
id: string,
/**
 * What the file is.
 */
fileKind: MediaBlockKind,
/**
 * The alt text of a picture, the caption of a sound or film.
 */
text: string,
/**
 * The path as the line writes it, relative to the document.
 */
path: string, } | { "kind": "fixed",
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

export type MediaBlockKind = "image" | "audio" | "video";

export interface PartCoverView {
/**
 * The picture's path, relative to the part's file.
 */
path: string,
/**
 * What it shows, when the author said.
 */
alt: string | null, }

export interface PartCoverReceipt {
/**
 * A token for the bytes now on disk.
 */
revision: string,
/**
 * The header image the part has now.
 */
cover: PartCoverView | null, }

export interface MapPin {
/**
 * The root, by its id.
 */
root: string, x: number, y: number, }

export interface ArchivedNote {
/**
 * Where it is now, in the work.
 */
id: string,
/**
 * What it is called: its title, else its file name.
 */
title: string,
/**
 * The kit's name for its type, as the author reads it («Grupo»).
 */
kind: string,
/**
 * Where it would go.
 */
to: string,
/**
 * The `type` it has now, when the root reader needs the kit's own name instead: the only byte that changes.
 */
renamedFrom: string | null,
/**
 * The kit's name that replaces it.
 */
renamedTo: string | null,
/**
 * The header as it would be saved, raw.
 */
preview: string,
/**
 * Whether a root with that file name is there already: the note stays in the archive.
 */
taken: boolean, }

export interface ArchivedRoots { notes: ArchivedNote[],
/**
 * The kit's plural names of the types found, in order: «grupos», «motivos».
 */
kinds: string[],
/**
 * What the archive was when this was read; accepting or declining names it.
 */
fingerprint: string, }

export type ArchivedRefusal = "taken" | "changed";

export interface ArchivedReceipt {
/**
 * The roots made, by id.
 */
moved: string[],
/**
 * The notes left where they were, and why.
 */
refused: ArchivedRefused[], }

export interface ArchivedRefused { id: string, title: string, reason: ArchivedRefusal, }

export type TreeState = "idea" | "writing" | "reviewing" | "paused" | "finished";

export type LibraryOrder = "recent" | "state" | "name";

export type FolderUse = "import" | "tree" | "unknown";

export interface FolderHolds { files: number, bible: boolean, manuscript: boolean, tone: boolean, zeed: boolean, roots: number,
/**
 * How many texts it holds, in the words of its kit: «2 partes».
 */
texts: string | null, }

export interface FolderOffer {
/**
 * The folder, relative to the space.
 */
folder: string,
/**
 * What it is called: its folder's name.
 */
name: string, can: FolderUse,
/**
 * Whether it goes through the whole proposal, and not only through the plan of the space.
 */
whole: boolean, holds: FolderHolds, }

export interface PickedFolder { offer: FolderOffer,
/**
 * Whether it is outside the space, so it has to come in first.
 */
outside: boolean,
/**
 * Whether it is in the library already.
 */
known: boolean,
/**
 * The name of the folder it is in.
 */
place: string,
/**
 * Where it is, to bring it in from there.
 */
path: string, }

export type ComeIn = "copy" | "move";

export interface Delivery {
/**
 * The part's identifier.
 */
branchId: string,
/**
 * Its label with its chapter.
 */
label: string,
/**
 * The same place on one short line.
 */
short: string,
/**
 * Its state.
 */
status: BranchStatus,
/**
 * The day it is planned for or was published.
 */
date: string | null,
/**
 * Whether it has any text.
 */
written: boolean,
/**
 * Its reading time in minutes, when it is written.
 */
minutes: number,
/**
 * Whether it was approved and its text changed afterwards.
 */
reopened: boolean, }

export interface Deliveries {
/**
 * The parts.
 */
parts: Delivery[], }

export type DeliveryChange = { "kind": "day",
/**
 * The day, as `YYYY-MM-DD`.
 */
day: string | null, } | { "kind": "approve" } | { "kind": "publish",
/**
 * The day it came out.
 */
day: string,
/**
 * Where, when the author says.
 */
link: string | null, };

export interface DeliveryMove {
/**
 * The part.
 */
branchId: string,
/**
 * The change.
 */
change: DeliveryChange, }

export interface Undoable {
/**
 * What takes it back; none when nothing was written.
 */
undo: string | null, }

export type DecisionMark = "settled" | "retired" | "restored";

export interface MarkedEntry {
/**
 * The entry.
 */
entry: NotebookEntry,
/**
 * What takes it back.
 */
undo: Undoable, }

export type CommentAuthor = "ai" | "author" | "vivarium";

export type CommentLabel = "norma" | "oficio" | "voz" | "continuidad" | "gusto";

export type CommentStatus = "open" | "accepted" | "rejected" | "resolved";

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
at: string,
/**
 * The model that answered, for a message of the AI that says so.
 */
model?: Model, }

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
 * The model that left it, for a comment of the AI that says so.
 */
model?: Model,
/**
 * Whether the second reading left it, the one made before a part is approved. Absent when it did not.
 */
secondReading?: boolean,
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
replacement?: string, } | { "kind": "resolve",
/**
 * The open comment.
 */
id: string, } | { "kind": "delete",
/**
 * The comment, open or not.
 */
id: string, } | { "kind": "reject",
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

export type RichList = "bullet" | "ordered" | "task";

export type RichAlign = "none" | "left" | "center" | "right";

export interface RichItem {
/**
 * Whether the item is done, for a task list.
 */
checked: boolean | null,
/**
 * What the item holds: a paragraph first, then whatever nests under it.
 */
content: RichBlock[], }

export type RichBlock = { "type": "paragraph",
/**
 * Its text.
 */
runs: Run[], } | { "type": "verse",
/**
 * Its text.
 */
runs: Run[], } | { "type": "heading",
/**
 * Its level, 1 to 6.
 */
level: number,
/**
 * Its text.
 */
runs: Run[], } | { "type": "list",
/**
 * Bullet, ordered or task.
 */
list: RichList,
/**
 * The number its first item carries, for an ordered list.
 */
start: number,
/**
 * Its items.
 */
items: RichItem[], } | { "type": "quote",
/**
 * The kind a notice names, such as `NOTE`; none for a quote.
 */
notice: string | null,
/**
 * What it quotes.
 */
content: RichBlock[], } | { "type": "details",
/**
 * The line that stays in sight, in plain words.
 */
summary: Run[],
/**
 * What it folds away.
 */
content: RichBlock[], } | { "type": "table",
/**
 * The alignment of each column.
 */
align: RichAlign[],
/**
 * The header cells.
 */
header: Run[][],
/**
 * The body rows.
 */
rows: Run[][][], } | { "type": "code",
/**
 * The language.
 */
info: string,
/**
 * The code.
 */
text: string, };

export interface BranchView {
/**
 * The branch's identifier.
 */
id: string,
/**
 * Its level.
 */
level: TypeInfo,
/**
 * Its label.
 */
label: string,
/**
 * How a sentence names it: its type's noun, its number and its title.
 */
reference: string,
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
 * The day it was published, as `YYYY-MM-DD`, when its file holds one.
 */
publishedOn: string | null,
/**
 * Whether its text is locked: approved, scheduled or published text changes only after the
 * author unlocks it.
 */
locked: boolean,
/**
 * Whether its text changed after it was approved, and she has not said yet what it is now.
 */
reopened: boolean,
/**
 * Whether this branch is the kit’s publishable level.
 */
publishable: boolean,
/**
 * Its prose.
 */
blocks: Block[],
/**
 * The header image above its text, when it has one: no part of the prose.
 */
cover: PartCoverView | null,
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
comments: CommentCard[] | null,
/**
 * The scenes of the prose, in order; a part with no scene break is one scene.
 */
scenes: SceneInfo[], }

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
level: TypeInfo,
/**
 * Its label, such as «Parte (II)».
 */
label: string,
/**
 * How a sentence names it: its type's noun, its number and its title, such as «parte II «Marea»».
 */
reference: string,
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
runs: Run[], } | { "kind": "rich",
/**
 * The block's identifier.
 */
id: string | null,
/**
 * The block as the editor holds it.
 */
node: RichBlock, } | { "kind": "media",
/**
 * The block's identifier.
 */
id: string,
/**
 * What the file is.
 */
fileKind: MediaBlockKind,
/**
 * The alt text of a picture, the caption of a sound or film.
 */
text: string,
/**
 * The path as the line writes it.
 */
path: string, } | { "kind": "fixed",
/**
 * The block's identifier.
 */
id: string,
/**
 * The block's text as the editor holds it.
 */
text: string, } | { "kind": "newFixed",
/**
 * The copy's identifier.
 */
id: string,
/**
 * The copy's text.
 */
text: string, } | { "kind": "removed",
/**
 * The identifier of the block that goes.
 */
id: string, };

export interface SaveReceipt {
/**
 * A token for the bytes now on disk.
 */
revision: string,
/**
 * Reading time of the saved prose in minutes.
 */
readingMinutes: number,
/**
 * What this save made of a part she had approved: a draft when it changed its text, approved again when it put it back as it
 * was; none when its state is the same.
 */
status: BranchStatus | null, }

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
recorded: boolean,
/**
 * The blocks that stay in Vivarium and were not copied, by kind.
 */
left: LeftBlock[],
/**
 * Whether all of them do go in the HTML and the PDF.
 */
inFiles: boolean, }

export interface LeftBlock {
/**
 * What they are.
 */
kind: WorkBlockKind,
/**
 * How many there are.
 */
count: number, }

export type WorkBlockKind = "tasks" | "fold" | "notice" | "table" | "image" | "gallery" | "video" | "audio" | "file" | "link" | "reference" | "code" | "view" | "chart" | "figure" | "diagram" | "form";

export interface InsertWords {
/**
 * The title of the first group, such as «Para la historia».
 */
group: string,
/**
 * Whether a hyphen that opens a paragraph is a line of dialogue rather than a list.
 */
dash: boolean, }

export interface BookChoice {
/**
 * Everything written, and not only what is finished.
 */
all: boolean, front: boolean, index: boolean, tables: boolean,
/**
 * «De dónde sale cada cita»: the material quoted, listed at the end.
 */
sources: boolean, }

export interface BookFailure { name: string, why: BookWhy, }

export interface BookGroup { name: string, done: number, total: number, }

export interface BookReceipt { folder: string | null, files: string[], failed: BookFailure[],
/**
 * The pictures the texts show that the files could not take.
 */
picturesLeft: number, }

export interface BookSummary { title: string,
/**
 * Who wrote it, when the space says its name.
 */
author: string | null,
/**
 * What a text of the work is called, one and many, and whether it says «el» or «la».
 */
noun: string, plural: string, gender: Gender, installments: boolean,
/**
 * Each group at the top with how many of its texts are finished.
 */
groups: BookGroup[],
/**
 * The texts that are approved, or published where the work comes out in installments.
 */
done: number, total: number,
/**
 * The texts with something written that would go out, and those of them still in draft.
 */
written: number, drafts: number, tables: number, pictures: number, charts: number,
/**
 * The blocks marked «Solo para mí», and the comments still open: they stay.
 */
onlyMe: number, comments: number,
/**
 * The record of what was published is there and cannot be read: nothing is said of the last publication.
 */
recordUnread: boolean,
/**
 * The day it was last marked as published, and the texts that say something else since.
 */
publishedOn: string | null, changed: string[], }

export interface BookChange { id: string, name: string,
/**
 * What is different, paragraph by paragraph; none when no version keeps what was published.
 */
passages: OutsidePassage[] | null, }

export type BookWhy = "taken" | "full" | "denied" | "other";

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
 * Its number as it is written, empty when its type does not number.
 */
number: string,
/**
 * Its type.
 */
level: TypeInfo,
/**
 * Whether it is a folder already. A branch that is a single file becomes one when something is
 * added inside it.
 */
folder: boolean, }

export interface AddOption {
/**
 * The branch the new one goes into; none when it goes at the top of the work.
 */
parent: AddParent | null,
/**
 * The type of the new branch; none for a branch with no type.
 */
level: TypeInfo | null,
/**
 * Whether the kit suggests this type in this place.
 */
suggested: boolean, }

export interface AddedBranch {
/**
 * Its identifier.
 */
id: string,
/**
 * The identifier its parent has now: it changes when the parent was a file and became a folder.
 */
parent: string | null, }

export type BranchMove = { "kind": "up" } | { "kind": "down" } | { "kind": "before", target: string, } | { "kind": "after", target: string, } | { "kind": "into", target: string, };

export interface MovedBranch {
/**
 * The branch at its new position.
 */
id: string,
/**
 * The tree in its new order.
 */
nodes: BranchNode[], }

export interface Preparation {
/**
 * The plan of the enclosing branch at the kit's planning level.
 */
plan: string | null,
/**
 * The plan's item for the open part, without its name, when the plan names the part in a way the outline's
 * reader recognises («18 (I)», «Parte (II)»).
 */
part_item: string | null,
/**
 * The kit label for the plan.
 */
plan_label: string,
/**
 * Roots found in the plan or the branch.
 */
roots: PreparationRoot[],
/**
 * The author's practice guide.
 */
practice: string | null,
/**
 * What the author practises now: the first paragraph under the guide's heading for it.
 */
practice_now: string | null,
/**
 * Whether the record of where parts moved could not be read.
 */
moves_unread: boolean, }

export interface PreparationRoot {
/**
 * The root's canonical name.
 */
name: string,
/**
 * Whether its name or alias appears in the plan.
 */
planned: boolean,
/**
 * Whether its name or alias appears in the prose.
 */
mentioned: boolean,
/**
 * Relationship labels.
 */
relationships: string[],
/**
 * Facts this root knows by this branch.
 */
knows: string[],
/**
 * Facts this root does not know at this branch.
 */
unaware: string[], }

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

export type OutsideKind = "changed" | "new" | "missing" | "renamed" | "unreadable";

export interface OutsideFile {
/**
 * Where it is in the work now, or where it was when it is missing.
 */
id: string,
/**
 * Where it was before, when it has another place.
 */
was: string | null,
/**
 * What it is in the work.
 */
place: PlaceKind,
/**
 * What it is called: its title, or its place in the tree.
 */
name: string,
/**
 * The type its header says, for its icon.
 */
typeId: string | null,
/**
 * What became of it.
 */
change: OutsideKind, }

export interface OutsideNotice {
/**
 * The work.
 */
workId: string,
/**
 * When the last of them changed, in seconds since 1970.
 */
at: number,
/**
 * Whether a version holds what they said before.
 */
kept: boolean,
/**
 * The texts, in the order of their places.
 */
files: OutsideFile[], }

export type OutsidePieceKind = "same" | "removed" | "added";

export interface OutsidePiece {
/**
 * What became of them.
 */
kind: OutsidePieceKind,
/**
 * The words.
 */
text: string, }

export interface OutsidePassage {
/**
 * What the field is called; none for a paragraph.
 */
label: string | null,
/**
 * Its words, in order.
 */
pieces: OutsidePiece[], }

export type NormKind = "dash" | "quotes" | "opening" | "dots" | "space";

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
slips: NormSlip[],
/**
 * The craft of the same bytes: rhythm, dialogue and what repeats. Computed from the text alone,
 * so no index is written.
 */
craft: IndexedCraft,
/**
 * Whether the check was written to the work's decision log. The check shows either way; when
 * it was not, the panel says so.
 */
recorded: boolean, }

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
versions: VersionInfo[],
/**
 * Whether some text the author saved is in no version, because the branch it was saved on was
 * switched away from, or gone, before the pause and could not take it without risk.
 */
leftOut: boolean, }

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
readingMinutes: number,
/**
 * The facts this part establishes that go from draft to firm with it, worded by the kit.
 */
facts: string[],
/**
 * The header image of the part, which is uploaded by hand where the work is published: it is never in the copied text.
 */
cover: PartCoverView | null, }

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

export type SpaceDocument = "practiceGuide" | "practiceLog";

export interface SpaceDocumentView {
/**
 * Which document it is.
 */
document: SpaceDocument,
/**
 * Where its file is, relative to the space: what a picture copied in beside it is placed by.
 */
path: string,
/**
 * Whether its file exists.
 */
exists: boolean,
/**
 * What follows its front matter: the text the author edits. Empty when the file is not there.
 */
text: string,
/**
 * A token for the bytes on disk, which a save must be based on.
 */
revision: string,
/**
 * The guide's line about what the author practises now, when it has one.
 */
now: string | null,
/**
 * Whether the practice log exists: the guide offers a way into it only then.
 */
logExists: boolean,
/**
 * Whether the kit has the text a new document starts with, so that one can be created.
 */
canCreate: boolean,
/**
 * The blocks the editor shows, as `open_space_document` and `peek_space_document` read them; empty from any other call.
 */
blocks: Block[], }

export interface PracticeGuide {
/**
 * Whether the guide exists.
 */
exists: boolean,
/**
 * What the author practises now, when the guide says.
 */
now: string | null,
/**
 * Whether the practice log exists.
 */
logExists: boolean, }

export interface ArchivedBranch {
/**
 * The branch's identifier, as it was in the tree.
 */
id: string,
/**
 * Its level.
 */
level: TypeInfo,
/**
 * Its label, such as «Parte (II)».
 */
label: string,
/**
 * The name the author gave it, when it has one.
 */
name: string | null,
/**
 * The day it was archived, as `YYYY-MM-DD`, when the file says one.
 */
archivedOn: string | null,
/**
 * Whether it holds other branches.
 */
container: boolean, }

export interface DeletedFile {
/**
 * Where the file was, from the work's folder: the identifier it had.
 */
id: string,
/**
 * Whether it was a branch or a root.
 */
kind: DeletedKind,
/**
 * What it was called: its title, the name the author gave it, or its file's name.
 */
name: string,
/**
 * When it was deleted, in seconds since 1970.
 */
at: number, }

export type DeletedKind = "branch" | "root";

export interface TreeEdit {
/**
 * The branches in tree order.
 */
nodes: BranchNode[],
/**
 * The archived branches, newest first.
 */
archived: ArchivedBranch[], }

export type NamedOutcome = "saved" | "nameTaken" | "notKept" | "busy";

export type FolderEntryKind = "work" | "manuscript" | "folder" | "guide" | "file";

export interface FolderEntry { name: string, kind: FolderEntryKind, }

export interface FolderPreview { path: string, folder: string, keepsVersions: boolean, entries: FolderEntry[], }

export interface SpaceChoice { folder: string, name: string | null, versions: boolean, }

export type RevealTarget = { "kind": "space" } | { "kind": "work", workId: string, } | { "kind": "branch", workId: string, branchId: string, } | { "kind": "root", workId: string, rootId: string, } | { "kind": "partCover", workId: string, branchId: string, } | { "kind": "outputs", workId: string, branchId: string, } | { "kind": "file", path: string, };

export type SystemPane = "microphone" | "spokenContent";

export interface WorkForm { id: string, label: string, description: string, }

export interface KitChoice { id: string, name: string, description: string, introduction: string, openingQuestion: string, defaultForm: string, forms: WorkForm[],
/**
 * The kinds of root the kit gives a work, for the conversation that starts it.
 */
rootTypes: RootType[],
/**
 * Whether the author names the levels of a work of this kit herself.
 */
ownLevels: boolean,
/**
 * What the three fields of the Zeed are called, when its species says; none keeps the usual names.
 */
zeed: string[],
/**
 * What a hyphen does in a text of its own: `list` or `dialogue`.
 */
dash: string, }

export interface Zeed { premise: string, centralProblem: string, intention: string, }

export interface TreeDetails { name: string, kitId: string, form: string,
/**
 * How a free work is divided, from the outside in; none is loose texts.
 */
levels?: SpeciesLevel[], }

export interface TreeTurn { question: string, answer: string,
/**
 * The fields of the Zeed this turn changed, found by comparing the Zeed before and after.
 */
changed: ZeedField[],
/**
 * How many roots this turn proposed that the conversation did not already hold.
 */
rootsProposed: number, }

export interface RootIdea { typeId: string, name: string, description: string,
/**
 * The AI that proposed it, as a file's front matter names it: filled in by the engine, whatever the
 * model says here. A conversation kept from before has none.
 */
by?: string, }

export type RootDecision = "pending" | "accepted" | "discarded";

export interface RootIdeaCard { idea: RootIdea, decision: RootDecision, }

export interface TreeDraft { id: string, details: TreeDetails, zeed: Zeed, turns: TreeTurn[], authored: string[], roots: RootIdeaCard[],
/**
 * The day it was last left for later, as `YYYY-MM-DD`; none in one kept before the day was written.
 */
saved?: string, }

export interface TreeReply { answer: string, zeed: Zeed, roots: RootIdea[],
/**
 * Filled in by the engine from the Zeed before and after: whatever the model says here is replaced.
 */
changed: ZeedField[],
/**
 * Filled in by the engine: the roots of the reply that the conversation did not hold.
 */
rootsProposed: number, }

export interface NewTreeOptions {
/**
 * Every kit, the first being the one offered by default.
 */
kits: KitChoice[], drafts: TreeDraft[], newDraftId: string, }

export interface CreatedTree { library: SpaceStatus, versionPending: boolean, }

export type CloseStatus = "pending" | "accepted" | "rejected";

export type CloseKind = "root" | "plan" | "practice" | "function" | "discovery";

export interface FoundOut {
/**
 * As the root's header writes the person: a path from the root, or `reader`.
 */
who: string,
/**
 * The person's name; none for who reads.
 */
name: string | null,
/**
 * Whether they know it now, rather than only suspect it.
 */
knows: boolean,
/**
 * The note that links the sentence to the part.
 */
note: string, }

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
status: CloseStatus,
/**
 * What the proposal changes in the author's voice, when it is a voice proposal.
 */
voice: VoiceChange | null,
/**
 * What the proposal changes.
 */
kind: CloseKind,
/**
 * For a plan proposal, what is still left to decide, as the card shows it.
 */
note: string | null,
/**
 * For a discovery proposal, who finds it out.
 */
found: FoundOut | null,
/**
 * The AI whose run proposed it, as its conversations name it; none in a close that did not keep it.
 */
by: string | null, }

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
 * The kit's name for the plan of the episode, when the kit has one.
 */
planLabel: string | null,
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

export interface RootRelation {
/**
 * The relationship's root.
 */
relationId: string,
/**
 * The other member of the pair.
 */
otherId: string,
/**
 * The words it is drawn with, when its file gives some.
 */
label: string | null, }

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
 * The `given` of the root she wrote the text over: it goes over no other text. Without it, the text is the one of the
 * revision the save matches.
 */
given?: string,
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
aliases: string[],
/**
 * Aliases she took off this root; another root that has the same one keeps it.
 */
dropped?: string[],
/**
 * Whether the author created the root with what the AI proposed in the form, so saving it also stamps `verified:` that day.
 */
confirm?: boolean, }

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
separator: string | null,
/**
 * The name of the property this field is read as; its label when the kit names none.
 */
property: string | null, }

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
 * Aliases that are a whole word of a person's name (a house called by its family's surname) and that
 * the author has not kept in Salud: they count no mentions until she decides.
 */
uncountedAliases: string[],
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
malformed: boolean,
/**
 * The author marked the root obsolete: it stays on disk, out of mentions, the map and the metrics.
 */
deprecated: boolean,
/**
 * The root's picture, relative to the root file, when it has one: what the lists and the map show in
 * place of its type's icon.
 */
picture: string | null,
/**
 * How the root goes to the editorial team in a chat turn.
 */
context: RootContext, }

export interface RootType {
/**
 * Whether the kind is kept for the roots of it, and never offered for a new one.
 */
unlisted?: boolean,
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
 * The icon the head of one of its roots shows in place of initials, when it is not a person (a secret's key).
 */
avatar: string | null,
/**
 * The heading the navigator gathers this type under with the other types that name the same one («Hilos y arcos»); each
 * keeps its own icon. Without it the type stands under its plural.
 */
navigatorGroup: string | null,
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
mapHidden: boolean,
/**
 * Where the roots of this type stand in the list of metrics, after those of the types that are relationship members (people):
 * the lower first. A type without it stands after those that have one, in the kit's order.
 */
metricsRank: number | null,
/**
 * Whether roots of this type can be what a relationship is between.
 */
relationMember: boolean,
/**
 * Whether this is the type that joins two roots with a label.
 */
relation: boolean,
/**
 * The words the map suggests for a line from a root of this type to a character («vive aquí»).
 */
linkLabels: string[], }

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
editable: boolean,
/**
 * Whether the values come from the data sheet the root's text opens with, not from its header: shown,
 * never rewritten.
 */
fromText: boolean,
/**
 * For one of the author's own fields (a row of her data sheet no field of the kit answers to), where it
 * stands in her list; none for a field of the kit.
 */
own: number | null, }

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
revision: string,
/**
 * The token its text was given to its page at, or last saved at: the header may have been written since.
 */
given: string,
/**
 * Why the header cannot be used, when the root is malformed.
 */
fault: RootFault | null,
/**
 * The day the author confirmed the root, when they did.
 */
verifiedAt: string | null,
/**
 * Whether the text opens with a data sheet (a table or list) whose keys are fields of the card: the card shows
 * those values, so the page may leave the sheet folded away. The text itself is never touched.
 */
sheet: boolean,
/**
 * The originals the root replaces, where the author kept them before they were brought in: its sources in
 * the work's archive, relative to the archive («biblia/04-nora.md»).
 */
replaces: string[],
/**
 * Its cover, the words of its picture and its gallery.
 */
media: RootMedia, }

export type RootContext = "always" | "detected" | "never";

export interface TemplatePropertyView {
/**
 * Its name.
 */
name: string,
/**
 * `text`, `list`, `option`, `root`, `moment`, `who-knows`, `text-per-root` or another.
 */
holds: string,
/**
 * The grey words under it while it is empty.
 */
help: string,
/**
 * The templates of the roots it takes; none means any.
 */
accepts: string[],
/**
 * The options to choose from, when it holds one of them.
 */
options: string[],
/**
 * `one`, `two` or `many`, when it says.
 */
howMany: string | null,
/**
 * Whether a new root shows it.
 */
shownAtCreation: boolean, }

export interface TemplateView {
/**
 * What the `type` of its roots says.
 */
id: string,
/**
 * Its name.
 */
title: string,
/**
 * The group of the sidebar.
 */
group: string,
/**
 * The name of its icon.
 */
icon: string,
/**
 * What it proposes, in order.
 */
properties: TemplatePropertyView[],
/**
 * How many roots use it.
 */
uses: number,
/**
 * Whether the species proposes it; otherwise it is the author's own.
 */
shipped: boolean,
/**
 * Whether one the species proposes is no longer as it came.
 */
changed: boolean, }

export interface RootSourceView {
/**
 * What a value names it with.
 */
id: string,
/**
 * The path it is at, as the file writes it.
 */
resource: string, }

export interface IncomingConnection {
/**
 * The root that writes it.
 */
from: string,
/**
 * The connection, as that file writes it.
 */
connection: ConnectionView, }

export interface IncomingLink {
/**
 * The root that has the property.
 */
from: string,
/**
 * The name of the property.
 */
property: string, }

export interface IncomingKnowledge {
/**
 * The root that keeps it.
 */
from: string,
/**
 * Every value it has had for this one, in the order of the file.
 */
values: PropertyValueView[], }

export interface RootPageData {
/**
 * «En una línea», empty when the root says none.
 */
description: string,
/**
 * The sources that have an id.
 */
sources: RootSourceView[],
/**
 * The connections other roots write towards this one, so that both pages show them (E141).
 */
incoming: IncomingConnection[],
/**
 * The properties of other roots that link this one, which shows on both pages (P6).
 */
linkedFrom: IncomingLink[],
/**
 * What this root knows or suspects, as the roots that keep it say it.
 */
knows: IncomingKnowledge[], }

export interface UsedProperty {
/**
 * Its name.
 */
name: string,
/**
 * What it holds.
 */
holds: string, }

export interface RemovedProperty {
/**
 * What the root says now.
 */
properties: RootProperties,
/**
 * What to take the removal back with.
 */
undo: string, }

export interface TemplatePlace {
/**
 * Its name.
 */
name: string,
/**
 * The group it is in: seen when a root is made, or offered later.
 */
shownAtCreation: boolean, }

export interface HoldsPreview {
/**
 * Values that become a link to a root by themselves.
 */
linked: number,
/**
 * Values that stay as they are written.
 */
kept: number,
/**
 * Roots of the template that have the property written.
 */
roots: number, }

export interface TemplateSwitch {
/**
 * The properties the template proposes that the root does not have.
 */
gains: string[],
/**
 * The properties the root has, all of which stay.
 */
keeps: string[], }

export interface SpeciesChoice {
/**
 * Its id.
 */
id: string,
/**
 * Its name.
 */
name: string, }

export interface SpeciesLevel {
/**
 * The id a branch keeps.
 */
id: string,
/**
 * Its name, one of them.
 */
singular: string,
/**
 * Its name, several.
 */
plural: string,
/**
 * `masculine` or `feminine`.
 */
gender: string,
/**
 * Whether its branches show a number.
 */
numbered: boolean, }

export interface SpeciesView {
/**
 * `free`, `long-form-narrative`, or another.
 */
id: string,
/**
 * Its name.
 */
title: string,
/**
 * The names of the levels.
 */
levels: SpeciesLevel[],
/**
 * `3.2` or `none`.
 */
numbers: string,
/**
 * What the order of the branches is called.
 */
outlineName: string,
/**
 * What the source material is called.
 */
materialName: string,
/**
 * `together` or `installments`.
 */
released: string,
/**
 * `approve` or `publish`.
 */
firmAt: string,
/**
 * `all` or `text`.
 */
goesOut: string,
/**
 * `list` or `dialogue`.
 */
dash: string,
/**
 * The questions of the Zeed.
 */
zeed: string[],
/**
 * What the Tone is measured in.
 */
tone: string[],
/**
 * What the AI reads for.
 */
readings: string[],
/**
 * Whether the work has its own `species.md`.
 */
own: boolean,
/**
 * Whether the app speaks of it as a story: a work with no `species.md` always does.
 */
narrative: boolean,
/**
 * Whether what is read of it are stories, as of short texts.
 */
shortTexts: boolean,
/**
 * The species the tree may be changed to, its own among them when it is one.
 */
choices: SpeciesChoice[], }

export interface PropertyValueView {
/**
 * Its words: one, or several for a list.
 */
words: string[],
/**
 * The branch it holds from, as the file writes it; none is since always.
 */
since: string | null,
/**
 * The id of the source it comes from.
 */
source: string | null,
/**
 * The root it is said of, in a text per root.
 */
of: string | null,
/**
 * Who it is about, in who knows.
 */
who: string | null,
/**
 * What was understood of a moment.
 */
understood?: MomentView,
/**
 * What is to come, in who knows.
 */
planned?: PlannedView,
/**
 * What that person thinks until then.
 */
believes?: string,
/**
 * How the branch of `since` stands now; only told, never read back.
 */
branch?: SinceBranch, }

export interface PropertyView {
/**
 * Its name.
 */
name: string,
/**
 * What it holds.
 */
holds: string,
/**
 * Every value it has had, in the order they are written.
 */
values: PropertyValueView[],
/**
 * What can be chosen, when the file itself lists it.
 */
options: string[], }

export interface LabelView {
/**
 * The words.
 */
value: string,
/**
 * The branch it holds from.
 */
since: string | null,
/**
 * How that branch stands now.
 */
branch?: SinceBranch, }

export interface ConnectionView {
/**
 * The other root, as the file writes it.
 */
with: string,
/**
 * Its labels.
 */
labels: LabelView[], }

export interface RootProperties {
/**
 * The revision a change has to be made on.
 */
revision: string,
/**
 * Its properties, in order.
 */
properties: PropertyView[],
/**
 * Its connections.
 */
connections: ConnectionView[],
/**
 * The label of a relationship, with its history.
 */
label: LabelView[],
/**
 * The type the root says, when it says one.
 */
template: string | null,
/**
 * Whether it says none that the work knows: it reads as a blank one, and keeps everything.
 */
unknownTemplate: boolean,
/**
 * The entries of the header's list of properties that do not read as one, as they stand.
 */
unread: string[], }

export type PropertyChange = { "kind": "add", name: string, holds: string, } | { "kind": "put", name: string, value: PropertyValueView, } | { "kind": "replace", name: string, index: number, value: PropertyValueView, } | { "kind": "removeValue", name: string, index: number, } | { "kind": "rename", name: string, to: string, } | { "kind": "options", name: string, options: string[], } | { "kind": "remove", name: string, } | { "kind": "connect", with: string, label: string, since: string | null, } | { "kind": "disconnect", with: string, } | { "kind": "label", label: string, since: string | null, };

export interface MomentView {
/**
 * `day`, `month`, `year`, `era` or `span`.
 */
kind: string,
/**
 * Where it starts.
 */
from?: string,
/**
 * Where it ends.
 */
to?: string,
/**
 * Whether it is only about then.
 */
approximate: boolean, }

export interface PlannedView {
/**
 * `knows`, `suspects` or `not-yet`.
 */
value: string,
/**
 * The branch; none means undecided.
 */
within?: string,
/**
 * How the branch it was in was called, after she deleted it.
 */
was?: string, }

export interface SinceBranch {
/**
 * Its id in the work, or where it was when it is gone.
 */
id: string,
/**
 * How a short place names it; empty when it is gone.
 */
label: string,
/**
 * Its place in the telling; none when it is gone.
 */
position: number | null,
/**
 * Whether it is not published yet.
 */
draft: boolean,
/**
 * Whether it no longer exists.
 */
gone: boolean, }

export interface TemplatePropertyEdit {
/**
 * A new name.
 */
name?: string,
/**
 * What it holds, for a new one; an existing one changes it with its preview.
 */
holds?: string,
/**
 * The grey words under it.
 */
help?: string,
/**
 * The templates of the roots it takes.
 */
accepts?: string[],
/**
 * The options to choose from.
 */
options?: string[],
/**
 * `one`, `two` or `many`.
 */
howMany?: string,
/**
 * Whether a new root shows it.
 */
shownAtCreation?: boolean, }

export interface SpeciesEdit {
/**
 * Another species: it brings its own words.
 */
species?: string,
/**
 * The levels as they stay, from the outside in; one with no id is new.
 */
levels?: SpeciesLevel[],
/**
 * `3.2` or `none`.
 */
numbers?: string,
/**
 * What the order of the branches is called.
 */
outlineName?: string,
/**
 * What the source material is called.
 */
materialName?: string,
/**
 * `together` or `installments`.
 */
released?: string,
/**
 * `all` or `text`.
 */
goesOut?: string,
/**
 * `list` or `dialogue`.
 */
dash?: string, }

export interface RootMedia {
/**
 * What the picture shows, when the author said.
 */
pictureAlt: string | null,
/**
 * The cover's file, relative to the root file.
 */
cover: string | null,
/**
 * The gallery, in the author's order.
 */
items: RootMediaItem[], }

export interface RootMediaItem {
/**
 * The file, relative to the root file, as the header writes it.
 */
file: string,
/**
 * The words the author gave it, empty when none.
 */
caption: string,
/**
 * What it is.
 */
kind: RootMediaKind, }

export type RootMediaKind = "image" | "audio" | "video";

export type RootMediaEdit = { "kind": "setPicture",
/**
 * The file, as the copy returned it.
 */
file: string, } | { "kind": "clearPicture" } | { "kind": "setPictureAlt",
/**
 * The words.
 */
alt: string, } | { "kind": "setCover",
/**
 * The file, as the copy returned it.
 */
file: string, } | { "kind": "clearCover" } | { "kind": "addMedia",
/**
 * The file, as the copy returned it.
 */
file: string,
/**
 * Its words, empty for none.
 */
caption: string, } | { "kind": "removeMedia",
/**
 * Its place in the gallery.
 */
row: number, } | { "kind": "captionMedia",
/**
 * Its place in the gallery.
 */
row: number,
/**
 * The words.
 */
caption: string, } | { "kind": "moveMedia",
/**
 * Where it is.
 */
from: number,
/**
 * Where it goes.
 */
to: number, };

export interface VoiceEvidence {
/**
 * The voice comments of the chapter on that passage the author accepted.
 */
accepted: number,
/**
 * Those they accepted or rejected.
 */
decided: number,
/**
 * The kit's level of the chapter.
 */
level: TypeInfo,
/**
 * Its number, when its type numbers.
 */
number: number | null, }

export interface VoicePending {
/**
 * The work whose close made it.
 */
workId: string,
/**
 * The part that was closed.
 */
branchId: string,
/**
 * The proposal, as the close decides it.
 */
id: string,
/**
 * The voice it moves.
 */
toward: VoiceToward,
/**
 * What it adds: a trait, or the name of a gap.
 */
text: string,
/**
 * The passage of the part it quotes.
 */
quote: string,
/**
 * The part of the quote the author would cut, for a gap.
 */
cut: string | null,
/**
 * How often the author accepted voice comments of that chapter that touch the same passage.
 */
evidence: VoiceEvidence | null,
/**
 * What the proposal would have the trait say.
 */
how: string | null,
/**
 * The trait it would change, with what it says now.
 */
replaces: string | null,
/**
 * «Cómo es» of that trait now.
 */
replacedHow: string,
/**
 * Every passage that explains it, the quoted one first.
 */
quotes: VoiceQuote[],
/**
 * Who proposed it.
 */
agent: string | null,
/**
 * The kit's level of what was closed, the group that holds the part when there is one.
 */
level: TypeInfo,
/**
 * Its number, when its type numbers.
 */
number: number | null,
/**
 * Where the quoted part stands.
 */
place: string,
/**
 * The kind of writing.
 */
kind: string,
/**
 * Whether the trait it changes is one the author wants to change and there is an ideal voice.
 */
towardDeclared: boolean, }

export interface GapFrequency {
/**
 * Occurrences in that chapter's published parts.
 */
count: number,
/**
 * The kit's level of that chapter.
 */
level: TypeInfo,
/**
 * Its number, when its type numbers.
 */
number: number | null,
/**
 * The chapter before it that has published parts, with its count.
 */
since: GapSince | null, }

export interface GapSince {
/**
 * Occurrences in that chapter's published parts.
 */
count: number,
/**
 * Its number, when its type numbers.
 */
number: number | null, }

export type VoiceToward = "current" | "ideal";

export interface VoiceChange {
/**
 * The voice it moves.
 */
toward: VoiceToward,
/**
 * The kind of writing, as the kit names it.
 */
kind: string,
/**
 * The name of that kind of writing, as shown to the author.
 */
kindName: string,
/**
 * The part of the quote the author would cut, for a gap.
 */
cut: string | null,
/**
 * The title of the work the quote comes from.
 */
work: string,
/**
 * Where in the work the quote is.
 */
place: string,
/**
 * «Cómo es», when the proposal describes a trait.
 */
how: string | null,
/**
 * The name of the trait it would change; none for a new one.
 */
replaces: string | null,
/**
 * More passages that explain it, each with the part the author cut, when there is one.
 */
also: VoiceQuote[],
/**
 * Who proposed it, as the author knows them.
 */
agent: string | null, }

export interface VoicePassage {
/**
 * The exact text.
 */
text: string,
/**
 * The work it came from.
 */
work: string,
/**
 * Where in the work, as the kit's compact labels give it.
 */
place: string,
/**
 * The day, as `YYYY-MM-DD`.
 */
date: string,
/**
 * What the author likes about it; empty when they have not said.
 */
note: string,
/**
 * The part it was taken from, when it can be found.
 */
at: VoicePlace | null, }

export interface VoiceGap {
/**
 * What the gap is.
 */
title: string,
/**
 * The example.
 */
text: string,
/**
 * The part of the example the author would cut.
 */
cut: string | null,
/**
 * The work it came from.
 */
work: string,
/**
 * Where in the work.
 */
place: string,
/**
 * The day, as `YYYY-MM-DD`.
 */
date: string,
/**
 * How often the part to cut is in the latest published chapter, against the one before.
 */
frequency: GapFrequency | null, }

export interface VoiceKindView {
/**
 * The kind's identifier, which names its files.
 */
id: string,
/**
 * The name shown to the author.
 */
name: string,
/**
 * How the author writes today, a line for each trait.
 */
traits: string[],
/**
 * The same traits, whole and in order: the first ones weigh most.
 */
items: VoiceTrait[],
/**
 * What the current voice's file says besides its traits, as it says it.
 */
kept: string[],
/**
 * What the author declares for the ideal voice.
 */
declared: string,
/**
 * The same, as the editor's blocks.
 */
declaredBlocks: Block[],
/**
 * The passages marked as "this is it".
 */
passages: VoicePassage[],
/**
 * Where the current voice falls short of the ideal one.
 */
gaps: VoiceGap[], }

export interface VoiceLog {
/**
 * The day, as `YYYY-MM-DD`; in a log written by hand, the words the author gave it.
 */
date: string,
/**
 * What kind of change it was.
 */
kind: string,
/**
 * What changed.
 */
text: string,
/**
 * The version that brings back what this line took away.
 */
restore: string | null, }

export interface VoiceView {
/**
 * Whether the close may propose changes toward the ideal voice.
 */
polish: boolean,
/**
 * Whether a work already uses the voice's folder name, so the voice cannot be kept.
 */
blocked: boolean,
/**
 * One entry per kind of writing.
 */
kinds: VoiceKindView[],
/**
 * The dated log, newest first.
 */
log: VoiceLog[],
/**
 * The voice proposals that closes left undecided, newest first.
 */
pending: VoicePending[], }

export interface VoiceSkillReceipt {
/**
 * The first file written, as the system names it.
 */
path: string,
/**
 * Every file written: one for each kind of writing that has a voice.
 */
paths: string[], }

export interface VoiceQuote {
/**
 * The exact words of the part.
 */
quote: string,
/**
 * What of them the author would cut.
 */
cut: string | null, }

export interface VoicePlace {
/**
 * The work.
 */
workId: string,
/**
 * The part.
 */
branchId: string,
/**
 * Where it stands, as the kit's compact labels give it.
 */
label: string,
/**
 * The gender of its level's noun, when it is published.
 */
published: Gender | null,
/**
 * The gender of its level's noun, when it is not published and is firm: approved, in a work
 * that comes out together.
 */
approved: Gender | null,
/**
 * Set when the part no longer says the passage and the author has not chosen to keep it.
 */
moved: VoiceMoved | null, }

export interface VoiceMoved {
/**
 * When the part last changed, in seconds since 1970: only who shows it knows the day it was for the author.
 */
at: number,
/**
 * The sentence of the part that is closest to it, when there is one.
 */
sentence: string | null, }

export interface VoiceExample {
/**
 * The passage.
 */
text: string,
/**
 * Where it is from, as the file says it; empty for a pasted text.
 */
label: string,
/**
 * The part it was taken from, when it can be found.
 */
at: VoicePlace | null, }

export interface VoiceTrait {
/**
 * What the trait's lines are now, to change them and no others.
 */
stamp: string,
/**
 * Its name.
 */
name: string,
/**
 * «Cómo es», as Markdown, for reading.
 */
how: string,
/**
 * «Cómo es», as the editor's blocks.
 */
howBlocks: Block[],
/**
 * «Cuándo no», as Markdown, for reading.
 */
whenNot: string,
/**
 * «Cuándo no», as the editor's blocks.
 */
whenBlocks: Block[],
/**
 * Whether the author wants to change it.
 */
change: boolean,
/**
 * «Así suena».
 */
examples: VoiceExample[], }

export interface TraitAt {
/**
 * Its place, from 0.
 */
index: number,
/**
 * The stamp the view gave it.
 */
stamp: string, }

export interface NewExample {
/**
 * The words.
 */
text: string,
/**
 * The work and part they were found in; neither for a pasted text.
 */
workId: string | null,
/**
 * The part.
 */
branchId: string | null, }

export type VoiceAction = { "type": "addTrait",
/**
 * Its name, never empty.
 */
name: string,
/**
 * «Cómo es».
 */
how: BlockEdit[],
/**
 * «Cuándo no».
 */
whenNot: BlockEdit[], } | { "type": "nameTrait",
/**
 * The trait.
 */
at: TraitAt,
/**
 * Its new name.
 */
name: string, } | { "type": "writeTrait",
/**
 * The trait.
 */
at: TraitAt,
/**
 * Which of the two.
 */
whenNot: boolean,
/**
 * What the field said when the author began: over anything else nothing is written.
 */
was: string,
/**
 * The editor's blocks.
 */
edits: BlockEdit[], } | { "type": "markTrait",
/**
 * The trait.
 */
at: TraitAt,
/**
 * Whether the author wants to change it.
 */
change: boolean, } | { "type": "moveTrait",
/**
 * The trait.
 */
at: TraitAt,
/**
 * Its new place, from 0.
 */
to: number, } | { "type": "duplicateTrait",
/**
 * The trait.
 */
at: TraitAt, } | { "type": "removeTrait",
/**
 * The trait.
 */
at: TraitAt, } | { "type": "addExample",
/**
 * The trait.
 */
at: TraitAt,
/**
 * The passage.
 */
example: NewExample, } | { "type": "removeExample",
/**
 * The trait.
 */
at: TraitAt,
/**
 * The passage's place, from 0.
 */
example: number, } | { "type": "replaceExample",
/**
 * The trait.
 */
at: TraitAt,
/**
 * The passage's place, from 0.
 */
example: number,
/**
 * The sentence.
 */
text: string, } | { "type": "declare",
/**
 * What the field said when the author began: over anything else nothing is written.
 */
was: string,
/**
 * The editor's blocks.
 */
edits: BlockEdit[], } | { "type": "setNote",
/**
 * The passage's place, from 0.
 */
index: number,
/**
 * Its words, to be sure it is that one.
 */
text: string,
/**
 * The note.
 */
note: string, } | { "type": "removePassage",
/**
 * The passage's place.
 */
index: number,
/**
 * Its words.
 */
text: string, } | { "type": "replacePassage",
/**
 * The passage's place.
 */
index: number,
/**
 * Its words.
 */
text: string,
/**
 * The sentence.
 */
with: string, } | { "type": "keepPassage",
/**
 * Its words.
 */
text: string, } | { "type": "restore",
/**
 * The version.
 */
id: string, };

export interface VoiceVersion {
/**
 * Its identifier.
 */
id: string,
/**
 * The day.
 */
date: string,
/**
 * What the change was.
 */
kind: string,
/**
 * The trait's name then.
 */
name: string,
/**
 * Who proposed it, for a proposal.
 */
agent: string | null,
/**
 * Whether the trait says this now.
 */
current: boolean, }

export interface VoiceSentence {
/**
 * The work.
 */
workId: string,
/**
 * The part.
 */
branchId: string,
/**
 * Where it stands.
 */
label: string,
/**
 * The sentence.
 */
text: string, }

export interface TogetherReason {
/**
 * The member's root.
 */
member: string,
/**
 * The reasons, in a fixed order.
 */
why: TogetherWhy[],
/**
 * What the author said about the member in this scene: they are there, they are not, or nothing.
 */
said: boolean | null, }

export type TogetherWhy = "listed" | "named" | "speaks" | "addressed" | "narrates" | "aided" | "confirmed" | "excluded";

export interface RelationScenes {
/**
 * The two roots it joins.
 */
members: TogetherMember[],
/**
 * The parts where it happens, in reading order.
 */
parts: TogetherPart[],
/**
 * How many scenes in all.
 */
scenes: number,
/**
 * How many grouping branches (chapters) they are in.
 */
groups: number,
/**
 * Some scenes live outside the grouping level.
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

export interface TogetherMember {
/**
 * The root.
 */
id: string,
/**
 * Its name.
 */
name: string,
/**
 * Its picture, relative to the root file, when it has one.
 */
picture: string | null, }

export interface TogetherPart {
/**
 * The part's branch.
 */
branchId: string,
/**
 * Its compact location in the tree.
 */
location: string,
/**
 * How a line names it in short, as the page's other lists do: «8 · Aida (III)», «Víspera · Kelly».
 */
short: string,
/**
 * The scenes, in reading order.
 */
scenes: TogetherScene[], }

export interface TogetherScene {
/**
 * The scene's number in its part, from 1.
 */
number: number,
/**
 * Where to open the part: the first name of either member in the scene, or its first paragraph.
 */
row: MentionRow,
/**
 * Why each member is taken to be there.
 */
reasons: TogetherReason[],
/**
 * One of them speaks to the other in the scene.
 */
talk: boolean,
/**
 * The author said a member is not in the scene, so the scene does not count.
 */
setAside: boolean,
/**
 * What names the scene: its heading, or its first words.
 */
title: string | null,
/**
 * Who tells the part, by name, when its own file or its chapter's says one.
 */
narrator: string | null, }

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
 * The text shown, without Markdown markers. A heading, list, quote or table gives its words
 * line by line, as the editor shows them.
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
 * The root's id, which its picture's link is relative to.
 */
id: string,
/**
 * Its picture, relative to the root file, when it has one.
 */
picture: string | null,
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

export type CodexStatus = { "kind": "missing" } | { "kind": "signedOut" } | { "kind": "connected" } | { "kind": "expired" } | { "kind": "error" };

export type ConsistencyProvider = "codex" | "claude";

export type SameModelReason = "codexOff" | "codexExpired" | "codexFailed" | "chosen";

export interface ReviewReading { id: string, label: string,
/**
 * What it looks for, in the kit's words.
 */
about: string,
/**
 * Whether it is chosen until the author says otherwise.
 */
chosen: boolean, lenses: string[],
/**
 * The labels its comments carry on disk.
 */
labels: CommentLabel[], }

export type ReviewStage = "cancelled" | "readingBranch" | "readingContext" | "reviewing" | "done" | "missing" | "outdated" | "signedOut" | "mcpUnavailable" | "unreadable" | "usageLimit" | "integrityError" | "error";

export interface ReviewSelection { revision: string, ranges: CommentRange[], }

export interface ReviewProgress { workId: string, branchId: string, stage: ReviewStage, commentId: string | null, lens: string | null, commentsByLens: number[],
/**
 * Which of the kit's readings this is, when the author asked for one.
 */
reading: string | null, provider: ConsistencyProvider | null, fallback: boolean,
/**
 * The run is the independent second reading before a part is approved.
 */
secondReading: boolean,
/**
 * Why Claude did the consistency check, when it did; the check is then by the model that may
 * have written the text.
 */
sameModelReason: SameModelReason | null,
/**
 * When the usage limit that stopped the review is lifted, in seconds since 1970, when Claude said.
 */
resetAt: number | null, }

export interface DiscussionRequest { revision: string, id: string, text: string | null, }

export type SecondReadingTrigger = "approve" | "draftAccepted";

export type SecondReadingSkip = "off" | "noModel" | "declined" | "failed";

export type SecondReadingOutcome = "ran" | "skipped";

export interface SecondReadingRecord { outcome: SecondReadingOutcome, trigger: SecondReadingTrigger | null,
/**
 * The model that read.
 */
reader: Model | null,
/**
 * The model that wrote the part's accepted draft.
 */
writer: Model | null,
/**
 * The reader is the writer: the same model, in a context that shares nothing with the writing.
 */
sameModel: boolean,
/**
 * How many comments it left.
 */
comments: number, reason: SecondReadingSkip | null, date: string, }

export interface SecondReadingState {
/**
 * «Segunda lectura antes de aprobar» is on: what the author chose or, until she does, whether two models are connected.
 */
enabled: boolean,
/**
 * The models connected now.
 */
connected: Model[],
/**
 * The model that would read now; none when no model is connected.
 */
reader: Model | null,
/**
 * The model that wrote the part's accepted draft, when an AI did.
 */
writer: Model | null, sameModel: boolean,
/**
 * What the log says of the whole of the part's present text; none when no reading was made or skipped since it last changed.
 */
record: SecondReadingRecord | null, }

export interface SecondReadingRequest { trigger: SecondReadingTrigger,
/**
 * The model she asks for by name: the one that could not finish, again, or the other one. None for the one that did not
 * write the draft.
 */
model: Model | null, }

export interface SecondReadingRun { trigger: SecondReadingTrigger, reader: Model,
/**
 * The model that wrote the part's accepted draft, when an AI did.
 */
writer: Model | null,
/**
 * The reader was the only model connected.
 */
alone: boolean,
/**
 * It reads only what the author has just accepted, not the whole part.
 */
passage: boolean,
/**
 * When it took the text it reads, in ISO 8601.
 */
at: string,
/**
 * How many paragraphs are not the ones it took.
 */
changed: number,
/**
 * The kit's readings it is made of, in order; none when the kit has none.
 */
readings: string[],
/**
 * How many of them have ended.
 */
done: number,
/**
 * How many comments say what it has found.
 */
comments: number,
/**
 * How it ended; none while it goes on.
 */
ended: ReviewStage | null,
/**
 * When the usage limit that stopped it is lifted, in seconds since 1970, when the model said.
 */
resetAt: number | null, }

export interface ReadingRequest {
/**
 * Which of the kit's readings, in the order they are made.
 */
readings: string[],
/**
 * The text the author sees, so that nothing else is read.
 */
revision: string,
/**
 * The passage to read, or none for the whole part.
 */
selection: ReviewSelection | null,
/**
 * The model to carry on with when another one stopped, from the reading it stopped in; none for the one
 * Settings gives each task.
 */
model: Model | null, }

export interface ReadingDone { id: string, comments: number, }

export interface LastReading {
/**
 * When the latest reading ended, in ISO 8601.
 */
at: string,
/**
 * The readings of that same text, in the order they were made.
 */
readings: ReadingDone[],
/**
 * How many paragraphs are not the ones that were read.
 */
changed: number, }

export type HealthFinding = { "kind": "missingFile", path: string, } | { "kind": "missingCover", branchId: string, title: string, } | { "kind": "malformedRoot", path: string, } | { "kind": "unreadable", place: PlaceKind, id: string, title: string, } | { "kind": "brokenLink", rootId: string, rootName: string, target: string, editable: boolean, } | { "kind": "oldKeys", rootId: string, rootName: string, keys: string[], } | { "kind": "aliasInName", alias: string,
/**
 * The root that declares the alias, by its name and its id.
 */
root: string, rootId: string,
/**
 * The names of the other roots it is part of.
 */
names: string[], } | { "kind": "repeatedAlias", alias: string,
/**
 * The roots' names, in the order of their ids.
 */
roots: string[],
/**
 * The roots' ids (their paths in the work), one for each name.
 */
rootIds: string[], } | { "kind": "connectionDown", service: Model, problem: ConnectionProblem, } | { "kind": "dictationModelPartial", received: number, total: number, } | { "kind": "ignoredType", id: string, } | { "kind": "indexStale", branches: number, } | { "kind": "versionsRefused" } | { "kind": "archivedRoots", archived: ArchivedRoots, } | { "kind": "linksNowhere",
/**
 * What kind of place the file is: it says how the screen opens it.
 */
place: PlaceKind,
/**
 * The file's id in its work.
 */
id: string,
/**
 * What the file is called for the author.
 */
title: string,
/**
 * How many of its links lead nowhere.
 */
links: number,
/**
 * Whether the main window can show the file: a branch of the tree, one of its documents, a root or
 * a note of the notebook. A file it cannot show (an episode's notes) is shown in the Finder.
 */
opens: boolean, };

export type ConnectionProblem = "outdated" | "expired" | "error";

export type Presence = "absent" | "draft" | "published";

export interface RepeatedWord { word: string, count: number, }

export interface IndexedCraft { minutes: number, rhythm: number[][], dialogue: number, repeats: RepeatedWord[],
/**
 * Stretches of consecutive sentences of nearly the same length.
 */
flat: FlatStretch[],
/**
 * How often each tracked word or phrase appears; only those that do appear.
 */
crutch: RepeatedWord[], }

export interface CraftRow { id: string, label: string, status: BranchStatus | null, craft: IndexedCraft, }

export interface RootMetrics { id: string, typeId: string, name: string, icon: string | null, count: number, presence: Presence[], latest: string | null, plantedAt: string | null, }

export interface RootPair { firstId: string, firstName: string, secondId: string, secondName: string, count: number, }

export interface MetricType { id: string, singular: string, plural: string,
/**
 * Whether the roots of this type are relationships: the metrics list people and things, and count the
 * relationships in scenes instead.
 */
relation: boolean, }

export interface GroupSpan {
/**
 * What the type of the groups calls one of them: «Capítulo», for a span of one group.
 */
label: string,
/**
 * The number of the first group, as it is written: «1».
 */
first: string,
/**
 * The number of the last group: «14».
 */
last: string,
/**
 * What the first group sits in, as a location names it: «Ep. 1»; none when it sits in nothing numbered.
 */
within: string | null,
/**
 * The number of what the last group sits in, when that is another one: «3».
 */
withinLast: string | null, }

export interface WorkMetrics { roots: RootMetrics[], parts: CraftRow[], groups: string[], groupLabel: string,
/**
 * The first and the last of the groups, by number, and what they sit in.
 */
groupSpan: GroupSpan | null, partLabel: string, types: MetricType[], pairs: RootPair[],
/**
 * The words and phrases the author tracks, as chosen in the space.
 */
crutchWords: string[],
/**
 * Métricas as the page draws it.
 */
board: MetricsBoard, }

export interface MetricsDraft { branchId: string, base: string, edits: BlockEdit[], }

export interface MetricsBoard {
/**
 * The parts that have text, in reading order.
 */
columns: BoardColumn[],
/**
 * What the columns sit in, in order, each over as many columns as it holds. Empty when they sit in nothing.
 */
groups: ColumnGroup[],
/**
 * The roots the text names, the people first, the most named first within each type.
 */
rows: BoardRow[], questions: Question[],
/**
 * How many questions the author set aside that would still be asked.
 */
setAside: number,
/**
 * The names two roots share whose mentions are counted for neither until the author says whose they are.
 */
sharedNames: SharedName[],
/**
 * The parts that could not be read.
 */
unread: BoardPart[],
/**
 * The parts with no text yet, in reading order.
 */
unwritten: BoardPart[], }

export interface BoardPart { id: string,
/**
 * The head of its column: «V», «8 III».
 */
short: string,
/**
 * How a sentence names it: «8 (III)», «Víspera · Theo».
 */
place: string,
/**
 * Its full name, with whose it is: «7 (II) · Iris».
 */
name: string,
/**
 * The day it is planned for, when it has one.
 */
planned: string | null, }

export interface BoardColumn { part: BoardPart, status: BranchStatus | null,
/**
 * Whether what it says is settled: published, or approved where the work comes out together.
 */
firm: boolean, minutes: number, paragraphs: PartParagraph[],
/**
 * The stretches of paragraphs that sound the same, as positions from 0 in `paragraphs`.
 */
level: LevelStretch[],
/**
 * Whether the author said the even pace of this part is on purpose.
 */
levelKept: boolean,
/**
 * The percentage of paragraphs in which someone speaks.
 */
spokenShare: number,
/**
 * The most paragraphs in a row in which nobody speaks.
 */
silence: number,
/**
 * The watched phrases that appear and the most repeated words, without the ones not to count.
 */
words: PartWord[], }

export interface LevelStretch { first: number, last: number, }

export interface ColumnGroup { label: string, columns: number, }

export interface BoardRow { id: string, typeId: string, name: string,
/**
 * Its name and aliases, to mark them in a sentence.
 */
names: string[], icon: string | null,
/**
 * Whether it is someone: a type relationships are between.
 */
person: boolean,
/**
 * How many times it is named in each column.
 */
counts: number[], }

export type QuestionKind = "gone" | "once" | "apart";

export interface NamedRoot { id: string, name: string, }

export interface Question { key: string, fact: string, kind: QuestionKind, roots: NamedRoot[],
/**
 * The column of the last part it appeared in; none for two who never met.
 */
column: number | null,
/**
 * How many written parts came after it.
 */
missed: number, }

export interface SharedMention { partId: string, place: string,
/**
 * Its block, to open it in the text.
 */
block: number,
/**
 * Its paragraph, counted from 1 among those with text.
 */
paragraph: number, sentence: string, }

export interface SharedName {
/**
 * The name as a root declares it.
 */
name: string,
/**
 * The name as it is compared: what is said to be someone's.
 */
key: string, roots: NamedRoot[],
/**
 * Whether all of them are people.
 */
people: boolean, mentions: SharedMention[], }

export interface PartParagraph { block: number,
/**
 * The words of its sentences, on average.
 */
words: number,
/**
 * How many of its sentences are longer than forty words.
 */
long: number, spoken: boolean, opening: string, }

export interface PartWord { word: string, count: number, paragraphs: number[], tracked: boolean, }

export type AsideChange = { "kind": "question", key: string, fact: string, } | { "kind": "showQuestion", key: string, } | { "kind": "showQuestions" } | { "kind": "level", part: string, on: boolean, } | { "kind": "word", word: string, on: boolean, } | { "kind": "name", name: string, root: string | null, };

export interface UnknownNameCard {
/**
 * The word as it is written.
 */
word: string,
/**
 * How many times it appears.
 */
count: number,
/**
 * The block of its first appearance.
 */
block: number,
/**
 * The root it looks like an alias of, when it abbreviates one.
 */
rootId: string | null,
/**
 * The name of that root as it is written in the text.
 */
rootName: string | null, }

export interface PlotDecision {
/**
 * The file's id in the work.
 */
id: string,
/**
 * The kind of notebook entry it is: `decision`, or the kind of another entry that keeps phrases.
 */
kind: string,
/**
 * The entry's title.
 */
name: string,
/**
 * The day it was decided, as the author wrote it.
 */
decidedOn: string | null,
/**
 * Who decided it.
 */
decidedBy: string | null,
/**
 * The version that holds from now on.
 */
decision: string | null,
/**
 * The version it replaced.
 */
replaces: string | null,
/**
 * How the replaced version was told.
 */
retiredPhrases: string[],
/**
 * The places the author said already tell it right, as `file#phrase`.
 */
kept: string[],
/**
 * Whether the decision itself was retired: it is no longer watched.
 */
retired: boolean, }

export interface Notebook {
/**
 * The sections, in the order the interface shows them.
 */
sections: NotebookSection[], }

export interface NotebookSection {
/**
 * The kind: `decision`, `revision`, `note` or one the kit adds.
 */
kind: string,
/**
 * The name the kit gives the section; the interface names those every work has.
 */
label: string | null,
/**
 * What the section keeps, in a line, when the kit says.
 */
hint: string | null,
/**
 * Its entries, newest first.
 */
entries: NotebookEntry[],
/**
 * The notes that are there and cannot be read; only the notes' section has any.
 */
unreadable: UnreadableNote[], }

export interface NotebookEntry {
/**
 * The file's id in the work.
 */
id: string,
/**
 * The hash of the file as read: what a save is based on.
 */
revision: string,
/**
 * The kind: `decision`, `revision`, `note` or one the kit adds.
 */
kind: string,
/**
 * What the entry is called.
 */
title: string,
/**
 * The day it is about, as the author wrote it.
 */
date: string | null,
/**
 * When the author last edited it, for a note she has edited.
 */
edited: string | null,
/**
 * Whether it is a note with no title of its own: `title` is then its first sentence.
 */
untitled: boolean,
/**
 * A few plain words of its text, for a note's line in the list.
 */
excerpt: string,
/**
 * The branch it is about, when it is linked to one.
 */
about: string | null,
/**
 * Where that branch sits, when it is still in the work.
 */
aboutName: string | null,
/**
 * Who decided it.
 */
decidedBy: string | null,
/**
 * What holds now.
 */
decision: string | null,
/**
 * What it replaced.
 */
replaces: string | null,
/**
 * How the replaced version was told: the phrases Revisar looks for.
 */
phrases: string[],
/**
 * The places the author said already tell it right, as `file#phrase`.
 */
kept: string[],
/**
 * The passage as it read, when Vivarium noted a revision.
 */
before: string | null,
/**
 * The passage as it reads now, when Vivarium noted a revision.
 */
after: string | null,
/**
 * The state the author gave it, as written.
 */
state: string | null,
/**
 * Whether it is retired: it is no longer watched.
 */
retired: boolean,
/**
 * Where it was brought in from, when it was: a file of the author's, as its path says.
 */
origin: string | null,
/**
 * The conversation of the chat this note was saved from, when it was: what it says is not only the author's.
 */
conversation?: string,
/**
 * Who the entry is about, when it says what somebody knows.
 */
who: string | null,
/**
 * Until when what it says holds, as the author wrote it.
 */
until: string | null,
/**
 * Its text.
 */
text: string,
/**
 * The pictures, sounds and films its text holds on lines of their own, in order.
 */
media: EntryMedia[],
/**
 * Whether it is a root kept in the decision folder of `roots/`, where it stays.
 */
legacy: boolean, }

export interface EntryMedia {
/**
 * What the file is.
 */
fileKind: MediaBlockKind,
/**
 * The alt text of a picture, the caption of a sound or film.
 */
text: string,
/**
 * The path as the line writes it, relative to the entry's file.
 */
path: string,
/**
 * How many blocks of the text come before it.
 */
after: number, }

export interface NotebookEdit {
/**
 * The new title.
 */
title: string | null,
/**
 * The new day.
 */
date: string | null,
/**
 * The branch it is about.
 */
about: string | null,
/**
 * Who decided it.
 */
decidedBy: string | null,
/**
 * What holds now.
 */
decision: string | null,
/**
 * What it replaced.
 */
replaces: string | null,
/**
 * The state.
 */
state: string | null,
/**
 * The retired phrases, all of them.
 */
phrases: string[] | null,
/**
 * The text.
 */
text: string | null,
/**
 * The pictures, sounds and films, all of them, in order.
 */
media: EntryMedia[] | null, }

export interface UnreadableNote {
/**
 * The file's id in the work.
 */
id: string,
/**
 * The file's name, without its ending.
 */
title: string, }

export interface NotePart {
/**
 * The words that name who speaks; none in a note of her own.
 */
speaker: string | null,
/**
 * Whether the author says it.
 */
mine: boolean,
/**
 * Whether it is a proposal the conversation held.
 */
proposal: boolean,
/**
 * The number its first block has among those of the file, from 0, as the search counts them.
 */
first: number,
/**
 * Its text, as the editor shows it.
 */
blocks: Block[], }

export interface NotePage {
/**
 * Its line in the list.
 */
entry: NotebookEntry,
/**
 * The file as read: what her edits are applied to.
 */
source: string,
/**
 * The title she gave it; empty when she gave none.
 */
title: string,
/**
 * Its text, in order.
 */
parts: NotePart[], }

export interface NoteDraft {
/**
 * The hash of the file as it is on disk, as far as the page knows.
 */
revision: string,
/**
 * The file as the page opened it: the blocks of the edits are blocks of this text.
 */
source: string,
/**
 * Her title; empty for none.
 */
title: string,
/**
 * The blocks of each part, all of them.
 */
parts: BlockEdit[][], }

export interface OutlineStructure {
/**
 * Its sections, in reading order.
 */
sections: OutlineSection[], }

export interface OutlineSection {
/**
 * The branch whose own document is the section's: none for the texts that stand at the top of the work.
 */
id: string | null,
/**
 * Its label, as the navigator shows it; empty for the texts that stand at the top of the work.
 */
label: string,
/**
 * Its number as it is written.
 */
numberText: string | null,
/**
 * The title the author gave it.
 */
title: string | null,
/**
 * Its type, when it is a branch.
 */
level: TypeInfo | null,
/**
 * Its status, as the navigator shows it.
 */
status: NodeStatus | null,
/**
 * The day it was published, or the day it is planned for.
 */
day: string | null,
/**
 * The first lines of its plan, when its type holds one and its text says something.
 */
plan: string | null,
/**
 * Whether everything it holds that is published is published.
 */
published: boolean,
/**
 * Whether it holds where the author resumes.
 */
resume: boolean,
/**
 * The branches below it, down to the publishable units, in reading order.
 */
rows: OutlineRow[], }

export interface OutlineRow {
/**
 * The branch's identifier: what opens it.
 */
id: string,
/**
 * How many branches of the section it sits inside.
 */
depth: number,
/**
 * Its label, as the navigator shows it.
 */
label: string,
/**
 * Its number as it is written, when its type numbers: the quiet prefix of its title.
 */
numberText: string | null,
/**
 * The title the author gave it.
 */
title: string | null,
/**
 * Its type.
 */
level: TypeInfo,
/**
 * Whether it has a type of its own.
 */
typed: boolean,
/**
 * Its status, as the navigator shows it.
 */
status: NodeStatus | null,
/**
 * The day it was published, or the day it is planned for, as `YYYY-MM-DD`.
 */
day: string | null,
/**
 * The name of the character who tells it, when its own file says one.
 */
pointOfView: string | null,
/**
 * The words of its prose; for a branch that holds others, the words of what it holds.
 */
words: number | null,
/**
 * Whether it holds other branches.
 */
container: boolean,
/**
 * Whether it is where the author resumes.
 */
resume: boolean, }

export interface OutlineReference {
/**
 * Where the stretch starts.
 */
start: number,
/**
 * Where it ends.
 */
end: number,
/**
 * The branch it names.
 */
branchId: string, }

export interface OutlinePerson {
/**
 * Where the stretch starts.
 */
start: number,
/**
 * Where it ends.
 */
end: number,
/**
 * The root it names.
 */
rootId: string, }

export type PlaceKind = "branch" | "root" | "document" | "entry" | "file";

export type LinkProblemKind = "missingFile" | "missingHeading";

export interface BrokenLink {
/**
 * What the link says.
 */
text: string,
/**
 * Where it points, exactly as written.
 */
target: string,
/**
 * What is wrong.
 */
kind: LinkProblemKind, }

export interface LinkFile {
/**
 * The work the file belongs to, when it belongs to one.
 */
workId: string | null,
/**
 * The file's id in its work, or its path in the space when `kind` is `file`.
 */
id: string,
/**
 * What kind of place it is: it says how the screen opens it.
 */
kind: PlaceKind,
/**
 * The file's path in the space.
 */
name: string,
/**
 * What the file is called, for the author: its title, its first heading, or its name in words.
 */
title: string,
/**
 * Its broken links, in the order of the text.
 */
problems: BrokenLink[], }

export interface LinkRepairText {
/**
 * As it is written now.
 */
before: string,
/**
 * As it would be written, or is now that it was repaired.
 */
after: string, }

export interface RetiredHit {
/**
 * The retired phrase it tells.
 */
phrase: string,
/**
 * The sentence, exactly as it is written.
 */
quote: string,
/**
 * The paragraph it is in, from zero.
 */
block: number, }

export interface RetiredPlace {
/**
 * The file's id in the work.
 */
id: string,
/**
 * What kind of document it is.
 */
kind: PlaceKind,
/**
 * The name the author knows it by; for a branch, where it sits.
 */
name: string,
/**
 * The same on one short line: «8 · Aida (I)» for a part, its name for anything else.
 */
short: string,
/**
 * Whether it is firm text, published or approved where the work comes out together: it changes only when the author accepts a change.
 */
published: boolean,
/**
 * Every sentence of it that tells the old version.
 */
hits: RetiredHit[], }

export interface DecisionReport {
/**
 * The decision.
 */
decision: PlotDecision,
/**
 * The places that still tell the old version, in the order of the work.
 */
places: RetiredPlace[], }

export interface RetiredFinding {
/**
 * The decision's root id.
 */
decisionId: string,
/**
 * The decision's title.
 */
decisionName: string,
/**
 * The version that holds from now on, when the decision says it.
 */
decision: string | null,
/**
 * The day it was decided.
 */
decidedOn: string | null,
/**
 * The retired phrase the sentence tells.
 */
phrase: string,
/**
 * The sentence, exactly as it is written.
 */
quote: string,
/**
 * The paragraph it is in, from zero.
 */
block: number, }

export interface FlatStretch { block: number, first: number, last: number, sentences: number, }

export interface IgnoredWords {
/**
 * Words the spelling check no longer marks in this work.
 */
words: string[],
/**
 * Capitalised words the check no longer offers as names in this work.
 */
names: string[],
/**
 * Whether misspellings are underlined in this work, when its author said otherwise than the space does.
 */
underline: boolean | null, }

export type IgnoreEdit = { "kind": "word", word: string, } | { "kind": "name", word: string, } | { "kind": "restore", word: string, } | { "kind": "underline", on: boolean, };

export interface WordEntry {
/**
 * The word the dictionary found, which may be another form of the one asked.
 */
word: string,
/**
 * Its first sense, without examples.
 */
definition: string, }

export type LookUpIn = "dictionary" | "web";

export type EditAction = "cut" | "copy" | "paste";

export interface PasteOffer {
/**
 * Words, which every text and field takes.
 */
words: boolean,
/**
 * A picture or a file, which only a text with blocks takes.
 */
files: boolean, }

export interface StyleWork {
/**
 * The work's folder name.
 */
id: string,
/**
 * The work's title.
 */
title: string,
/**
 * The lines under the work's section.
 */
text: string,
/**
 * Those of them that say no cap, and so are not applied.
 */
unread: string[],
/**
 * The dialect that applies to its dialogue, with the author's lines under it: `neutro`,
 * `peninsular` or `rioplatense`, or none when nothing says.
 */
dialect: string | null, }

export interface StyleCapsView {
/**
 * The lines under «Todas mis obras».
 */
everywhere: string,
/**
 * Those of them that say no cap, and so are not applied.
 */
everywhereUnread: string[],
/**
 * One entry per work of the space.
 */
works: StyleWork[], }

export interface StyleCard {
/**
 * `meanSentence`, `comparison`, `chained`, `forbidden` or `limit`.
 */
kind: string,
/**
 * The block of the part (counting every block, from 0).
 */
block: number,
/**
 * The paragraph, counting those that hold sentences, from 1.
 */
paragraph: number,
/**
 * The sentence.
 */
quote: string,
/**
 * The word or phrase, when the cap is about one.
 */
term: string | null,
/**
 * How much the part has.
 */
count: number,
/**
 * How much the cap allows.
 */
limit: number, }

export interface DialectCard {
/**
 * The block of the part.
 */
block: number,
/**
 * The paragraph, counting those that hold sentences, from 1.
 */
paragraph: number,
/**
 * The dialogue line.
 */
quote: string,
/**
 * The form as written.
 */
form: string,
/**
 * `voseo`, `vosotros` or `both`.
 */
kind: string,
/**
 * The neutral form, when it is known.
 */
suggestion: string | null, }

export interface ResourcePart {
/**
 * The part's file.
 */
branchId: string,
/**
 * The part's label.
 */
label: string,
/**
 * How often it tells the phrase.
 */
count: number, }

export interface ResourceHolder {
/**
 * The root.
 */
rootId: string,
/**
 * Its name as the root declares it.
 */
name: string,
/**
 * The sentence that gives it the trait.
 */
quote: string,
/**
 * The part's file.
 */
branchId: string,
/**
 * The part's label.
 */
label: string, }

export interface ResourceCard {
/**
 * `phrase` or `trait`.
 */
kind: string,
/**
 * The phrase, or the trait's name.
 */
name: string,
/**
 * The parts that tell the phrase.
 */
parts: ResourcePart[],
/**
 * The characters that have the trait.
 */
holders: ResourceHolder[], }

export interface StyleReport {
/**
 * The caps the part goes past.
 */
cards: StyleCard[],
/**
 * The dialect of the work's dialogue, when one is set.
 */
dialect: string | null,
/**
 * The dialogue forms the dialect does not use.
 */
dialectSlips: DialectCard[],
/**
 * What the work repeats across parts, among the parts this one is.
 */
resources: ResourceCard[], }

export interface ExampleCard {
/**
 * What the author did not want.
 */
before: string,
/**
 * What they wanted.
 */
after: string, }

export interface PreferenceCard {
/**
 * The rule's id.
 */
id: string,
/**
 * The rule in the author's words.
 */
rule: string,
/**
 * The kind of scene it applies to; empty for every scene.
 */
scene: string,
/**
 * What the author did not want.
 */
before: string,
/**
 * What they wanted.
 */
after: string,
/**
 * More examples.
 */
more: ExampleCard[],
/**
 * The day it was written down.
 */
since: string,
/**
 * How many corrections stand behind it.
 */
times: number,
/**
 * Where it comes from.
 */
origin: string,
/**
 * The rule a proposal would strengthen.
 */
strengthens: string | null,
/**
 * That rule's words.
 */
strengthensRule: string | null, }

export interface PreferencesView {
/**
 * The accepted rules, in the file's order.
 */
rules: PreferenceCard[],
/**
 * The proposals that wait for the author.
 */
proposals: PreferenceCard[],
/**
 * The kinds of scene to choose from: the kit's, then any the author wrote.
 */
sceneKinds: string[], }

export interface PreferenceEdit {
/**
 * The rule.
 */
rule: string,
/**
 * The kind of scene; empty for every scene.
 */
scene: string,
/**
 * What they did not want.
 */
before: string,
/**
 * What they wanted.
 */
after: string, }

export interface WhereDay {
/**
 * The day as `YYYY-MM-DD`, for whatever needs to tell days apart; never shown as such.
 */
date: string,
/**
 * The day of the month.
 */
day: number,
/**
 * The month, 1 to 12.
 */
month: number,
/**
 * The day of the week, Sunday first (0).
 */
weekday: number,
/**
 * How many days before today it is: 0 today, 1 yesterday, negative for a day still to come.
 */
daysAgo: number, }

export interface ViewMoment { day: WhereDay,
/**
 * «23:40».
 */
time: string,
/**
 * The hour alone, for «a la 1:05».
 */
hour: number, }

export interface TodayPart {
/**
 * What «Seguir escribiendo» and «Preparar» open.
 */
branchId: string,
/**
 * How a line names it in short: «8 (III)».
 */
name: string,
/**
 * Who tells it, when its file or the one around it says.
 */
pointOfView: string | null,
/**
 * Its type, for «Preparar la parte».
 */
level: TypeInfo,
/**
 * The plan around it, as its file holds it: the view takes the item that names the part.
 */
plan: string | null,
/**
 * The words a plan names the part by: «8 (III)», «Parte (III)».
 */
planNames: string[],
/**
 * When the author last wrote in it, when it is where she left off.
 */
leftAt: ViewMoment | null,
/**
 * The words it holds.
 */
words: number,
/**
 * «unas N palabras»: the usual length of the published parts, to the nearest hundred; none when none is published.
 */
usualWords: number | null,
/**
 * How long its text takes to read.
 */
readingMinutes: number, }

export type StopState = "published" | "current" | "ahead";

export interface SeasonStop { branchId: string,
/**
 * What the dot says: its number, or its place in the run.
 */
number: string, state: StopState, }

export interface Season {
/**
 * What the kit calls the run, «La temporada»; none when it names nothing (the view says the work's title).
 */
whole: string | null,
/**
 * The type of the stops, «episodio».
 */
level: TypeInfo | null, stops: SeasonStop[],
/**
 * The place of the current stop, from 1.
 */
current: number | null,
/**
 * How many parts are published, and how many the work has.
 */
published: number, total: number,
/**
 * The outline, when the work has one: «Abrir la escaleta».
 */
outlineId: string | null, }

export interface Week { parts: number, days: number, }

export interface Forecast {
/**
 * The last stop's title, or its label; the last part's name when the work has no plans.
 */
name: string, day: WhereDay, }

export type BufferState = "onTime" | "ahead" | "behind";

export type StripState = "published" | "today" | "planned" | "missed" | "quiet";

export interface StripPart { branchId: string, name: string,
/**
 * Whether it came out that day; else it is planned for it.
 */
published: boolean, }

export interface StripDay { day: WhereDay, state: StripState,
/**
 * The parts out that day (today included), then the ones planned for it.
 */
parts: StripPart[], }

export interface DeliveryPlan {
/**
 * The parts planned from today on.
 */
parts: number,
/**
 * How many a day, when every day of the plan holds the same.
 */
perDay: number | null,
/**
 * The last day planned, when one is today or later.
 */
until: WhereDay | null, buffer: BufferState,
/**
 * The parts ahead or behind.
 */
bufferParts: number,
/**
 * From six days ago to the last day planned.
 */
days: StripDay[], }

export interface Opening { level: TypeInfo,
/**
 * Its number as written, when its type numbers.
 */
number: string | null,
/**
 * The title the author gave it.
 */
title: string | null, }

export type SinceItem = { "kind": "published", day: WhereDay, names: string[],
/**
 * Who tells them, when one tells them all.
 */
pointOfView: string | null,
/**
 * The branch with a plan whose first part came out that day: «empieza el episodio 4».
 */
opens: Opening | null,
/**
 * For a day with one part that had a day planned: how many days before it the part came out
 * (after it, when negative).
 */
early: number | null, } | { "kind": "completed", day: WhereDay, branch: Opening,
/**
 * The part it closed with.
 */
last: string, } | { "kind": "decided", day: WhereDay, title: string,
/**
 * Who decided it, when the entry says; with several, when they all say the same.
 */
by: string | null,
/**
 * What each one decided, when several of that day begin with the same words and share the title.
 */
each: string[], };

export interface Since { from: WhereDay, items: SinceItem[], }

export interface PendingDecisions {
/**
 * How many decisions are still to be carried into the text.
 */
count: number,
/**
 * The newest one.
 */
decisionId: string,
/**
 * The first place that still tells what it replaced.
 */
place: RetiredPlace,
/**
 * The day it was decided.
 */
decided: WhereDay | null, }

export interface PendingThreads {
/**
 * How many threads are open.
 */
count: number,
/**
 * The one planted last.
 */
rootId: string, name: string,
/**
 * The part it was planted in.
 */
plantedIn: string | null, }

export interface Pending { decisions: PendingDecisions | null, threads: PendingThreads | null,
/**
 * The practice guide's line for now.
 */
practice: string | null, }

export interface CloseNote {
/**
 * Its paragraph, as the editor names it: a press writes in it where it is.
 */
blockId: string,
/**
 * The paragraph after its bold opening, in Markdown.
 */
text: string,
/**
 * The day its opening names.
 */
day: WhereDay, }

export interface WhereWeAreView {
/**
 * Today, for the heading: «Martes 15 de diciembre».
 */
today: WhereDay,
/**
 * The work comes out together: what counts is what is approved, month by month.
 */
together: boolean,
/**
 * When the last cycle close was made: «la última, lun 14 dic a las 23:40».
 */
lastClose: ViewMoment | null, todayPart: TodayPart | null, season: Season | null, week: Week | null, forecast: Forecast | null, plan: DeliveryPlan | null, since: Since, pending: Pending, note: CloseNote | null,
/**
 * Every block of the text the view does not use, in order, with the ids the editor holds when the document is
 * the open one: «Notas», drawn and edited in place as every view's.
 */
notes: Block[], }

export interface PairingConfirm {
/**
 * The name the phone gave itself.
 */
name: string,
/**
 * The six digits the phone shows too.
 */
code: string, }

export interface PairedDevice {
/**
 * The name the phone gave itself.
 */
name: string,
/**
 * The SHA-256 fingerprint of its certificate.
 */
fingerprint: string,
/**
 * When it was paired, in seconds since 1970.
 */
pairedAt: number, }

export interface PairingOffer {
/**
 * The text the QR code holds.
 */
payload: string,
/**
 * When the token stops working, in seconds since 1970.
 */
expiresAt: number, }

export interface HubView {
/**
 * The Mac's name, as a phone is told.
 */
name: string,
/**
 * The paired phones.
 */
devices: PairedDevice[],
/**
 * The pairing window, while one is open.
 */
offer: PairingOffer | null,
/**
 * A phone that presented a valid token and waits for the author's answer.
 */
confirm: PairingConfirm | null,
/**
 * Whether the Mac accepts connections now.
 */
listening: boolean, }

export interface DraftAnchor { revision: string, index: number | null, paragraph: string, offset: number, }

export type SecondReadingAsk = { "kind": "read",
/**
 * The part.
 */
branchId: string, } | { "kind": "start",
/**
 * The part.
 */
branchId: string,
/**
 * Why, and by which model, as the desktop asks.
 */
request: SecondReadingRequest, } | { "kind": "stop",
/**
 * The part.
 */
branchId: string, } | { "kind": "setting",
/**
 * What she chose.
 */
enabled: boolean | null, };

export type CloseStep = { "kind": "read" } | { "kind": "prepare" } | { "kind": "decide",
/**
 * The proposal.
 */
proposalId: string,
/**
 * What she decided, as the desktop sends it.
 */
choice: CloseDecision, } | { "kind": "finish" };

export interface ModelChoice {
/**
 * The task.
 */
task: Task,
/**
 * The model, or none for the default.
 */
model: string | null,
/**
 * The effort, or none for the default.
 */
effort: Effort | null, }

export type LineChoice = { "kind": "confirm",
/**
 * Who speaks.
 */
speaker: string | null,
/**
 * To whom.
 */
addressee: string | null, } | { "kind": "dismiss" };

export interface TreeRecord {
/**
 * The work's folder.
 */
workId: string,
/**
 * When she created the tree: the date the work's decision log gives its lines.
 */
date: string,
/**
 * The roots she accepted or discarded, in the conversation's order.
 */
roots: RootIdeaCard[], }

export type PhoneRecord = { "kind": "card",
/**
 * The part's file in the space.
 */
path: string,
/**
 * The day of the decision.
 */
date: string,
/**
 * The card as she left it.
 */
comment: Comment,
/**
 * What the proposal said before she changed its words, when she did.
 */
proposed: string | null, } | { "kind": "deleted",
/**
 * The part's file in the space.
 */
path: string,
/**
 * The day she removed it.
 */
date: string,
/**
 * The card.
 */
id: string,
/**
 * The words it was about.
 */
quote: string, } | { "kind": "check",
/**
 * The part's file in the space.
 */
path: string,
/**
 * The day it ran.
 */
date: string,
/**
 * How many slips it found.
 */
warnings: number, } | { "kind": "ignore",
/**
 * The work.
 */
workId: string,
/**
 * What she did.
 */
edit: IgnoreEdit, } | { "kind": "unread",
/**
 * The part's file in the space.
 */
path: string,
/**
 * The day.
 */
date: string,
/**
 * Why there was none.
 */
reason: SecondReadingSkip,
/**
 * What made the app offer it.
 */
trigger: SecondReadingTrigger, } | { "kind": "keepAlias",
/**
 * The work.
 */
workId: string,
/**
 * The alias.
 */
alias: string, };

export type AiCall = { "type": "send",
/**
 * The phone's id for this request.
 */
id: string,
/**
 * The work the conversation belongs to.
 */
workId: string,
/**
 * The message, as the desktop sends it.
 */
request: ChatRequest, } | { "type": "watch",
/**
 * The work.
 */
workId: string,
/**
 * The conversation.
 */
conversationId: string,
/**
 * The last version the phone has.
 */
seen: number, } | { "type": "conversations",
/**
 * The work.
 */
workId: string, } | { "type": "changeConversation",
/**
 * The work.
 */
workId: string,
/**
 * The conversation.
 */
conversationId: string,
/**
 * What she changes of it.
 */
change: ConversationChange, } | { "type": "deleteConversation",
/**
 * The work.
 */
workId: string,
/**
 * The conversation.
 */
conversationId: string, } | { "type": "restoreConversation",
/**
 * The work.
 */
workId: string,
/**
 * The conversation.
 */
conversationId: string, } | { "type": "conversation",
/**
 * The work.
 */
workId: string,
/**
 * The conversation.
 */
conversationId: string, } | { "type": "decide",
/**
 * The work.
 */
workId: string,
/**
 * The conversation.
 */
conversationId: string,
/**
 * The proposal.
 */
proposalId: string,
/**
 * What she decided, with the exact text she accepts.
 */
action: ChatAction, } | { "type": "undo",
/**
 * The work.
 */
workId: string,
/**
 * The conversation.
 */
conversationId: string,
/**
 * The card.
 */
proposalId: string, } | { "type": "stop",
/**
 * The work.
 */
workId: string,
/**
 * The conversation.
 */
conversationId: string, } | { "type": "draft",
/**
 * The phone's id for this request.
 */
id: string,
/**
 * The work.
 */
workId: string,
/**
 * The part.
 */
branchId: string,
/**
 * What she asks of the draft.
 */
action: DraftAction,
/**
 * Where a draft she asks for goes: by its words, for she may have written on while the request waited. The phone's engine
 * gives it.
 */
anchor?: DraftAnchor, } | { "type": "read",
/**
 * The phone's id for this request.
 */
id: string,
/**
 * The work.
 */
workId: string,
/**
 * The part.
 */
branchId: string,
/**
 * The readings, the revision and the passage.
 */
request: ReadingRequest, } | { "type": "reading",
/**
 * The work.
 */
workId: string,
/**
 * The part.
 */
branchId: string, } | { "type": "stopReading",
/**
 * The work.
 */
workId: string,
/**
 * The part.
 */
branchId: string, } | { "type": "secondReading",
/**
 * The phone's id for this request.
 */
id: string,
/**
 * The work; empty for the setting alone.
 */
workId: string,
/**
 * Claude is connected on the Mac.
 */
claude: boolean,
/**
 * Codex is connected on the Mac.
 */
codex: boolean,
/**
 * What she asks of it.
 */
ask: SecondReadingAsk, } | { "type": "draftState",
/**
 * The work.
 */
workId: string,
/**
 * The part.
 */
branchId: string, } | { "type": "discussTree",
/**
 * The phone's id for this request.
 */
id: string,
/**
 * The conversation, as the phone keeps it.
 */
draft: TreeDraft,
/**
 * What she says.
 */
question: string, } | { "type": "polish",
/**
 * The phone's id for this request.
 */
id: string,
/**
 * What she chose, or none to read it.
 */
polish: boolean | null, } | { "type": "attribute",
/**
 * The phone's id for this request.
 */
id: string,
/**
 * The work.
 */
workId: string,
/**
 * The canon document.
 */
document: string, } | { "type": "attribution",
/**
 * The work.
 */
workId: string,
/**
 * The canon document.
 */
document: string,
/**
 * The last version the phone has.
 */
seen: number, } | { "type": "decideLine",
/**
 * The work.
 */
workId: string,
/**
 * The canon document.
 */
document: string,
/**
 * The line's anchor.
 */
line: string,
/**
 * What she decided, with the exact names she confirms.
 */
action: LineChoice, } | { "type": "recordTree",
/**
 * The phone's id for this request.
 */
id: string,
/**
 * What she decided.
 */
record: TreeRecord, } | { "type": "record",
/**
 * The phone's id for this request.
 */
id: string,
/**
 * What she did.
 */
record: PhoneRecord, } | { "type": "models",
/**
 * The phone's id for this request.
 */
id: string,
/**
 * What she chose, or none to read them.
 */
choice: ModelChoice | null, } | { "type": "spelling",
/**
 * The phone's id for this request.
 */
id: string,
/**
 * What she changed, oldest first.
 */
edits: SpellingEdit[], } | { "type": "close",
/**
 * The phone's id for this request; empty for a step that only reads.
 */
id: string,
/**
 * The work.
 */
workId: string,
/**
 * The part that closes.
 */
branchId: string,
/**
 * What she asks of the close.
 */
step: CloseStep, };

export type AiReply = { "type": "started",
/**
 * The conversation the run writes in (`draft` for a draft).
 */
conversationId: string,
/**
 * The Mac had this request already and started nothing new.
 */
repeated: boolean, } | { "type": "progress",
/**
 * Grows with each change.
 */
version: number,
/**
 * The `Conversation`.
 */
conversation: Conversation,
/**
 * The run ended.
 */
done: boolean, } | { "type": "conversations",
/**
 * The conversations.
 */
items: Conversation[], } | { "type": "conversation",
/**
 * The conversation.
 */
conversation: Conversation, } | { "type": "stopped" } | { "type": "secondReading",
/**
 * «Segunda lectura antes de aprobar» is on.
 */
enabled: boolean,
/**
 * The `SecondReadingState` of the part; null when only the setting was asked.
 */
offer: SecondReadingState | null,
/**
 * The `SecondReadingRun`, or null when this Mac made none since it opened.
 */
run: SecondReadingRun | null, } | { "type": "draft",
/**
 * The state.
 */
state: DraftState, } | { "type": "reading",
/**
 * The Mac is reading the part now.
 */
running: boolean,
/**
 * The ids of the readings asked for, in order; empty when this Mac was not asked since it opened.
 */
asked: string[],
/**
 * The latest `ReviewProgress` of each reading that has started.
 */
progress: ReviewProgress[],
/**
 * The `LastReading` of the whole part, or null when it never was read.
 */
last: LastReading | null,
/**
 * The models that draft and chat: a reading by one of them is read by who writes.
 */
writers: Model[], } | { "type": "tree",
/**
 * The reply.
 */
reply: TreeReply, } | { "type": "polish",
/**
 * Whether it is on.
 */
polish: boolean,
/**
 * The `VoicePending[]` the closes left undecided: they wait in the Mac's hidden files, which no sync carries, so the
 * answer brings them.
 */
pending: VoicePending[], } | { "type": "attribution",
/**
 * Grows when a run starts or ends.
 */
version: number,
/**
 * An attribution of the document runs now.
 */
running: boolean,
/**
 * How the last one ended (`ReviewStage`), when one ended since the Mac opened.
 */
stage: ReviewStage | null,
/**
 * The `CanonDocumentView`.
 */
view: CanonDocumentView, } | { "type": "recorded",
/**
 * The Mac had them already and wrote nothing.
 */
repeated: boolean, } | { "type": "models",
/**
 * The routes.
 */
routes: TaskRoute[],
/**
 * The `ModelCatalogue` of this Mac; null from a Mac from before.
 */
catalogue: ModelCatalogue | null, } | { "type": "spelling",
/**
 * The settings.
 */
settings: SpellingSettings, } | { "type": "close",
/**
 * The Mac's team is preparing it.
 */
running: boolean,
/**
 * How the last preparation a phone asked for ended (`ReviewStage`), when one ended since the Mac opened.
 */
stage: ReviewStage | null,
/**
 * The `CycleClose`.
 */
close: CycleClose, } | { "type": "refused",
/**
 * The reason, a word.
 */
reason: string,
/**
 * What the engine said, for a log and never for the author's eyes.
 */
detail: string, };

export type QueuedKind = "chat" | "draft" | "tree" | "polish" | "canon" | "models" | "spelling";

export interface Queued {
/**
 * The request's own id, which the Mac knows it by.
 */
id: string,
/**
 * When she asked, as the engine's clock says.
 */
at: string,
/**
 * The work.
 */
workId: string,
/**
 * The part she was in.
 */
branchId: string,
/**
 * What it is.
 */
kind: QueuedKind,
/**
 * What she wrote, cut to a line for the queue to show.
 */
text: string,
/**
 * Whether the Mac still waits to be asked (`waiting`) or answered that it does not do it (`refused`).
 */
state: 'waiting' | 'refused',
/**
 * Why the Mac did not do it, when it said.
 */
reason: string | null,
/**
 * The request, as the Mac will be sent it.
 */
call: AiCall, }

export interface FlushedOne {
/**
 * The request's id.
 */
id: string,
/**
 * The conversation the Mac started it in (`draft` for a draft).
 */
conversationId: string,
/**
 * The work.
 */
workId: string,
/**
 * The part.
 */
branchId: string, }

export interface Flushed {
/**
 * The requests the Mac took, with what each started.
 */
sent: FlushedOne[],
/**
 * How many still wait.
 */
waiting: number,
/**
 * The Mac was busy and the rest wait for a later time.
 */
busy: boolean, }

export type BringInCall = { "type": "offers" } | { "type": "view",
/**
 * The folder.
 */
folder: string, } | { "type": "propose",
/**
 * The phone's id for this request.
 */
id: string,
/**
 * The folder.
 */
folder: string, } | { "type": "group",
/**
 * The folder.
 */
folder: string,
/**
 * The group.
 */
kind: GroupKind,
/**
 * What she decided.
 */
decision: GroupDecision, } | { "type": "file",
/**
 * The folder.
 */
folder: string,
/**
 * The file, relative to the folder.
 */
path: string,
/**
 * What she decided.
 */
decision: FileDecision | null, } | { "type": "conflict",
/**
 * The folder.
 */
folder: string,
/**
 * The file, relative to the folder.
 */
path: string,
/**
 * What she chose.
 */
choice: ConflictChoice | null, } | { "type": "conflictTexts",
/**
 * The folder.
 */
folder: string,
/**
 * The file, relative to the folder.
 */
path: string, } | { "type": "correct",
/**
 * The folder.
 */
folder: string,
/**
 * The item.
 */
id: string,
/**
 * Its name.
 */
name: string,
/**
 * The label of a relationship.
 */
label: string | null, } | { "type": "kind",
/**
 * The folder.
 */
folder: string,
/**
 * The item.
 */
id: string,
/**
 * What it becomes.
 */
kind: BibleKind, } | { "type": "published",
/**
 * The folder.
 */
folder: string,
/**
 * The branch.
 */
id: string,
/**
 * The day, `AAAA-MM-DD`.
 */
day: string | null, } | { "type": "title",
/**
 * The folder.
 */
folder: string,
/**
 * The title.
 */
title: string, } | { "type": "apply",
/**
 * The folder.
 */
folder: string, } | { "type": "undo",
/**
 * The folder.
 */
folder: string, };

export interface Asking {
/**
 * The AI is reading the folder now.
 */
running: boolean,
/**
 * How the last run ended, as the desktop's `ReviewStage` words it (`done`, `missing`, `signedOut`…), when one did.
 */
ended: string | null, }

export type BringInReply = { "type": "offers",
/**
 * The offers.
 */
offers: MigrationOffer[], } | { "type": "view",
/**
 * The `Migration`.
 */
migration: Migration,
/**
 * How the request for its proposal stands.
 */
asking: Asking, } | { "type": "started",
/**
 * Nothing new was started.
 */
repeated: boolean, } | { "type": "texts",
/**
 * The two texts.
 */
texts: ConflictTexts, } | { "type": "applied",
/**
 * Why it could not go on, as the desktop words it.
 */
problem: MigrationProblem | null, } | { "type": "undone",
/**
 * The files that stayed.
 */
kept: string[], } | { "type": "refused",
/**
 * The reason, a word.
 */
reason: string,
/**
 * What the engine said, for a log and never for the author's eyes.
 */
detail: string, };

export type SearchArea = "branches" | "roots" | "tree" | "notebook" | "material" | "conversations";

export interface SearchCounts { total: number, branches: number, roots: number, tree: number, notebook: number, material: number, conversations: number, }

export interface SearchReport { counts: SearchCounts,
/**
 * The places that have results, in the order they are shown.
 */
areas: SearchAreaResults[],
/**
 * When a phrase of several words is nowhere: the words of it worth looking for alone, with how many
 * results each has, leaving out those with none.
 */
words: SearchWordCount[],
/**
 * What could not be looked at. Everything else was.
 */
unread: SearchUnread[], }

export interface SearchAreaResults { area: SearchArea, count: number,
/**
 * With more than fifty results in the parts or the roots, they fold: the parts by the branch of the top
 * level, the roots by their type. `results` is empty then, and each group's come by `search_page`.
 */
groups: SearchGroup[],
/**
 * The first fifty, in order.
 */
results: SearchResult[], }

export interface SearchGroup {
/**
 * The branch's id, or the root type's.
 */
id: string,
/**
 * The branch's label («1 · La marea»), or the type's plural as the kit says it.
 */
label: string,
/**
 * The branch's title without its number, when it has one.
 */
title: string | null, count: number, }

export interface SearchPage { total: number, results: SearchResult[], }

export interface SearchResult {
/**
 * Its place among all the results of the search, from 0.
 */
ordinal: number, place: SearchPlace,
/**
 * Where in that place the sentence is.
 */
at: SearchSpot,
/**
 * In a document, the bold words or the heading the sentence stands under.
 */
section: string | null,
/**
 * The sentence as it is shown, with no Markdown.
 */
text: string,
/**
 * Where each match stands in `text`, in UTF-16 code units.
 */
matches: SearchRange[],
/**
 * The sentence before it in the same file.
 */
before: SearchContext | null,
/**
 * The sentence after it.
 */
after: SearchContext | null, }

export interface SearchRange { start: number, end: number, }

export interface SearchContext { text: string, at: SearchSpot, }

export type SearchPlace = { "area": "branches", branchId: string,
/**
 * The branch's own label, «Parte (III)».
 */
label: string,
/**
 * How a sentence names it, «8 (III)».
 */
short: string,
/**
 * The label of the branch it sits in.
 */
parentLabel: string | null,
/**
 * The branch of the top level it belongs to, itself when it is one.
 */
groupId: string, groupLabel: string,
/**
 * That branch's title without its number.
 */
groupTitle: string | null, status: NodeStatus | null, } | { "area": "roots", rootId: string, name: string, typeId: string,
/**
 * The type's singular, as the kit says it.
 */
typeLabel: string,
/**
 * The status its header gives, as written.
 */
status: string | null, } | { "area": "tree", documentId: string, document: DocumentKind,
/**
 * What the work calls it, when it names it (the outline).
 */
name: string | null, } | { "area": "notebook", entryId: string,
/**
 * `decision`, `revision`, `note` or one the kit adds.
 */
entryKind: string,
/**
 * The kit's name for that kind, when it gives one.
 */
kindLabel: string | null, title: string, date: string | null, state: string | null, retired: boolean,
/**
 * Whether the roots' own view keeps it (who knows what), and not a section of the notebook.
 */
inRoots: boolean, } | { "area": "material",
/**
 * The document's id, as the command that reads it takes it.
 */
documentId: string, title: string,
/**
 * `interview`, `transcript`, `document`, `web` or `image`; none for a transcript of the canon.
 */
thing: string | null, } | { "area": "conversations", conversationId: string, title: string, updatedAt: string, };

export type SearchSpeaker = { "kind": "author" } | { "kind": "assistant", model: string | null, };

export type SearchSpot = { "kind": "name" } | { "kind": "alias" } | { "kind": "title" } | { "kind": "field", key: string, label: string | null, } | { "kind": "block",
/**
 * The id the block has when the file is opened.
 */
id: string,
/**
 * Its position among the file's blocks, from 0.
 */
index: number,
/**
 * Where the sentence starts in the block's shown text (a list's or table's lines joined by a line
 * break), in UTF-16 code units: a match is at `offset` plus its range.
 */
offset: number, } | { "kind": "line",
/**
 * The anchor of the line to open it at; for a heading, the first line under it.
 */
lineId: string | null, speaker: string | null, time: string | null,
/**
 * The page of a PDF it is in.
 */
page: number | null, } | { "kind": "message", turnId: string, speaker: SearchSpeaker,
/**
 * Where the sentence starts in the message's shown text, as in a block.
 */
offset: number, };

export interface SearchWordCount {
/**
 * The word as it was asked, in lower case.
 */
word: string, count: number, }

export interface SearchUnread { area: SearchArea, id: string,
/**
 * For a part, its short label; for a root or an entry, its name; else the file's.
 */
label: string,
/**
 * For a part, the label of the branch it sits in.
 */
parentLabel: string | null, }

export type SearchRecheck = { "state": "same", result: SearchResult, } | { "state": "changed", result: SearchResult, } | { "state": "noLongerSays" } | { "state": "gone" } | { "state": "unread" };

export type ViewKind = "chronology" | "discoveries" | "material" | "calendar";

export interface ViewNews { view: ViewKind,
/**
 * What has the date that brought Cronología.
 */
dated: string | null, }

export interface WorkViews {
/**
 * The views that have something to show, in their order.
 */
shown: ViewKind[],
/**
 * What the work calls its material.
 */
materialName: string,
/**
 * How much it keeps, in the work's words: «8 episodios», or the number alone.
 */
materialCount: string | null,
/**
 * How many roots have a date of their own, and how many say who knows them.
 */
datedRoots: number, knowingRoots: number,
/**
 * Whether the line stands open.
 */
open: boolean,
/**
 * Whether Descubrimientos was last looked at as «Recorrido».
 */
route: boolean,
/**
 * The view to tell her about, when one has just appeared for the first time.
 */
news: ViewNews | null, }

export type MigrationStage = "ready" | "proposal" | "applying" | "interrupted" | "done";

export interface MigrationOffer {
/**
 * The folder's name inside the space.
 */
folder: string,
/**
 * The title the work will have.
 */
title: string,
/**
 * Where it stands.
 */
stage: MigrationStage,
/**
 * How many files were converted, when it was cut off.
 */
done: number,
/**
 * How many files there are to convert.
 */
total: number,
/**
 * When the conversion started.
 */
at: string | null, }

export type PlanHow = "noAi" | "aiSplits" | "aiExtracts" | "byHand";

export type PlanKind = "character" | "relationships" | "secrets" | "branches" | "document" | "skill" | "archived" | "place" | "object" | "reference" | "cast" | "seed" | "outline" | "state" | "voice" | "practice" | "preferences" | "graph" | "guide" | "decisions";

export interface PlanRow {
/**
 * The file or folder as it is today, relative to the folder.
 */
from: string,
/**
 * What it becomes.
 */
to: string,
/**
 * What kind of thing that is.
 */
kind: PlanKind,
/**
 * How it is made.
 */
how: PlanHow,
/**
 * What it is called in the kit's words, such as "Raíz · Personaje".
 */
detail: string, }

export interface Inventory {
/**
 * Files of the bible.
 */
bible: number,
/**
 * Files of the manuscript.
 */
manuscript: number,
/**
 * The tone and the skills.
 */
toneAndSkills: number,
/**
 * Files nothing recognizes, relative to the folder.
 */
unrecognized: string[], }

export type GroupKind = "characters" | "relationships" | "secrets" | "branches" | "bible" | "graph" | "documents";

export type BibleKind = "character" | "cast" | "place" | "object" | "relationship" | "secret" | "reference" | "seed" | "outline" | "archive";

export type GroupDecision = "pending" | "accepted" | "discarded";

export type ItemFieldKind = "between" | "label" | "knownBy" | "fromBible" | "level" | "published" | "status" | "source" | "note";

export interface ItemField {
/**
 * What it says.
 */
kind: ItemFieldKind,
/**
 * Its text.
 */
value: string, }

export interface PlaceLevel {
/**
 * What the kit calls the level, as a noun.
 */
noun: string,
/**
 * Its number as the kit writes it.
 */
number: string,
/**
 * The grammatical gender of the noun.
 */
gender: Gender, }

export interface DraftFrom {
/**
 * The part, relative to the folder.
 */
path: string,
/**
 * Where it is in the tree, from the chapter in.
 */
place: PlaceLevel[], }

export interface MigrationItem {
/**
 * Identifies it for a correction.
 */
id: string,
/**
 * Its name.
 */
name: string,
/**
 * Whether it stays a draft.
 */
draft: boolean,
/**
 * What the proposal says of it.
 */
fields: ItemField[],
/**
 * The fact the bible marks as a draft, and the part it comes from.
 */
draftFrom: DraftFrom | null,
/**
 * What it becomes, when the author chooses it.
 */
kind: BibleKind | null,
/**
 * What the author can choose it to be.
 */
kinds: BibleKind[],
/**
 * Whether it is a section of the file above it.
 */
section: boolean,
/**
 * Whether the day it was published can be set.
 */
dated: boolean,
/**
 * The day it was published, when it was.
 */
published: string | null, }

export interface MigrationGroup {
/**
 * Which group.
 */
kind: GroupKind,
/**
 * What the kit calls it, in the plural.
 */
label: string,
/**
 * The bible file it was extracted from, when the AI made it.
 */
source: string | null,
/**
 * Whether the AI made it.
 */
byAi: boolean,
/**
 * What the author decided.
 */
decision: GroupDecision,
/**
 * What it proposes.
 */
items: MigrationItem[], }

export type MigrationProblem = "noVersions" | "conflict" | "failed";

export type HandReason = "archived" | "left";

export interface HandFile {
/**
 * The file, relative to the folder.
 */
path: string,
/**
 * Why.
 */
reason: HandReason, }

export type FileDecision = "archive" | "skip" | "canon";

export interface UnreadableFile {
/**
 * The file, relative to the folder.
 */
path: string,
/**
 * Whether it is a transcript (an HTML page or a text) that can be made canon.
 */
transcript: boolean,
/**
 * What the author decided, once they did.
 */
decision: FileDecision | null, }

export type ConflictChoice = "keep" | "useBible";

export type ConflictKind = "root" | "branch" | "document";

export interface MigrationConflict {
/**
 * The file, relative to the folder.
 */
path: string,
/**
 * What it is called: the title it has.
 */
name: string,
/**
 * What it is.
 */
kind: ConflictKind,
/**
 * What the author decided, once they did.
 */
choice: ConflictChoice | null, }

export interface ConflictTexts {
/**
 * What the file in the tree says.
 */
current: string,
/**
 * What the conversion would make of it.
 */
incoming: string, }

export interface MigrationReport {
/**
 * Roots made.
 */
roots: number,
/**
 * Branches made.
 */
branches: number,
/**
 * Facts left as drafts.
 */
drafts: number,
/**
 * Files that need the author's hand.
 */
byHand: HandFile[],
/**
 * The links she declared to a name that no root answers to, as «Root: name»: none is made up.
 */
unresolvedLinks: string[], }

export interface Migration {
/**
 * The folder's name inside the space.
 */
folder: string,
/**
 * The title the work will have.
 */
title: string,
/**
 * Whether the author chose the title: otherwise it is read from the folder.
 */
titled: boolean,
/**
 * The folder as the author knows it, with the space's name before it.
 */
location: string,
/**
 * Where it stands.
 */
stage: MigrationStage,
/**
 * What the folder holds.
 */
inventory: Inventory,
/**
 * What becomes what.
 */
plan: PlanRow[],
/**
 * The proposal, once the AI made it.
 */
groups: MigrationGroup[],
/**
 * The files that cannot be read, which wait for the author to say what happens to them.
 */
unreadable: UnreadableFile[],
/**
 * The files that are already in the tree and that the conversion would make otherwise.
 */
conflicts: MigrationConflict[],
/**
 * Files converted.
 */
done: number,
/**
 * Files to convert.
 */
total: number,
/**
 * What is being converted now.
 */
current: string | null,
/**
 * Whether the version from before was saved.
 */
versionSaved: boolean,
/**
 * When the conversion started.
 */
at: string | null,
/**
 * Why it could not go on.
 */
problem: MigrationProblem | null,
/**
 * What was done, when it ended.
 */
report: MigrationReport | null, }

export type WorkHow = "novel" | "folder" | "file";

export type KitBy = "label" | "words" | "chosen" | "asked";

export type NameSource = "chosen" | "existing" | "label" | "folder";

export interface KitOption { id: string, name: string, }

export interface SpaceName { value: string, source: NameSource, }

export interface PlannedWork {
/**
 * The folder or file it is made of, relative to the space.
 */
source: string,
/**
 * The folder it will be in the space.
 */
id: string, how: WorkHow,
/**
 * The id of its kit and the name of it, as the author reads it.
 */
kit: string, kitName: string, kitBy: KitBy,
/**
 * What it will be called.
 */
title: string,
/**
 * How many files it holds.
 */
files: number,
/**
 * Whether it is brought in: a file nobody labelled is not, until the author asks.
 */
included: boolean,
/**
 * Where it stands once the plan was applied.
 */
stage: MigrationStage | null, }

export interface Duplicate { first: string, second: string,
/**
 * Whether their text is the same, front matter aside.
 */
same: boolean,
/**
 * What the author decided: the path left out, or `both`. Nothing until she decides, unless the
 * text is the same and one of them is loose in the folder of works.
 */
decision: string | null, }

export interface SpacePlan { name: SpaceName, works: PlannedWork[], kits: KitOption[], duplicates: Duplicate[],
/**
 * What is left alone, whatever happens: `marca/`, `redes/`, `output/`, `AGENTS.md`.
 */
untouched: string[],
/**
 * The author's guides of the craft the chat can read where they are.
 */
guides: string[],
/**
 * Whether everything the author has to say is said.
 */
ready: boolean,
/**
 * Whether the plan was applied already.
 */
applied: boolean, }

export type ZeedField = "premise" | "centralProblem" | "intention";

export interface PlannedDelivery {
/**
 * The branch it belongs to.
 */
branchId: string,
/**
 * The branch's label with its chapter, such as «Capítulo 5 · Parte (II)».
 */
label: string,
/**
 * The day, as `YYYY-MM-DD`.
 */
date: string,
/**
 * The state the part is in: still a draft, approved or scheduled.
 */
status: BranchStatus,
/**
 * The gender of the part's noun, which its state agrees with.
 */
gender: Gender, }

export type VersionsState = "kept" | "ask" | "declined";

export type PublicationChange = { "kind": "draft" } | { "kind": "approved" } | { "kind": "scheduled",
/**
 * The day, as `YYYY-MM-DD`.
 */
day: string, };

export interface StateReceipt {
/**
 * A token for the bytes now on disk.
 */
revision: string,
/**
 * The state the file records now.
 */
status: BranchStatus,
/**
 * The day it is planned to be delivered, when it has one.
 */
planned: string | null,
/**
 * Whether its text is locked now.
 */
locked: boolean, }

export interface UnlockReceipt {
/**
 * Whether the unlock was written to the decision log: it is never granted otherwise.
 */
recorded: boolean, }

export interface CalendarEntry {
/**
 * The part's identifier.
 */
branchId: string,
/**
 * Its label with its chapter, such as «Capítulo 5 · Parte (II)».
 */
label: string,
/**
 * The same place on one short line, as a day of the month shows it: «5 · Edith (II)», «Víspera · Kelly».
 */
short: string,
/**
 * Its state: approved, scheduled or published.
 */
status: BranchStatus,
/**
 * The day it is delivered, planned for or was published, as `YYYY-MM-DD`; an approved part
 * without a day has none.
 */
date: string | null, }

export interface Calendar {
/**
 * The parts, dated ones first by day and then the approved parts that have none.
 */
entries: CalendarEntry[], }

export type OutputFormat = "html" | "pdf";

export interface OutputsReceipt {
/**
 * The folder they were written to; none when the author has not chosen one yet and nothing
 * was written.
 */
folder: string | null,
/**
 * The names of the files written, the HTML first.
 */
files: string[],
/**
 * The ones that could not be written: the other stays saved.
 */
failed: OutputFormat[],
/**
 * Whether the decision log holds the entry for them.
 */
recorded: boolean,
/**
 * The pictures the text shows that the files could not take.
 */
picturesLeft: number, }

export type EdgeOriginKind = "relationship" | "labelled" | "text" | "field" | "suggestion";

export interface EdgeOrigin {
/**
 * What kind of reason.
 */
kind: EdgeOriginKind,
/**
 * The root that holds it: the relationship, the root that starts the link, the root whose text
 * holds it, or the root the suggestion starts from.
 */
rootId: string,
/**
 * Its name.
 */
rootName: string,
/**
 * The words on it, when it has some.
 */
label: string | null,
/**
 * The root at the other end, for the links that start at `root_id`.
 */
to: string | null, }

export interface EdgeEnd {
/**
 * The root.
 */
id: string,
/**
 * Its name.
 */
name: string,
/**
 * Its type.
 */
typeId: string,
/**
 * Whether it is a character, so that a relationship can join it.
 */
person: boolean, }

export interface MapEdgeDetail {
/**
 * One end.
 */
first: EdgeEnd,
/**
 * The other.
 */
second: EdgeEnd,
/**
 * Every reason the line is drawn, in a fixed order.
 */
origins: EdgeOrigin[],
/**
 * How many scenes the two share, when it is known: for a character, being present; for any other
 * root, being named in it.
 */
scenes: number | null, }

export interface KnowledgeFact { rootId: string, name: string, typeId: string,
/**
 * Whether it is known only through a branch that is not published.
 */
draft: boolean, }

export interface RootKnowledge { groupId: string, label: string, parentLabel: string | null,
/**
 * Whether the root is itself what others know, so that the lists say who knows it.
 */
declares: boolean, knows: KnowledgeFact[], unaware: KnowledgeFact[],
/**
 * Who only suspects it (or what the root only suspects): not knowing.
 */
suspects: KnowledgeFact[], }

export interface MapGroup { id: string, label: string, trail: string,
/**
 * The label of the branch this scope sits in (its episode), when it sits in one.
 */
parentLabel: string | null,
/**
 * Whether some branch in the scope is not published.
 */
draft: boolean,
/**
 * Whether any root is mentioned in the scope, so that its map would show something.
 */
hasMentions: boolean, }

export type MapKnowledge = "unknown" | "draft" | "known";

export interface MapFact { rootId: string, name: string, typeId: string, state: MapKnowledge,
/**
 * Whether the root only suspects it: `state` then says whether the suspicion is firm or in a draft.
 */
suspects: boolean, }

export interface MapNode { root: RootSummary, facts: MapFact[], mentions: number, groups: number,
/**
 * The parts that name it, in reading order, so that a card can say where it is named as the root's own page does.
 */
branches: string[], }

export type MapEdgeKind = "link" | "relationship" | "draft" | "labelled" | "suggested";

export interface MapEdge { from: string, to: string, kind: MapEdgeKind, label: string | null, typeId: string | null, relationshipId: string | null,
/**
 * For a suggestion, how many scenes the two roots share.
 */
count: number | null, }

export interface MapView { nodes: MapNode[], edges: MapEdge[], types: RootType[], groups: MapGroup[], groupId: string | null, suggestedGroup: string | null, groupLevel: TypeInfo | null,
/**
 * The root that tells the group.
 */
narrator: string | null, }

export type Placement = "words" | "arranged" | "unplaced";

export type TimeScale = "days" | "months" | "years" | "centuries";

export interface ScaleMarks { days: string | null, months: string | null, years: string | null, centuries: string | null, }

export type ThreadState = "open" | "closed" | "abandoned";

export interface TimelineEvent { root: RootSummary,
/**
 * The author's own words for when it happens.
 */
when: string | null, placement: Placement,
/**
 * The sortable position in the story, when it has one.
 */
order: number | null,
/**
 * The parts that tell it, as positions in the timeline's parts, in the order they are told.
 */
toldIn: number[],
/**
 * The day it happens (`YYYY-MM-DD`) when its own words say one, or else the day the episode that tells it begins.
 */
day: string | null,
/**
 * Its words say it only roughly («hacia»), so it is drawn with soft edges.
 */
soft: boolean,
/**
 * How its date reads at each scale of the axis.
 */
marks: ScaleMarks | null, }

export interface TimelinePart { id: string, label: string, trail: string,
/**
 * The episode, in the timeline's episodes, whose «Cuándo.» dates it.
 */
episode: number | null,
/**
 * The label of the chapter (or whatever level the maps group by) the part sits in.
 */
groupLabel: string | null,
/**
 * The part is not published.
 */
draft: boolean, }

export interface TimelineThread { root: RootSummary, state: ThreadState,
/**
 * What it opens, in the author's words.
 */
opened: string | null,
/**
 * How it should close, in the author's words.
 */
closes: string | null,
/**
 * The part it is first named in, as a position in the timeline's parts.
 */
start: number | null,
/**
 * The part it closes in, or the last part that names it; open threads have none.
 */
end: number | null,
/**
 * It was planted before the first part shown.
 */
startsBefore: boolean,
/**
 * It goes on past the last part shown.
 */
continues: boolean,
/**
 * Nothing closes it yet: it runs to the end of the telling.
 */
openEnded: boolean,
/**
 * It is open, named in one stretch of the work and never again after it.
 */
waiting: boolean,
/**
 * The label of the part where it was planted.
 */
plantedIn: string | null,
/**
 * For an open thread, how many chapters (or whatever the maps group by) the telling has gone on since it was
 * last named; none while it is named in the last one.
 */
away: number | null, }

export interface TimelineEpisode { label: string,
/**
 * The first day it says, `YYYY-MM-DD`.
 */
from: string,
/**
 * The last day it says, when it says two.
 */
to: string | null, }

export interface Timeline {
/**
 * Events in story order; those nothing places come last.
 */
events: TimelineEvent[],
/**
 * The parts, in the order they are told.
 */
parts: TimelinePart[],
/**
 * The stretches of the story the episodes' «Cuándo.» lines date, in the order they are told.
 */
episodes: TimelineEpisode[], threads: TimelineThread[],
/**
 * The scenes of the parts shown, in the order they are told, each under its part.
 */
scenes: TimelineScene[], groups: MapGroup[], groupId: string | null, suggestedGroup: string | null, groupLevel: TypeInfo | null,
/**
 * Whether the work's kit tells time at all.
 */
supported: boolean,
/**
 * The scale the dates ask for; none while nothing is dated.
 */
scale: TimeScale | null, }

export interface SceneField {
/**
 * The key.
 */
key: string,
/**
 * The value.
 */
value: string, }

export interface SceneInfo {
/**
 * Its place in the part, from 0.
 */
index: number,
/**
 * Its identity, written in the file; none until something refers to the scene.
 */
id: string | null,
/**
 * The identifier of the block that is the break opening it, in the editor; none for the first.
 */
breakBlock: string | null,
/**
 * The identifier of the block that is its marker when the marker has a block of its own (the
 * first scene's), in the editor.
 */
markerBlock: string | null,
/**
 * The identifier of its first block of prose, in the editor.
 */
firstBlock: string | null,
/**
 * The identifier of its last block of prose, in the editor.
 */
lastBlock: string | null,
/**
 * When it happens in the story, in the author's words.
 */
when: string | null,
/**
 * Where it happens.
 */
place: string | null,
/**
 * Who is present.
 */
present: string[],
/**
 * What kind of scene it is: an id of the kit's kinds, or the author's word.
 */
kind: string | null,
/**
 * What else the marker says.
 */
extra: SceneField[],
/**
 * Its first words.
 */
excerpt: string, }

export interface SceneKind {
/**
 * What the marker stores.
 */
id: string,
/**
 * What the author reads.
 */
label: string, }

export interface PartScenes {
/**
 * The part's branch identifier.
 */
branchId: string,
/**
 * The scenes, in order.
 */
scenes: SceneInfo[], }

export interface SceneList {
/**
 * The kinds of scene the kit offers.
 */
kinds: SceneKind[],
/**
 * The parts, in tree order.
 */
parts: PartScenes[], }

export interface SceneData {
/**
 * When it happens in the story.
 */
when: string | null,
/**
 * Where it happens.
 */
place: string | null,
/**
 * Who is present.
 */
present: string[],
/**
 * What kind of scene it is.
 */
kind: string | null, }

export type SceneAction = { "kind": "ensure" } | { "kind": "splitAfter",
/**
 * The block of the editor the new scene starts after.
 */
block: string, } | { "kind": "join",
/**
 * The scene's place in the part, from 0.
 */
scene: number, } | { "kind": "set",
/**
 * The scene's place in the part, from 0.
 */
scene: number,
/**
 * What the author says.
 */
data: SceneData, };

export interface SceneReceipt {
/**
 * A token for the bytes now on disk.
 */
revision: string,
/**
 * The id of the scene the change started, when it started one.
 */
started: string | null, }

export interface CanonDocument {
/**
 * Its file name inside `canon/`.
 */
id: string,
/**
 * Its title.
 */
title: string,
/**
 * Where it came from, relative to the work.
 */
source: string | null,
/**
 * How many lines it holds.
 */
lines: number,
/**
 * How many of them say who speaks.
 */
attributed: number,
/**
 * How many scenes and episodes it has.
 */
scenes: number,
/**
 * How many attributions the AI proposed that the author has not decided.
 */
proposed: number,
/**
 * What it is, for a thing of the material: «interview», «transcript», «document», «web», «image».
 */
kind: string | null,
/**
 * The day it was added.
 */
added: string | null,
/**
 * The file name or link it came from.
 */
origin: string | null,
/**
 * Its picture or file, inside the work.
 */
media: string | null,
/**
 * The pictures of an image or a set of them, each a file of the work.
 */
pictures: string[],
/**
 * How many minutes it lasts.
 */
minutes: number | null,
/**
 * How many pages it has.
 */
pages: number | null,
/**
 * The lines the author underlined.
 */
underlined: string[], }

export interface CanonSceneView {
/**
 * Its anchor.
 */
id: string,
/**
 * Its title.
 */
title: string,
/**
 * 2 for an episode, 3 for a scene.
 */
level: number,
/**
 * The position of its episode, for a scene.
 */
episode: number | null, }

export interface CanonProposal {
/**
 * Who speaks.
 */
speaker: string | null,
/**
 * To whom.
 */
addressee: string | null,
/**
 * Why, in the words of the AI.
 */
reason: string, }

export interface CanonLineView {
/**
 * Its anchor.
 */
id: string,
/**
 * The position of the scene it is in.
 */
scene: number | null,
/**
 * Who speaks.
 */
speaker: string | null,
/**
 * To whom.
 */
addressee: string | null,
/**
 * What is said.
 */
text: string,
/**
 * When it is said.
 */
time: string | null,
/**
 * What the AI proposes, when the author has not decided.
 */
proposal: CanonProposal | null, }

export interface CanonDocumentView {
/**
 * The document.
 */
document: CanonDocument,
/**
 * Its scenes and episodes, in order.
 */
scenes: CanonSceneView[],
/**
 * Its lines, in order.
 */
lines: CanonLineView[], }

export interface CanonSearchQuery {
/**
 * Who speaks, by name or alias.
 */
speaker: string,
/**
 * To whom.
 */
addressee: string,
/**
 * Words the line holds.
 */
words: string,
/**
 * A scene or an episode, by title or anchor.
 */
scene: string,
/**
 * One document, or all of them.
 */
document: string | null, }

export interface CanonHit {
/**
 * The document's file name.
 */
document: string,
/**
 * The document's title.
 */
documentTitle: string,
/**
 * The line.
 */
line: CanonLineView,
/**
 * The title of the episode it is in.
 */
episode: string | null,
/**
 * The title of the scene it is in.
 */
scene: string | null, }

export interface CanonSearch {
/**
 * The lines, capped, in the order of the documents.
 */
hits: CanonHit[],
/**
 * How many lines answered.
 */
total: number, }

export interface MaterialPreview {
/**
 * «interview», «transcript», «document», «web» or «image».
 */
kind: string,
/**
 * How long it lasts, when its lines say when.
 */
minutes: number | null,
/**
 * How many people speak in it.
 */
speakers: number, }

export interface MaterialUse {
/**
 * The file that uses it, inside the work.
 */
id: string,
/**
 * Whether it is a root.
 */
root: boolean,
/**
 * What it is called.
 */
title: string,
/**
 * How many quotes of it that file holds.
 */
quotes: number,
/**
 * How many of its data name it as their source.
 */
facts: number, }

export type StoryWarningKind = "outOfOrder" | "cueContradicts" | "outsideSpan" | "restrictedAlias" | "unknownFact";

export interface SceneRef {
/**
 * The part's branch identifier.
 */
branchId: string,
/**
 * The part's label.
 */
partLabel: string,
/**
 * The scene's place in the part, from 0.
 */
scene: number,
/**
 * What the author wrote for when it happens.
 */
when: string | null,
/**
 * Where it happens.
 */
place: string | null, }

export interface StoryWarning { kind: StoryWarningKind,
/**
 * Where it is: the part and the scene.
 */
at: SceneRef,
/**
 * The scene's id, when it has one.
 */
sceneId: string | null,
/**
 * The words that show it, as the author wrote them.
 */
quote: string,
/**
 * The scene it is compared with (time), or where the one who speaks learns it (the ledger).
 */
other: SceneRef | null,
/**
 * The phrase that opens the scene to say it comes after (time).
 */
cue: string | null,
/**
 * How many days the episode covers, and the first and last of them when they are dates.
 */
spanDays: number | null, spanFrom: string | null, spanTo: string | null,
/**
 * The root the line is about: the owner of the nickname, or the fact.
 */
rootId: string | null, rootName: string | null,
/**
 * Who says it.
 */
speakerId: string | null, speakerName: string | null,
/**
 * The nickname, or the name the line gives the fact.
 */
word: string | null, }

export interface TimelineScene {
/**
 * The part's position among the timeline's parts.
 */
part: number,
/**
 * The scene's place in the part, from 0.
 */
index: number, id: string | null, when: string | null, place: string | null, present: string[], kind: string | null,
/**
 * The words say a time the engine could place.
 */
placed: boolean,
/**
 * The scene is in a warning about the time.
 */
warned: boolean,
/**
 * Its first words.
 */
excerpt: string, }

export interface SceneSuggestions {
/**
 * Places the scene names, the most named first.
 */
places: string[],
/**
 * Who the scene names, the most named first.
 */
present: string[], }

export interface DatePart { year: number | null, beforeEra: boolean, month: number | null, day: number | null, }

export type Understanding = { "kind": "date", from: DatePart, to: DatePart, approximate: boolean,
/**
 * How a year before the era is written, «a. C.».
 */
era: string,
/**
 * A whole stretch of time was named, a century, rather than a date in it.
 */
epoch: boolean, } | { "kind": "story" } | { "kind": "text" };

export interface RootMoments {
/**
 * The roots that hold a moment, each with those properties.
 */
roots: MomentRoot[],
/**
 * What the words of each moment are understood to say, by the words.
 */
understood: Record<string, Understanding>, }

export interface MomentRoot { id: string, properties: PropertyView[], }

export interface FirstMention { rootId: string, branchId: string,
/**
 * The position of its paragraph in the branch.
 */
paragraph: number, }

export type CellState = "absent" | "unseen" | "quiet" | "moved";

export interface MoveView {
/**
 * The arc's root id, when the move names an arc the work has.
 */
arcId: string | null,
/**
 * The arc, by the name the author wrote.
 */
arc: string | null,
/**
 * What it moves.
 */
text: string, }

export interface FunctionCell { state: CellState, moves: MoveView[], }

export interface CharacterFunction { id: string, name: string,
/**
 * One cell for each part, in the order the parts are told.
 */
cells: FunctionCell[], }

export interface ArcFunction { id: string, name: string,
/**
 * The outline, a plan or the arc itself says it was announced.
 */
announced: boolean,
/**
 * The author closed it or gave it up, so nothing is owed.
 */
finished: boolean,
/**
 * The parts that advanced it, as positions in the parts.
 */
advancedIn: number[], }

export interface FunctionPart { id: string, label: string, draft: boolean,
/**
 * The author has looked at what the characters move in it.
 */
recorded: boolean, }

export type FunctionWarning = { "kind": "quietCharacter", rootId: string, name: string,
/**
 * The first and the last part of the run, by label.
 */
first: string, last: string,
/**
 * The last part of the run, as a branch.
 */
branchId: string, parts: number,
/**
 * A sentence where the character appears in the first part of the run.
 */
quote: string | null, } | { "kind": "stalledArc", rootId: string, name: string,
/**
 * The part where it last advanced, by label; none when it never has.
 */
since: string | null, parts: number,
/**
 * Where it was announced, in the author's words or the outline's sentence.
 */
quote: string | null,
/**
 * Where: «Escaleta», the arc itself, or a plan.
 */
place: string, };

export interface UnknownMove { part: string, line: string, }

export interface StoryFunctions {
/**
 * Whether the work's kit follows character function at all.
 */
supported: boolean,
/**
 * How many parts in a row a character may appear in and move nothing.
 */
quietAfter: number,
/**
 * How many parts an announced arc may go without advancing.
 */
stalledAfter: number, parts: FunctionPart[], characters: CharacterFunction[], arcs: ArcFunction[], warnings: FunctionWarning[], unknown: UnknownMove[], }

export type SetupKind = "paidWithoutSetup" | "plantedNotPaid";

export interface SetupItem { kind: SetupKind,
/**
 * The thread, object or promise.
 */
rootId: string, name: string, typeId: string,
/**
 * The part and the scene it stands in.
 */
branchId: string, partLabel: string, sceneIndex: number, sceneId: string | null,
/**
 * Where the scene happens, as the author said.
 */
place: string | null,
/**
 * The sentence where the root is named in that scene.
 */
quote: string, }

export interface StorySetups {
/**
 * Whether the work's kit tracks what the story plants.
 */
supported: boolean, items: SetupItem[], }

export interface AdditionRoot { id: string, name: string, typeId: string, aliases: string[], }

export interface AdditionSaved { rootId: string, name: string,
/**
 * The field or heading that holds them; empty for an alias.
 */
field: string, }

export interface AdditionSource {
/**
 * The document of the work they come from; none for a conversation with no part open.
 */
document: string | null,
/**
 * The words, as they were selected (the caption, for a whole block).
 */
words: string,
/**
 * The block of the open part that is kept whole (an image, a table, a link).
 */
blockId: string | null,
/**
 * Whether the AI proposed them and the author accepts them.
 */
fromAi: boolean,
/**
 * What a source that is no branch is called (a canon document).
 */
title: string | null, }

export interface AdditionOptions { roots: AdditionRoot[],
/**
 * The roots named near the words, nearest first.
 */
near: string[],
/**
 * The roots words were last kept in, the newest first.
 */
recent: string[],
/**
 * What the source is called, «8 (III)».
 */
source: string | null,
/**
 * Whether the source is a part that is not published.
 */
draft: boolean, saved: AdditionSaved | null,
/**
 * How many times the words stand in the work.
 */
occurrences: number, }

export interface AdditionField {
/**
 * The kit's key, or `own:<label>` for one of the author's own fields.
 */
key: string, label: string,
/**
 * What it says today.
 */
value: string | null, }

export interface AdditionTarget { fields: AdditionField[],
/**
 * «Alguien se entera aquí», for a type that keeps who knows it.
 */
learns: string | null,
/**
 * Who can learn it.
 */
knowers: AdditionRoot[],
/**
 * «Escena juntas», for a type that relates two roots.
 */
together: string | null, }

export type AdditionAs = { "kind": "alias" } | { "kind": "field", key: string, } | { "kind": "quote" } | { "kind": "learns", who: string, suspects: boolean, } | { "kind": "together" };

export type Resolution = "replace" | "both" | "since";

export interface AdditionRequest { source: AdditionSource, rootId: string, keep: AdditionAs,
/**
 * The words to save, which the author may have shortened.
 */
text: string, resolution: Resolution | null, }

export interface NewRootRequest { source: AdditionSource, name: string, typeId: string,
/**
 * Whether the selected words are another name of it.
 */
alias: boolean, }

export type AdditionOutcome = { "kind": "added", id: string, rootId: string, name: string, } | { "kind": "saved", rootId: string, name: string, field: string, } | { "kind": "conflict", field: string, existing: string,
/**
 * Where what it says comes from, when its footnote tells.
 */
existingFrom: string | null,
/**
 * The part it can change from, «8 (III)», when the words come from one.
 */
since: string | null, };

export interface PartAddition { id: string, words: string, rootId: string, name: string, field: string, saved: string, }

export interface RootFact {
/**
 * The heading it sits under: a field's name, the quotes or empty.
 */
heading: string, text: string,
/**
 * The footnote's label: what tells its blocks apart in the root's text.
 */
label: string, quoted: boolean,
/**
 * What the link to its source says, and the part it goes to when that is one.
 */
source: string, document: string | null, draft: boolean, fromAi: boolean, }

export interface KnowsMoment { id: string,
/**
 * «8 (III)».
 */
label: string,
/**
 * The outermost branch it sits in, and its number or name, for the bar.
 */
groupId: string, group: string, published: boolean, }

export interface KnowsPerson { id: string, name: string, }

export type KnowsState = "unaware" | "suspects" | "knows";

export interface LaterKnows { label: string, suspects: boolean, }

export interface KnowsCell { who: string, state: KnowsState,
/**
 * The part since when, and its name; none from the start.
 */
sinceId: string | null, since: string | null,
/**
 * Whether it comes from a part that is not published.
 */
draft: boolean,
/**
 * The sentence it comes from, when the secret keeps it.
 */
sentence: string | null, later: LaterKnows | null, }

export interface KnowsSecret { id: string, name: string,
/**
 * The first words of its text.
 */
summary: string,
/**
 * One per person, in the columns' order.
 */
cells: KnowsCell[], }

export interface WhoKnows { moments: KnowsMoment[],
/**
 * The part it stands at the end of; none in a work with no parts yet.
 */
moment: string | null, people: KnowsPerson[], secrets: KnowsSecret[],
/**
 * Old notebook entries about it, shown read-only until the author removes them.
 */
notes: NotebookEntry[], }

export interface DiscoveryGroup {
/**
 * Its number, or its name when it has none.
 */
label: string,
/**
 * Its title, when it has one.
 */
title: string | null,
/**
 * As the list of branches says it: «Episodio 3».
 */
name: string, }

export interface DiscoveryPart { id: string,
/**
 * «8 (III)».
 */
label: string,
/**
 * The position of its first level in `groups`.
 */
group: number,
/**
 * Published or approved.
 */
published: boolean, }

export interface DiscoveryPerson {
/**
 * Their root, or `reader`.
 */
id: string, name: string, }

export type Stands = "suspects" | "knows";

export interface DiscoveryAhead { know: Stands,
/**
 * The position of the part; none while undecided.
 */
at: number | null, }

export interface DiscoveryClaim { who: string, know: Stands | null,
/**
 * The position of the part it holds from; none when since always or not yet.
 */
since: number | null,
/**
 * Whether it holds since before the work.
 */
always: boolean, planned: DiscoveryAhead | null, believes: string | null,
/**
 * The sentence kept of how it happened.
 */
sentence: string | null, }

export interface DiscoveryClue { part: number | null, text: string, }

export type TraceKind = "named" | "explained" | "used";

export interface DiscoveryTrace { kind: TraceKind, at: number, sentence: string, }

export interface DiscoveryUnit { noun: string, feminine: boolean, }

export interface DiscoverySecret { id: string, name: string,
/**
 * «En una línea».
 */
line: string | null,
/**
 * What it breaks when it is known.
 */
consequence: string | null, clues: DiscoveryClue[], claims: DiscoveryClaim[],
/**
 * The part that last named it, when a whole first level has gone by since.
 */
unnamed: number | null,
/**
 * The first part that names it.
 */
named: number | null,
/**
 * In a work of who reads alone: where it is named, explained and used, in that order.
 */
trail: DiscoveryTrace[],
/**
 * Whether something is still to come.
 */
open: boolean, }

export type MomentWhen = "past" | "now" | "coming" | "undecided";

export interface DiscoveryMoment {
/**
 * The position in `secrets`.
 */
secret: number, who: string[], know: Stands, at: number | null, pending: boolean, when: MomentWhen,
/**
 * How the part it was in was called, after she deleted it.
 */
was: string | null, }

export type LookKind = "knowsFirst" | "namedFirst" | "published";

export interface DiscoveryLook { kind: LookKind, secret: number, who: string | null, know: Stands,
/**
 * The part it is about: where they know, where it is named, or the published one.
 */
at: number,
/**
 * The other part: where they suspect, or where it is explained.
 */
other: number | null,
/**
 * What «Está bien así» keeps: the question and the fact it was about.
 */
key: string, fact: string, }

export interface Discoveries {
/**
 * The work speaks only of who reads: what is learnt and what is named before it is explained.
 */
readerOnly: boolean,
/**
 * What the work calls its first level.
 */
level: string, groups: DiscoveryGroup[], parts: DiscoveryPart[],
/**
 * The part being written.
 */
here: number | null, people: DiscoveryPerson[], secrets: DiscoverySecret[], moments: DiscoveryMoment[], looks: DiscoveryLook[], unit: DiscoveryUnit, }

export type DiscoveryChange = { "kind": "place", who: string, know: Stands, part: string | null, } | { "kind": "stage", who: string, from: Stands, to: Stands, } | { "kind": "remove", who: string, } | { "kind": "believes", who: string, words: string, } | { "kind": "add", who: string, property: string, } | { "kind": "stand", who: string, state: Stands | null, part: string, } | { "kind": "reached", who: string, know: Stands, part: string, quote: string | null, property: string, };

export interface DiscoveryReceipt {
/**
 * What takes it back.
 */
undo: string,
/**
 * Whether it went to a part already written, so it happened and waits for its sentence.
 */
written: boolean,
/**
 * What was planned before it happened, to say that it moved.
 */
wasPlanned: string | null, }

export type RootFault = "missingType" | "unreadable";

export interface NewRelation {
/**
 * The relationship root, open.
 */
view: RootView,
/**
 * Whether the pair already had this relationship, so nothing was written.
 */
existing: boolean, }

export interface FilledField {
/**
 * The kit's key for the field.
 */
key: string,
/**
 * The text the AI proposes for it.
 */
value: string, }

export interface RootFill {
/**
 * Values for the type's text fields.
 */
fields: FilledField[],
/**
 * A short text for the root's body, in the author's language.
 */
prose: string, }

export interface ChatRootProposal {
/**
 * The conversation that holds it.
 */
conversationId: string,
/**
 * The proposal as the chat shows it.
 */
proposal: ChatProposal,
/**
 * The part the question was about, or none when it was about the whole work.
 */
part: string | null,
/**
 * The AI that proposed it, as its answer names it.
 */
by: string,
/**
 * Whether the part it comes from is not published, so what it adds will be a draft.
 */
draft: boolean, }

export interface CloseRootProposal {
/**
 * The part whose close holds it.
 */
branchId: string,
/**
 * The proposal as the close shows it.
 */
proposal: CloseProposal,
/**
 * Whether the part it comes from is not published, so what it adds will be a draft.
 */
draft: boolean, }

export interface RootProposals {
/**
 * From the chat.
 */
chat: ChatRootProposal[],
/**
 * From the close of a part.
 */
close: CloseRootProposal[], }

export interface PointOfViewRoot {
/**
 * The root.
 */
id: string,
/**
 * Its name.
 */
name: string,
/**
 * It is the chapter's, not the branch's own.
 */
inherited: boolean, }

export interface PointOfView {
/**
 * The root the branch's own front matter names, when it names one.
 */
own: string | null,
/**
 * Who tells the branch: its own, or the one it takes from its chapter.
 */
tells: PointOfViewRoot | null, }

export interface PointOfViewReceipt {
/**
 * A token for the bytes now on disk.
 */
revision: string,
/**
 * The root the branch names now.
 */
own: string | null, }

export interface ViewDay {
/**
 * The year, when the text says it.
 */
year: number | null,
/**
 * The month, 1 to 12.
 */
month: number,
/**
 * The day of the month.
 */
day: number, }

export type ViewMark = { "kind": "decided",
/**
 * Who decided.
 */
by: string | null,
/**
 * When.
 */
on: ViewDay | null, } | { "kind": "proposed" };

export interface ViewCard {
/**
 * The block the card is, as the editor names it: a press writes in it where it is.
 */
blockId: string,
/**
 * Its name: the bold lead, or the heading it stands under.
 */
title: string,
/**
 * What follows the name, without the marker.
 */
body: Run[],
/**
 * Its marker.
 */
mark: ViewMark | null,
/**
 * The days it names.
 */
dates: ViewDay[],
/**
 * The parts it names, as written («8 (II)»).
 */
parts: string[],
/**
 * The roots it names.
 */
mentions: string[], }

export interface GenericView {
/**
 * The paragraphs drawn as cards, in order.
 */
cards: ViewCard[],
/**
 * What the view does not recognise, as the author wrote it, in order.
 */
notes: Block[], }

export interface ViewSegment {
/**
 * The words.
 */
text: string,
/**
 * The root they name.
 */
root: string | null, }

export interface ViewSaying {
/**
 * The words it opens with, as written.
 */
label: string,
/**
 * What follows them.
 */
text: string, }

export interface ZeedQuestionView {
/**
 * The paragraph that asks it.
 */
blockId: string,
/**
 * The question.
 */
text: string,
/**
 * Where it is answered.
 */
answered: string | null, }

export interface ZeedPersonView {
/**
 * The paragraph about them.
 */
blockId: string,
/**
 * The root they are.
 */
root: string | null,
/**
 * Their name.
 */
name: string,
/**
 * What they are in the story.
 */
role: string | null,
/**
 * What they want.
 */
wants: ViewSaying | null,
/**
 * What they fear.
 */
fears: ViewSaying | null,
/**
 * The thread tone (1 to 4) of their point of view, when they tell some of the work.
 */
thread: number | null, }

export type ZeedDecisionState = { "kind": "decided",
/**
 * The day.
 */
on: ViewDay | null, } | { "kind": "proposed" } | { "kind": "keptForEnd" };

export interface ZeedDecisionView {
/**
 * The paragraph it comes from.
 */
blockId: string,
/**
 * Its name; empty for what is kept for the end.
 */
title: string,
/**
 * What it says.
 */
body: Run[],
/**
 * Where it stands.
 */
state: ZeedDecisionState,
/**
 * For a decision decided with no day in its marker: when the file's versions first have it decided, in seconds
 * since 1970 (the view says «14 nov, del historial»).
 */
decidedInHistory: number | null, }

export interface ViewLinks {
/**
 * The Escaleta's document id, when the work has one.
 */
outline: string | null,
/**
 * The Tono's document id, when the work has one.
 */
tone: string | null,
/**
 * How many roots the work has of the kit's people types.
 */
people: number,
/**
 * The plural of the kit's first people type («Personajes»), when it has one.
 */
peopleLabel: string | null,
/**
 * That type's icon.
 */
peopleIcon: string | null,
/**
 * The first of those roots, which the people chip opens.
 */
peopleRoot: string | null,
/**
 * Whether the work's kit watches its decisions: when one changes, Vivarium looks in the work for what it replaced.
 */
watchesDecisions: boolean, }

export interface ZeedSwapView {
/**
 * The paragraph that says it.
 */
blockId: string,
/**
 * Its first sentence.
 */
text: string, }

export interface ZeedView {
/**
 * The line above the title («Temporada 2»).
 */
label: string | null,
/**
 * The work's title.
 */
title: string | null,
/**
 * The work in one sentence, with the roots it names.
 */
premise: ViewSegment[],
/**
 * The paragraph the title and the premise come from.
 */
premiseBlock: string | null,
/**
 * The question the work asks.
 */
question: ZeedQuestionView | null,
/**
 * The heading the people stand under, when the text gives one.
 */
peopleHeading: string | null,
/**
 * The people the work follows.
 */
people: ZeedPersonView[],
/**
 * The sign between the two people, when the text says how they stood before.
 */
swap: ZeedSwapView | null,
/**
 * The decisions, in the order of the text.
 */
decisions: ZeedDecisionView[],
/**
 * The marker «Añadir» starts a new decision with: «(decidido el <hoy>)».
 */
newDecision: string,
/**
 * The block a new decision goes after: the last decision's, or the text's last.
 */
decisionsEnd: string | null,
/**
 * The block a new question or person goes after: the title's, or the first.
 */
opening: string | null,
/**
 * Where the Semilla leads.
 */
links: ViewLinks,
/**
 * What the view does not recognise, as the author wrote it.
 */
notes: Block[], }

export type DocumentView = { "kind": "zeed",
/**
 * What it shows.
 */
zeed: ZeedView, } | { "kind": "tone",
/**
 * What it shows.
 */
tone: ToneView, } | { "kind": "outline",
/**
 * What it leaves as notes; with no outline in its kit, its recognised blocks as cards.
 */
view: GenericView,
/**
 * Its Recorrido and its Tablero, when the work's kit has an outline (P19).
 */
outline: OutlineView | null, } | { "kind": "whereWeAre",
/**
 * What it shows, for now its recognised blocks.
 */
view: GenericView, } | { "kind": "guide",
/**
 * What it shows.
 */
guide: GuideView, };

export interface DocumentViewData {
/**
 * A token for the bytes the view was read from: the editor's when the document is the open one.
 */
revision: string,
/**
 * When the file's last saved version was made, in seconds since 1970, or when the file last changed.
 */
updatedAt: number,
/**
 * What the view shows.
 */
view: DocumentView, }

export type DocumentViewAction = { "kind": "decide",
/**
 * The paragraph, as the editor names it.
 */
blockId: string, } | { "kind": "discard",
/**
 * The paragraph, as the editor names it.
 */
blockId: string, } | { "kind": "dial",
/**
 * The dial's paragraph, as the editor names it.
 */
blockId: string,
/**
 * Where the dial stands now, from 0 to the top of its scale.
 */
value: number, };

export interface DocumentViewReceipt {
/**
 * A token for the bytes now on disk.
 */
revision: string, }

export interface ToneDialView {
/**
 * Its name, in the kit's words.
 */
name: string,
/**
 * The end at 0.
 */
low: string,
/**
 * The end at the top of the scale.
 */
high: string,
/**
 * Its paragraph, when the text has one: a press writes in it, and moving the dial rewrites its marker.
 */
blockId: string | null,
/**
 * Where the paragraph's marker puts it, from 0 to `scale`; none when the text says no position.
 */
value: number | null,
/**
 * The author's sentence under it.
 */
text: Run[], }

export interface ToneHeadView {
/**
 * Its paragraph.
 */
blockId: string,
/**
 * Its paragraph's place in the document, from 0: what a proposed example names.
 */
place: number,
/**
 * The root it is.
 */
root: string,
/**
 * Its name, as the lead writes it.
 */
name: string,
/**
 * The root's whole name, for its initials.
 */
fullName: string,
/**
 * The thread tone (1 to 4) of its point of view.
 */
thread: number | null,
/**
 * The sentences of its paragraph.
 */
lines: string[],
/**
 * Its example, as the text writes it.
 */
example: string | null,
/**
 * The example's paragraph.
 */
exampleBlock: string | null, }

export interface ToneRuleView {
/**
 * Its words.
 */
text: string,
/**
 * How many findings Revisar reports for it across the work's parts, when the rule names a check it makes.
 */
count: number | null, }

export interface ToneListView {
/**
 * The list.
 */
blockId: string,
/**
 * Its rules.
 */
items: ToneRuleView[], }

export interface ToneQuoteView {
/**
 * Its paragraph.
 */
blockId: string,
/**
 * The sentence.
 */
text: string,
/**
 * The text it comes from.
 */
from: string | null, }

export interface ToneView {
/**
 * One per dial of the kit, in its order.
 */
dials: ToneDialView[],
/**
 * The top of a dial's scale.
 */
scale: number,
/**
 * The paragraph a new dial's paragraph goes after.
 */
dialsEnd: string | null,
/**
 * The heads, in the order of the text.
 */
heads: ToneHeadView[],
/**
 * What the text does.
 */
yes: ToneListView | null,
/**
 * What it never does, each with what Revisar finds of it.
 */
never: ToneListView | null,
/**
 * The sentences of the work kept as how it sounds.
 */
quotes: ToneQuoteView[],
/**
 * What the view does not recognise, as the author wrote it.
 */
notes: Block[], }

export interface GuideMarkView {
/**
 * What heads its entry: its day, or the first cell of its row.
 */
title: string,
/**
 * What the entry says.
 */
note: string,
/**
 * Whether it names what is practised.
 */
worked: boolean, }

export interface GuideItemView {
/**
 * Its paragraph.
 */
blockId: string,
/**
 * Its name.
 */
title: string,
/**
 * Its sentence.
 */
text: string,
/**
 * The day it is practised from.
 */
since: ViewDay | null,
/**
 * How it is not done.
 */
not: GuideExampleView | null,
/**
 * How it is done.
 */
so: GuideExampleView | null,
/**
 * Each of the last parts the practice log has, oldest first; none when the log names this in none of them.
 */
trace: GuideMarkView[] | null, }

export interface GuideExampleView {
/**
 * Its paragraph.
 */
blockId: string,
/**
 * What it says after the words that lead it.
 */
text: string, }

export interface GuideQuoteView {
/**
 * Its paragraph.
 */
blockId: string,
/**
 * The words, with their quotes.
 */
quote: string,
/**
 * Who said it, and about what.
 */
who: string,
/**
 * When.
 */
day: ViewDay | null, }

export interface GuideToDo {
/**
 * What to look at.
 */
text: string,
/**
 * What the item says after it.
 */
note: string | null,
/**
 * Whether it is ticked; none when the list has no task boxes.
 */
checked: boolean | null, }

export interface GuideChecklistView {
/**
 * The list.
 */
blockId: string,
/**
 * Its items.
 */
items: GuideToDo[], }

export interface GuideSettledView {
/**
 * Its paragraph.
 */
blockId: string,
/**
 * Its name.
 */
title: string,
/**
 * What the text says of it.
 */
text: string,
/**
 * The first day it was practised.
 */
from: ViewDay | null,
/**
 * The day it was settled.
 */
to: ViewDay | null, }

export interface GuideView {
/**
 * What the author practises now: the first is the main one.
 */
now: GuideItemView[],
/**
 * What a reader said, the last the text has.
 */
quote: GuideQuoteView | null,
/**
 * The block a new reader's words go after.
 */
quoteAfter: string | null,
/**
 * The list before publishing.
 */
checklist: GuideChecklistView | null,
/**
 * What is settled.
 */
settled: GuideSettledView[],
/**
 * What the view does not recognise, as the author wrote it.
 */
notes: Block[], }

export type GuideViewAction = { "kind": "settle",
/**
 * Its paragraph.
 */
blockId: string, } | { "kind": "check",
/**
 * The list.
 */
blockId: string,
/**
 * The item, from 0.
 */
item: number,
/**
 * Whether it is ticked.
 */
checked: boolean, };

export type OutlineState = "published" | "draft" | "toWrite";

export interface OutlineSegment {
/**
 * The words.
 */
text: string,
/**
 * Whether they are in italic.
 */
italic: boolean,
/**
 * Whether they are in bold.
 */
bold: boolean,
/**
 * The root they name.
 */
root: string | null, }

export interface OutlineNarrator {
/**
 * The root.
 */
root: string,
/**
 * Its name.
 */
name: string,
/**
 * Its thread tone, 1 to 4.
 */
tone: number, }

export interface OutlineGroup {
/**
 * The branch.
 */
id: string,
/**
 * Its number as written, when its type numbers it.
 */
number: string | null,
/**
 * Its label.
 */
label: string,
/**
 * Who tells it.
 */
narrator: string | null,
/**
 * Their thread tone.
 */
tone: number | null, }

export interface OutlineRoot {
/**
 * The root.
 */
id: string,
/**
 * Its name.
 */
name: string, }

export interface OutlineUnit {
/**
 * The branch.
 */
id: string,
/**
 * Whether it is the station's eve.
 */
eve: boolean,
/**
 * The group it is in, by its place in the station's groups.
 */
group: number | null,
/**
 * How the outline names it in short: «7 (I)», or its type's label for an eve («Víspera»).
 */
code: string,
/**
 * Its name on a card of the strip: «7 (I)», «Víspera · Lucía».
 */
title: string,
/**
 * Its name on a card of the Tablero: «Parte (I)», «Víspera · Lucía».
 */
card: string,
/**
 * Where it stands.
 */
state: OutlineState,
/**
 * The day it is planned for, as `YYYY-MM-DD`.
 */
planned: string | null,
/**
 * Who tells it.
 */
narrator: string | null,
/**
 * Their thread tone.
 */
tone: number | null,
/**
 * Its one line, from the outline's paragraph whose lead names it.
 */
line: Run[],
/**
 * That paragraph, as the editor names it: a press writes in it where it is.
 */
lineBlock: string | null,
/**
 * The roots its line names.
 */
roots: OutlineRoot[],
/**
 * The lines of the Recorrido it names, by their place in the view's lines.
 */
lines: number[],
/**
 * Whether it is where the author resumes.
 */
current: boolean,
/**
 * Whether it can move: nothing in it is published.
 */
movable: boolean,
/**
 * How long its text takes to read; none when it has no words.
 */
readingMinutes: number | null, }

export interface OutlineMark {
/**
 * The line, by its place in the view's lines.
 */
line: number,
/**
 * 2 when the outline's section or the station's own plan names it, 1 when only the text of its units does.
 */
strength: number,
/**
 * What the outline keeps for the end about it, at the last station, or the turning point a reading rule names
 * at this one.
 */
key: string | null,
/**
 * Whether the key is a turning point («La red no sale entera ni una vez») and not what is kept for the end.
 */
turning: boolean, }

export interface OutlineStation {
/**
 * The branch.
 */
id: string,
/**
 * Its number as written.
 */
number: string | null,
/**
 * Its name under the stop: its title, or its label.
 */
name: string,
/**
 * Its heading over the strip: «Episodio 4 · La carta perdida».
 */
heading: string,
/**
 * Where it stands.
 */
state: OutlineState,
/**
 * Its first story day, as `YYYY-MM-DD`.
 */
from: string | null,
/**
 * Its last story day, when it spans more than one.
 */
to: string | null,
/**
 * Its groups, in reading order.
 */
groups: OutlineGroup[],
/**
 * Whether it has an eve.
 */
hasEve: boolean,
/**
 * Who tells its eve, when something says it.
 */
eveNarrator: string | null,
/**
 * Its units, in reading order.
 */
units: OutlineUnit[],
/**
 * What the outline says it tells: the first paragraph of its section.
 */
summary: string,
/**
 * Where each line appears in it.
 */
marks: OutlineMark[], }

export interface OutlineLine {
/**
 * The root.
 */
root: string,
/**
 * Its name.
 */
name: string,
/**
 * What it is, in the kit's words: «hilo», «personaje».
 */
kind: string,
/**
 * Its thread tone, 1 to 4.
 */
tone: number,
/**
 * Whether it is drawn until the author chooses: the first four the outline names that appear somewhere.
 */
shown: boolean, }

export interface OutlineRuleView {
/**
 * The paragraph or list it is in, as the editor names it.
 */
blockId: string,
/**
 * Its name in bold.
 */
title: string | null,
/**
 * What follows.
 */
body: Run[], }

export interface OutlineRulesView {
/**
 * The heading's words.
 */
title: string,
/**
 * The rules.
 */
rules: OutlineRuleView[], }

export interface OutlineView {
/**
 * Who a unit can be told by.
 */
people: OutlineVoice[],
/**
 * What the author places at stations when she adds a thread: the kit's first line type, when it has one.
 */
threadType: OutlineThreadType | null,
/**
 * What a thread does at a station, from the lightest to the key moment.
 */
markWords: string[],
/**
 * What the work calls its outline: the author's name for it, or the kit's («Escaleta», «Índice»).
 */
name: string,
/**
 * What the «?» beside the name says.
 */
help: string,
/**
 * The work's title.
 */
title: string,
/**
 * The work in one sentence, where the outline or the Semilla says it.
 */
premise: OutlineSegment[],
/**
 * The outline's paragraph it comes from.
 */
premiseBlock: string | null,
/**
 * The type of the stations.
 */
stationType: TypeInfo,
/**
 * The type of their groups, when the kit has one.
 */
groupType: TypeInfo | null,
/**
 * The type of their eves, when the kit has one.
 */
eveType: TypeInfo | null,
/**
 * The type of their units: what «Añadir» adds.
 */
unitType: TypeInfo,
/**
 * What the row of the eves says under its name: «la cuenta un secundario».
 */
eveHint: string | null,
/**
 * What orders the stations: «por fecha de la historia».
 */
axisHint: string,
/**
 * What the lines are, in the kit's words: «Tramas y personajes».
 */
linesLabel: string,
/**
 * The three state words: published, under way, to write.
 */
states: string[],
/**
 * The words a key moment's tooltip opens with: «Se guarda para el final».
 */
keptLabel: string,
/**
 * Who tells the work, in the order they first do: the legend of the points of view.
 */
narrators: OutlineNarrator[],
/**
 * The stations, left to right.
 */
stations: OutlineStation[],
/**
 * The lines the author can draw.
 */
lines: OutlineLine[],
/**
 * The station being written: «Estás aquí».
 */
here: number | null,
/**
 * How many groups the stations hold.
 */
groups: number,
/**
 * How many units.
 */
units: number,
/**
 * How many of them are published.
 */
published: number,
/**
 * The story's first day.
 */
from: string | null,
/**
 * The story's last day.
 */
to: string | null,
/**
 * The outline's reading rules, when it has them.
 */
rules: OutlineRulesView | null, }

export type OutlineBreak = "beforePlace" | "afterPlace" | "beforePrevious" | "afterNext";

export interface OutlineMoveCheck {
/**
 * How it breaks it; none when it keeps it, or when the days that would say so are not known.
 */
breaks: OutlineBreak | null,
/**
 * How the outline names what moves: «7 (I)».
 */
part: string,
/**
 * Its first story day.
 */
from: string | null,
/**
 * Its last story day.
 */
to: string | null,
/**
 * The station it lands in.
 */
place: string | null,
/**
 * That station's first day.
 */
placeFrom: string | null,
/**
 * Its last day.
 */
placeTo: string | null,
/**
 * The unit beside it whose day breaks the order.
 */
neighbour: string | null,
/**
 * That unit's day.
 */
neighbourDay: string | null, }

export interface OutlineNaming {
/**
 * The name the work's screens use.
 */
name: string,
/**
 * The kit's name, which an empty name goes back to.
 */
kitName: string, }

export interface OutlineVoice {
/**
 * The root.
 */
root: string,
/**
 * Its name.
 */
name: string, }

export interface OutlineThreadType {
/**
 * The root type.
 */
id: string,
/**
 * Its name, as the kit writes it.
 */
label: string, }

export type OutlineChange = { "kind": "summary",
/**
 * The unit.
 */
branch: string,
/**
 * The sentence.
 */
text: string, } | { "kind": "narrator",
/**
 * The unit.
 */
branch: string,
/**
 * Their name.
 */
name: string, } | { "kind": "move",
/**
 * The branch.
 */
branch: string,
/**
 * Where to.
 */
action: BranchMove, } | { "kind": "day",
/**
 * The unit.
 */
branch: string,
/**
 * The day, as `YYYY-MM-DD`.
 */
day: string,
/**
 * The move it belongs to.
 */
after: string | null, } | { "kind": "addUnit",
/**
 * The group or station it goes into.
 */
parent: string,
/**
 * The unit it goes before.
 */
before: string | null, } | { "kind": "addStation" } | { "kind": "station",
/**
 * The station.
 */
station: string,
/**
 * Its name; empty takes it away.
 */
name: string | null,
/**
 * What it tells; empty takes the paragraph away.
 */
summary: string | null,
/**
 * The day it starts on, as `YYYY-MM-DD`.
 */
day: string | null, } | { "kind": "duplicate",
/**
 * The station.
 */
station: string, } | { "kind": "remove",
/**
 * The station.
 */
station: string, } | { "kind": "thread",
/**
 * Its name.
 */
name: string,
/**
 * Where it is.
 */
marks: ThreadAt[], } | { "kind": "scheme",
/**
 * The stations.
 */
stations: SchemeStation[], };

export interface ThreadAt {
/**
 * The station.
 */
station: string,
/**
 * How much.
 */
strength: number, }

export interface SchemeStation {
/**
 * Its name.
 */
name: string,
/**
 * What happens in each of its units.
 */
units: string[], }

export interface OutlineReceipt {
/**
 * The branch the change made or moved.
 */
id: string | null,
/**
 * What «Deshacer» takes back, when the change can be.
 */
undo: string | null, }

export type PresenceScope = { "kind": "relation",
/**
 * The relationship's root id.
 */
root: string, } | { "kind": "part",
/**
 * The part's branch identifier.
 */
branch: string, };

export interface PresencePreview {
/**
 * How many scenes.
 */
scenes: number,
/**
 * How many parts they are in.
 */
parts: number,
/**
 * How many characters it would look for.
 */
characters: number, }

export interface PresenceProposal {
/**
 * The part's branch identifier.
 */
branchId: string,
/**
 * The part's name for the author.
 */
part: string,
/**
 * The scene's place in the part, from 0.
 */
scene: number,
/**
 * What the scene's text was when it was proposed: what accepting or dismissing names.
 */
sceneHash: string,
/**
 * The character's root id.
 */
root: string,
/**
 * The character's name.
 */
name: string,
/**
 * The exact words of the scene.
 */
evidence: string, }

export interface PresenceChoice {
/**
 * The part's branch identifier.
 */
branchId: string,
/**
 * The scene's text, as the proposal gave it.
 */
sceneHash: string,
/**
 * The character's root id.
 */
root: string, }

export type ViewDocument = { "kind": "work",
/**
 * The work's identifier.
 */
workId: string,
/**
 * The document's identifier.
 */
id: string, } | { "kind": "practiceGuide" };

export type ProposalKind = "marks" | "example";

export type ParagraphChange = "replace" | "insertAfter";

export interface ParagraphProposal {
/**
 * What accepting or setting it aside names.
 */
id: string,
/**
 * What it is for.
 */
kind: ProposalKind,
/**
 * Whether it replaces the block or goes after it.
 */
change: ParagraphChange,
/**
 * The block's place in the document, from 0.
 */
block: number,
/**
 * The block's exact text as the AI read it.
 */
before: string,
/**
 * The exact text proposed: the block's new text, or the paragraph that goes after it.
 */
text: string,
/**
 * It no longer fits the document: there is nothing to apply.
 */
stale: boolean, }

export interface ViewMarksReading {
/**
 * How many of its paragraphs and lists carry no mark the view recognises.
 */
unmarked: number, }

export interface ViewMarksOutcome {
/**
 * How the run ended.
 */
stage: ReviewStage,
/**
 * The proposals kept for the author.
 */
proposed: number,
/**
 * The proposals refused because they changed more than the marks: dropped, never shown.
 */
refused: number, }

export type Origin = "app" | "space" | "work" | "engine";

export type PieceId = "identity" | "author" | "work" | "spaceMemory" | "workMemory" | "skills" | "where";

export interface Piece { id: PieceId, origin: Origin,
/**
 * Whether there is anything of it: a missing file is the default, and sends nothing.
 */
present: boolean,
/**
 * How long it is, in characters, before the cap.
 */
size: number, cap: number,
/**
 * Whether it was longer than its cap, so only the first `cap` characters were sent.
 */
cut: boolean, }

export interface SentContext { pieces: Piece[], whereText: string,
/**
 * What of the work the message put in front of the model, as the author is told it was read.
 */
material: string[], }

export type NoticeKind = "invalid" | "newer" | "unreadable";

export interface AgentNotice { origin: Origin,
/**
 * The file, below the layer's folder.
 */
file: string, kind: NoticeKind, }

export type AgentLayer = "space" | "work";

export type MemoryKind = "agreement" | "preference" | "open-question" | "rejected" | "reference";

export type MemoryStatus = "proposed" | "accepted" | "invalid";

export interface MemoryEntry { layer: AgentLayer,
/**
 * The name of its file without the extension.
 */
slug: string,
/**
 * What the index calls it, or else the first line of the memory.
 */
title: string, kind: MemoryKind | null, status: MemoryStatus | null, modified: string | null, }

export interface MemoryView { layer: AgentLayer, slug: string, text: string, hash: string, }

export interface AgentContext {
/**
 * Identity, author, work, the two memory indexes and the skills, each with its size against its cap.
 */
pieces: Piece[],
/**
 * What was wrong with a file of the layer, if anything, said calmly in the panel.
 */
notices: AgentNotice[], memories: MemoryEntry[],
/**
 * What the last turn of the latest conversation sent, with the text of «dónde estás».
 */
last: SentContext | null, }

export type TrayKind = "memory" | "skill" | "preference";

export type TrayOperation = "add" | "update" | "invalidate";

export interface TrayExample {
/**
 * What the team suggested and she did not want.
 */
before: string,
/**
 * What she kept or wanted instead.
 */
after: string,
/**
 * The kind of scene it is for; empty for every scene.
 */
scene: string, }

export interface TrayItem { id: string, layer: AgentLayer, kind: TrayKind, target: string, operation: TrayOperation, title: string, text: string,
/**
 * What the entry says now, when there is one.
 */
current: string | null, source: string,
/**
 * The session that made it read files brought in from outside.
 */
fromArchive: boolean,
/**
 * The entry changed since the proposal was made: it is not applied.
 */
stale: boolean, created: string,
/**
 * For a preference rule, its before and after, exactly as they would be written.
 */
example: TrayExample | null, }

export interface TrayOffer { workId: string, count: number, }

export type TrayDecision = { "kind": "accept", edited: string | null, } | { "kind": "reject" };

export type AgentDocument = "identity" | "author" | "work";

export interface AgentDocumentView { document: AgentDocument, origin: Origin, text: string, hash: string | null, }

export type Effort = "low" | "medium" | "high" | "xhigh" | "max" | "ultra";

export interface ModelRoute {
/**
 * None: the model Claude Code or Codex would use on their own.
 */
model: string | null,
/**
 * None: the effort they would use on their own.
 */
effort: Effort | null, fallback: string[], }

export interface TaskRoute { task: Task,
/**
 * What the space's own file says.
 */
chosen: ModelRoute,
/**
 * What holds for a key the file does not set.
 */
default: ModelRoute,
/**
 * Who runs the task when the file names no model for it, with the connections of now.
 */
byDefault: Model,
/**
 * Who the author can choose to run it now: Claude, and Codex while it is connected.
 */
offers: Model[],
/**
 * Whether the file asks for Codex while it is not connected: the runs go to Claude, and Settings
 * shows Claude, until Codex is back.
 */
away: boolean, }

export type CloudArriving = "here" | "coming" | "waiting";

export interface CloudArrivingTree {
/**
 * The tree's own title, as the copy has it: words to show and nothing else. Empty when it has none that can be read.
 */
name: string, state: CloudArriving, }

export interface CloudProgress { done: number, total: number,
/**
 * While a space is brought: where her voice and her practice guide are.
 */
voice?: CloudArriving,
/**
 * While a space is brought: its trees, in the order they come.
 */
trees?: CloudArrivingTree[],
/**
 * Of the first upload: the title of the tree whose files go now.
 */
tree?: string,
/**
 * Of a download that did not end: she pressed «Parar», so it was not cut and waits for her.
 */
stopped?: boolean, }

export interface CloudIncoming { changes: number,
/**
 * The device of the newest one, when it says.
 */
device: string | null,
/**
 * When the newest one was made.
 */
at: number, }

export type CloudLeftWhy = "tooBig" | "name" | "link" | "unread" | "deep" | "tooLong" | "unwritten";

export type SummaryKind = "newParagraphs" | "fewerParagraphs" | "newSentences" | "fewerSentences" | "rewritten" | "data";

export interface FileSummary { what: SummaryKind, count: number, }

export type CloudState = { "type": "notConnected" } | { "type": "upToDate" } | { "type": "catchingUp", progress: CloudProgress | null, incoming: CloudIncoming | null, } | { "type": "waiting" } | { "type": "failed" } | { "type": "signIn" } | { "type": "gone" } | { "type": "noRoom" } | { "type": "inICloud" } | { "type": "notBrought" };

export interface CloudFile { path: string, bytes: number, why: CloudLeftWhy, }

export type CloudQuestionKind = "passages" | "whole" | "deleted";

export interface CloudPassage { here: string, there: string, }

export interface CloudPlace {
/**
 * The first block of the file that holds it, and the one after the last.
 */
from: number, to: number,
/**
 * Those blocks with each version in them.
 */
first: Block[], second: Block[],
/**
 * She has written in it since it was asked: the version the file holds says what she wrote.
 */
written: boolean, }

export interface CloudQuestion { id: string, path: string,
/**
 * The title of the file and of its tree, when it has them.
 */
title: string | null, tree: string | null,
/**
 * The work and the branch of it the question is about, when it is about one: the list of branches says so beside it.
 */
workId: string | null, branchId: string | null, kind: CloudQuestionKind,
/**
 * The other device, when its version says.
 */
device: string | null,
/**
 * The device of the first version, when it is neither this one nor known to be: on a third device both have a name.
 */
mineDevice: string | null,
/**
 * When the first version was made, when that is known.
 */
mineAt: number | null, at: number, passages: CloudPassage[],
/**
 * Whether «Dejar las dos» really keeps both: not where one of them holds a single value.
 */
both: boolean,
/**
 * Where the passages stand in the text, when all of them are in the body of a branch; none otherwise.
 */
places: CloudPlace[],
/**
 * Whether the file holds the second version of each passage and not the first.
 */
fileHoldsSecond: boolean,
/**
 * When the version of this device was made, when its history says.
 */
hereAt: number | null,
/**
 * Of a [`CloudQuestionKind::Deleted`]: whether it was deleted on this device.
 */
deletedHere: boolean, }

export type CloudAnswer = "mine" | "theirs" | "both" | "keep" | "remove";

export interface CloudDevice { id: string, name: string, here: boolean,
/**
 * When it last caught up.
 */
at: number, }

export interface CloudStatus { state: CloudState,
/**
 * Of a download that has not ended and is not going on now: how far it got. Nothing is connected or taken in turns until
 * it ends.
 */
cut: CloudProgress | null, address: string | null, user: string | null,
/**
 * Whether the copy is at GitHub, signed in as `user`.
 */
github: boolean, caughtUpAt: number | null,
/**
 * «2 cambios por subir».
 */
pending: number, leftOut: CloudFile[], questions: CloudQuestion[], devices: CloudDevice[], }

export interface CloudFound { trees: number, at: number, device: string | null, }

export type CloudRefusal = { "type": "noVersions" } | { "type": "inICloud" } | { "type": "badAddress" } | { "type": "signIn" } | { "type": "codeExpired" } | { "type": "noPermission" } | { "type": "noAccess", page: string, taken: string | null, } | { "type": "notEmpty" } | { "type": "alreadyACopy", found: CloudFound, } | { "type": "noCopy" } | { "type": "folderTaken" } | { "type": "tooDeep" } | { "type": "offline" } | { "type": "noRoom" } | { "type": "cut", progress: CloudProgress, } | { "type": "failed" };

export type CloudOutcome = { "type": "done", status: CloudStatus, } | { "type": "found", found: CloudFound, } | { "type": "refused", why: CloudRefusal, };

export interface CloudConnect { address: string, user: string | null, key: string | null,
/**
 * The address is a repository of GitHub and she is signed in there: no key is typed.
 */
github?: boolean,
/**
 * This device's name, as the others show it.
 */
device: string,
/**
 * «Sí, juntarlas»: there is a copy there already and it is this work.
 */
join: boolean,
/**
 * «Traer mi espacio»: where it goes.
 */
folder: string | null, }

export type FileChangeKind = "added" | "changed" | "removed";

export interface FileLevel { noun: string, gender: Gender, }

export interface FileChange { path: string, kind: FileChangeKind,
/**
 * The title its front matter gives it, as it was after the change (before it, when it went).
 */
title: string | null,
/**
 * The title of the tree it belongs to; none for what belongs to the space.
 */
tree: string | null,
/**
 * Of a text of the tree that has one.
 */
level: FileLevel | null,
/**
 * What changed in a text that was there before and still is.
 */
summary: FileSummary | null,
/**
 * Of a text two devices changed and Vivarium joined: what each brought.
 */
joined: FileJoined[], }

export interface CloudChange { id: string, at: number,
/**
 * The device that made it, when the version says.
 */
device: string | null, here: boolean, files: FileChange[],
/**
 * Whether the copy has not taken it yet: «Por subir».
 */
waiting: boolean,
/**
 * The tree this version deleted.
 */
removedTree: string | null, }

export interface FileJoined {
/**
 * None for this Mac.
 */
device: string | null, count: number, }

export interface CloudJoinedParagraph {
/**
 * None for this Mac.
 */
device: string | null, text: string, }

export interface CloudDay {
/**
 * `YYYY-MM-DD` on this computer's clock.
 */
day: string, changes: CloudChange[], }

export interface CloudChangeDetail { before: string | null, after: string | null,
/**
 * The fields of its header that say something else, each by its name.
 */
data: OutsidePassage[],
/**
 * Of a text that was joined: its new paragraphs, each with the device it came from.
 */
joined: CloudJoinedParagraph[], }

export interface CloudDeletedTree { folder: string, title: string | null, at: number, }

export type GithubSignIn = { "type": "unavailable" } | { "type": "idle" } | { "type": "waiting", code: string, page: string, expiresAt: number, } | { "type": "signedIn", login: string, } | { "type": "codeExpired" } | { "type": "noPermission" } | { "type": "offline" } | { "type": "failed" };

export type GithubPage = "code" | "access" | "copy";

export interface GithubCreate {
/**
 * This device's name, as the others show it.
 */
device: string,
/**
 * «Sí, juntarlas».
 */
join: boolean,
/**
 * «No, crear otra copia»: a repository with another name.
 */
another: boolean, }

export interface GithubCopy { name: string, address: string, found: CloudFound, }

export type GithubCopies = { "type": "found", copies: GithubCopy[], } | { "type": "refused", why: CloudRefusal, };

export type Task = "chat" | "draft" | "review" | "consistency" | "close" | "migration" | "presence" | "light";

export type Model = "claude" | "codex";

export interface TaskModel { task: Task, model: Model,
/**
 * The models the author can choose for this task: the connected ones.
 */
offers: Model[],
/**
 * For the chat, the model of `model` that the settings name, if they name one: what a conversation
 * with no model of its own answers with.
 */
name?: string, }

export interface ModelSettings { tasks: TaskModel[],
/**
 * The models that are connected now.
 */
connected: Model[], }

export interface ListedModel {
/**
 * What the tool takes: Claude Code's `--model`, Codex's `-m`.
 */
id: string,
/**
 * The tool's own name for it.
 */
name: string,
/**
 * An earlier version the tool still offers.
 */
earlier: boolean,
/**
 * The levels of effort it admits, empty when it takes none; absent when the tool did not say.
 */
efforts?: Effort[], }

export interface ModelCatalogue { claude: ListedModel[], codex: ListedModel[],
/**
 * The levels of Claude Code's own choice of model, the one no name is given for.
 */
claudeOwn?: Effort[],
/**
 * The same for Codex's.
 */
codexOwn?: Effort[], }

export interface Hunk {
/**
 * What the passage said where both started.
 */
base: string,
/**
 * What the Mac's version says.
 */
mac: string,
/**
 * What the phone's version says.
 */
phone: string, }

export interface NoteConflict {
/**
 * The note's id.
 */
id: string,
/**
 * Her version on the phone.
 */
mine: Comment | null,
/**
 * The Mac's version.
 */
mac: Comment | null, }

export interface ConflictView {
/**
 * The file's path in the space.
 */
path: string,
/**
 * Whether it is no text: only one side can be kept whole.
 */
binary: boolean,
/**
 * The passages that differ.
 */
hunks: Hunk[],
/**
 * Whether the phone holds the Mac's text to put in place of its own.
 */
hasMac: boolean,
/**
 * What tells these passages from any others: her choice carries it, and settles nothing else.
 */
stamp: string,
/**
 * For a note of the part both sides changed, her version and the Mac's.
 */
note?: NoteConflict, }

export interface LeftView {
/**
 * Its path in the space; empty for the whole space.
 */
path: string,
/**
 * Why, a word: `big`, `linked`, `unreadable`, `name`, `sameName`, `many`, `typing`, `open`, `twice`, `again` or `failed`.
 */
reason: string,
/**
 * Whether it is so on the Mac, and not on the phone.
 */
onTheMac: boolean, }

export interface SyncState {
/**
 * Files that differ from what the Mac last sent.
 */
files: number,
/**
 * Versions the Mac has not recorded.
 */
snapshots: number,
/**
 * Whether the phone has met the Mac, and no sync with it was left half done.
 */
based: boolean,
/**
 * The texts both sides changed, for the author to choose.
 */
conflicts: ConflictView[],
/**
 * Whether a list of what waits for her choice cannot be read: what it holds is neither shown nor written over.
 */
choicesUnread: boolean,
/**
 * What does not travel, or waits for another sync, each with its reason.
 */
left: LeftView[], }

export type SyncStage = "looking" | "sending" | "merging" | "receiving";

export interface SyncProgress {
/**
 * The stage.
 */
stage: SyncStage,
/**
 * How many are done.
 */
done: number,
/**
 * How many there are.
 */
total: number, }

export type Appearance = "light" | "dark" | "system";

export type Font = "literata" | "georgia" | "sans";

export type Width = "narrow" | "medium" | "wide";

export interface TextSettings { font: Font, width: Width,
/**
 * The size of a part's text in points, within `SIZES`. The rest of what is read and written grows with it.
 */
size: number, }

export interface LayoutSettings {
/**
 * The navigator, on the left.
 */
navigator: number,
/**
 * The panel on the right: the chat, the comments and the versions.
 */
panel: number,
/**
 * Whether the list of conversations stands beside the chat, in the whole window and in a panel wide enough, or she folded it.
 */
conversations: boolean, }

export type SkillMode = "always" | "whenNeeded" | "never";

export type SkillKind = "skill" | "guide";

export type SkillSource = "work" | "space";

export interface SkillInfo {
/**
 * Its name; a guide's is its path in the space without the extension, such as `escritura/guia`.
 */
name: string,
/**
 * A skill with its folder, or a guide that is one file.
 */
kind: SkillKind,
/**
 * The `description` of the skill's front matter, which says when to use it.
 */
description: string, source: SkillSource, mode: SkillMode,
/**
 * Whether the author keeps it out of Vivarium's reach: no run is offered it or may read it.
 */
hidden: boolean, }

export interface DictationSettings {
/**
 * The language the author dictates in, as an ISO 639-1 code the model understands.
 */
language: string,
/**
 * The keys that start and stop a dictation, as `Alt+Space`: modifiers, then a `KeyboardEvent.code`.
 */
shortcut: string, }

export interface SpellingSettings { enabled: boolean, words: string[],
/**
 * The norm rules the author turned off, kept apart from the dictionary under `norm.disabled`.
 */
normDisabled: NormKind[], }

export type SpellingEdit = { "kind": "enable", enabled: boolean, } | { "kind": "add", word: string, } | { "kind": "remove", word: string, } | { "kind": "normRule", rule: NormKind, enabled: boolean, };

export interface SpellingParagraph { id: string, text: string, }

export interface SpellingRange { start: number, end: number, word: string, }

export interface SpellingResult { id: string, ranges: SpellingRange[], }

export interface SpellingCheck { context: string,
/**
 * Whether the text is checked at all.
 */
enabled: boolean,
/**
 * Whether what is found is underlined in the text: a work can be checked and stay without underlines.
 */
underlined: boolean, results: SpellingResult[], }

export interface ListenSettings { voice: string | null, speed: number, }

export interface SpeechVoice { id: string, name: string, language: string, }

export type ScreenTrouble = { "kind": "failed",
/**
 * The command's name.
 */
command: string,
/**
 * The stable code it was refused with.
 */
code: string,
/**
 * The error's details, read only for the system's error number.
 */
detail: string | null,
/**
 * Pairs of argument name and value; only the ids are kept.
 */
ids: [string, string][],
/**
 * How long it took.
 */
ms: number, } | { "kind": "slow",
/**
 * The command's name.
 */
command: string,
/**
 * Pairs of argument name and value; only the ids are kept.
 */
ids: [string, string][],
/**
 * How long it took.
 */
ms: number, } | { "kind": "unexpected",
/**
 * Where it was caught: `error`, `promise` or `render`.
 */
caught: string,
/**
 * The error's class.
 */
name: string,
/**
 * Its message, kept only when it is one of the engine's own words.
 */
message: string,
/**
 * Its stack, of which only functions and places are kept.
 */
stack: string, };

export type SpeechControl = { "kind": "speak", id: number, text: string, voice: string, speed: number, } | { "kind": "pause", id: number, } | { "kind": "resume", id: number, } | { "kind": "stop", id: number, };

export type SpeechPhase = "started" | "finished" | "failed";

export interface SpeechEvent { id: number, phase: SpeechPhase, }

export type DictationModel = { "kind": "absent", total: number, } | { "kind": "partial", received: number, total: number, } | { "kind": "downloading", received: number, total: number, } | { "kind": "ready", total: number, };

export type DictationFailure = "noModel" | "permissionDenied" | "noMicrophone" | "failed";

export type DictationEvent = { "kind": "listening" } | { "kind": "transcribing" } | { "kind": "microphoneEnded" } | { "kind": "level", level: number, } | { "kind": "otherLanguage", language: string, } | { "kind": "text", text: string, } | { "kind": "failed", reason: DictationFailure, };

export type ConversationChange = { "kind": "rename", title: string, } | { "kind": "pin", pinned: boolean, };

export interface ChatBranch { id: string, label: string, }

export type ChatStage = "thinking" | "done" | "stopped" | "usageLimit" | "disconnected" | "error" | "integrityError" | "launchRefused";

export type ChatDecision = "open" | "accepted" | "rejected";

export interface ChatPending { replacement: string | null, result: string | null, at: string, applied: boolean,
/**
 * Why she set the card aside, when she said.
 */
reason: string | null, }

export type ChatProposalKind = "document" | "decision";

export type ProposedChange = { "kind": "newRoot", template: string, name: string,
/**
 * Its one line.
 */
line?: string,
/**
 * Its text, in Markdown.
 */
text?: string, properties: NewProperty[], } | { "kind": "root", root: string, edit: RootEdit, } | { "kind": "property", root: string, change: PropertyChange, } | { "kind": "discovery", root: string, change: DiscoveryChange, } | { "kind": "part",
/**
 * The part; none for a new one.
 */
part?: string, edit: PartEdit, } | { "kind": "outline", change: OutlineChange, } | { "kind": "template",
/**
 * The template; none for a new one.
 */
template?: string, change: TemplateChange, } | { "kind": "tree", setting: TreeSetting, } | { "kind": "scene", part: string, edit: SceneEdit, } | { "kind": "note",
/**
 * The note or entry; none for a new one.
 */
note?: string, edit: NoteEdit, };

export interface NewProperty { name: string, holds: string, value: PropertyValueView, }

export type RootEdit = { "kind": "rename", to: string, } | { "kind": "addAlias", alias: string, } | { "kind": "order", before?: string, } | { "kind": "removeAlias", alias: string, } | { "kind": "line", words: string, } | { "kind": "template", template: string, } | { "kind": "move", group: string, } | { "kind": "retire", replacement?: string, } | { "kind": "bringBack" };

export type PartEdit = { "kind": "new", parent?: string, level?: string, name?: string, } | { "kind": "rename", name: string, } | { "kind": "move", to: BranchMove, } | { "kind": "type", level?: string, } | { "kind": "planned", day?: string, } | { "kind": "pointOfView", root?: string, };

export type SceneEdit = { "kind": "split", after: string, } | { "kind": "join", scene: number, } | { "kind": "set", scene: number, when?: string, place?: string, sort?: string, } | { "kind": "who", scene: number, root: string, there?: boolean, };

export type NoteEdit = { "kind": "new", title: string, text: string, } | { "kind": "entry", sort: string, title: string, about?: string, } | { "kind": "decide", text: string, } | { "kind": "change", title?: string, text?: string, } | { "kind": "mark", mark: DecisionMark, };

export interface ShownProperty { name: string,
/**
 * Whether a new root shows it.
 */
shown: boolean, }

export type TemplateChange = { "kind": "new", title: string, group?: string, from?: string, } | { "kind": "rename", title: string, group?: string, } | { "kind": "arrange", places: ShownProperty[], } | { "kind": "addProperty", name: string, holds: string, help?: string, options?: string[], } | { "kind": "changeProperty", name: string, to?: string, help?: string, options?: string[], } | { "kind": "holds", name: string, holds: string, } | { "kind": "removeProperty", name: string, } | { "kind": "reset" };

export type TreeSetting = { "kind": "set", numbers?: string, outlineName?: string, materialName?: string, released?: string, goesOut?: string, dash?: string, } | { "kind": "level", id: string, singular?: string, plural?: string, gender?: string, numbered?: boolean, } | { "kind": "addLevel", singular: string, plural: string, gender: string, numbered: boolean, };

export type ChangeBlock = "gone" | "changed" | "alreadySo" | "taken" | "refused";

export interface ChangeItem { change: ProposedChange, status: ChatDecision,
/**
 * What the ids of the change are called, as they were when it was proposed.
 */
names: Record<string, string>,
/**
 * What it would replace, in words.
 */
before?: string,
/**
 * Why the last attempt to accept it wrote nothing.
 */
blocked?: ChangeBlock,
/**
 * Accepted, with the file kept as it was so that it can be taken back.
 */
undoable: boolean, }

export interface ChangeCard { id: string,
/**
 * Why, in the assistant's words.
 */
rationale: string, items: ChangeItem[], }

export interface ChatProposal { id: string, target: string, label: string, quote: string, replacement: string, rationale: string, status: ChatDecision, revision: string, field: string | null, pending: ChatPending | null,
/**
 * What the card proposes: a change to a document, or a plot decision the notebook does not hold.
 */
kind: ChatProposalKind, }

export type ChatPlaceKind = "branch" | "root" | "document";

export interface ChatPlace { kind: ChatPlaceKind,
/**
 * The branch's or the root's id, or the document's file.
 */
id: string,
/**
 * What the author calls it.
 */
label: string,
/**
 * The words to show there, as the saved text has them.
 */
quote: string | null, }

export interface ChatCitation {
/**
 * The words as the answer has them, without their quotation marks.
 */
quote: string, place: ChatPlace | null, }

export interface ChatScreen {
/**
 * The screen, in the app's own plain word for it.
 */
view: string,
/**
 * What is open in it: a branch's or a root's id, or a document's file.
 */
open: string | null,
/**
 * The words she has selected there, when she has not quoted them.
 */
selected: string | null,
/**
 * The first words of the paragraph the caret is in, or of the first one in sight.
 */
near: string | null, }

export interface ChatTurn { id: string,
/**
 * The part the question is about, or none when it is about the whole work.
 */
branch: ChatBranch | null, quote: string | null, question: string, model: string | null, reading: string[], answer: string, stage: ChatStage, resetAt: number | null, proposals: ChatProposal[],
/**
 * The cards of changes the app itself would make. A key of its own: an app from before them reads the
 * conversation as it always did, and shows none of them.
 */
changes?: ChangeCard[], branchProposals: string[],
/**
 * What the engine sent with this turn's question: the fixed layer's pieces and «dónde estás».
 */
sent: SentContext | null,
/**
 * The words the answer quotes, each with where they are in the work, or with no place when Vivarium
 * does not find them.
 */
citations?: ChatCitation[],
/**
 * The place the author asked to be taken to with this question.
 */
opens?: ChatPlace, }

export interface Conversation { id: string, title: string, updatedAt: string,
/**
 * The model the author moved this conversation to; without it, the chat task's model answers.
 */
model: Model | null,
/**
 * Which of that tool's models she chose: its id, or the tool's word for its own choice. A file written
 * before has none, and an app that does not know the key reads the rest as it always did.
 */
modelName?: string,
/**
 * Whether the author keeps it on top of the list.
 */
pinned?: boolean, turns: ChatTurn[], }

export type ChatRequest = { "kind": "send", conversationId: string | null,
/**
 * The open part the question is about, or none when it is about the whole work.
 */
branchId: string | null, text: string, selection: ReviewSelection | null,
/**
 * Moves the conversation to this model, from this question on.
 */
model: Model | null,
/**
 * Which of its models, when she chose one; it goes with `model` and means nothing without it.
 */
modelName?: string,
/**
 * The panel the author has open, as the UI names it.
 */
panel: string | null,
/**
 * What she has on the screen.
 */
screen?: ChatScreen,
/**
 * This question is «Preparar el equipo»: the team reads her notes and proposes its identity.
 */
prepare: boolean | null, } | { "kind": "retry", conversationId: string,
/**
 * Moves the conversation to this model before the failed turn runs again.
 */
model: Model | null,
/**
 * Which of its models, as in `Send`.
 */
modelName?: string,
/**
 * The panel the author has open, as the UI names it.
 */
panel: string | null,
/**
 * What she has on the screen.
 */
screen?: ChatScreen, };

export type ChatAction = { "kind": "accept", shown: ChatProposal, replacement: string, } | { "kind": "apply", shown: ChangeCard, words: (string | null)[], } | { "kind": "reject", reason: string | null, };

export type UndoScope = { "kind": "chat", conversationId: string, } | { "kind": "close", branchId: string, };

export interface ChatUpdate { workId: string, conversation: Conversation, }

export interface ChatWriting { workId: string, conversationId: string, turn: ChatTurn, }

export interface DraftNote { advances: string, invented: string, decided: string, }

export interface DraftCursor { blockId: string, offset: number, }

export interface DraftVersion { id: string, createdAt: string, note: DraftNote, paragraphs: Run[][], discarded: boolean,
/**
 * The model that wrote this version; none for the versions kept before the author could choose.
 */
model: Model | null, }

export interface DraftState { versions: DraftVersion[], active: string | null, cursor: DraftCursor | null, stale: boolean, stage: ChatStage | null, }

export type DraftAction = { "kind": "request", cursor: DraftCursor | null, direction: string,
/**
 * Writes this draft with this model, only this time; the draft task keeps its own.
 */
model: Model | null, } | { "kind": "again", id: string,
/**
 * Writes this version with this model, only this time.
 */
model: Model | null, } | { "kind": "stop" } | { "kind": "restore", id: string, } | { "kind": "edit", id: string, paragraphs: Run[][], } | { "kind": "accept", id: string, } | { "kind": "discard", id: string, };

export interface DraftUpdate { workId: string, branchId: string, stage: ChatStage, }

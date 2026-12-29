// Plain TypeScript, no framework: how the engine's blocks become the editor's document and back.
// The editor never parses or serializes Markdown: it holds runs of text with bold and italic.
import type { Block, BlockEdit, MediaBlockKind, RichBlock, Run } from '../engine/bindings';
import { type NodeJson, RICH_TYPES, richBlockOf, richJson, richText, runsOf } from './rich';
import { MARK, MARK_ID, markOf, markText } from './release';
import { isSceneMarker } from './scenes';

export type { MarkName, NodeJson } from './rich';
export { runsOf } from './rich';

export interface DocJson extends NodeJson {
  type: 'doc';
  content: NodeJson[];
}

export const PARAGRAPH = 'paragraph';
export const FIXED = 'fixedBlock';
/** A picture, sound or film on its own line (a document that is not a branch). */
export const MEDIA = 'mediaBlock';
export const BLOCK_ID = 'blockId';

/** What keeps the editor from modelling a read-only block: the text of the block says it. */
export type LockedBecause = 'html' | 'definition' | 'setext' | 'hardBreak' | 'dash' | 'code' | 'other';

export function lockedBecause(text: string): LockedBecause {
  const rows = text.split(/\r?\n/);
  const first = rows[0]?.trimStart() ?? '';
  if (first.startsWith('<')) return 'html';
  if (/^\[[^\]]*\]:/.test(first)) return 'definition';
  if (rows.slice(1).some((row) => /^\s*(=+|-+)\s*$/.test(row))) return 'setext';
  if (rows.slice(0, -1).some((row) => row.endsWith('  ') || row.endsWith('\\'))) return 'hardBreak';
  if (rows.length === 1 && first.startsWith('- ')) return 'dash';
  if (/^( {4}|\t)/.test(text)) return 'code';
  return 'other';
}

/**
 * Whether a read-only block is a comment of the file that the author may edit as raw text: one HTML comment from its
 * `<!--` to its closing `-->`, with nothing after it and no blank line inside, that is not a scene's marker. Anything
 * else the editor shows as it is.
 */
export function isEditableComment(text: string): boolean {
  return text.startsWith('<!--') && text.endsWith('-->') && text.indexOf('-->') === text.length - 3 && text.length >= 7
    && !/\n[ \t]*\r?\n/.test(text) && !isSceneMarker(text);
}

function blockNode(block: Block): NodeJson {
  if (block.kind === 'media') {
    return { type: MEDIA, attrs: { [BLOCK_ID]: block.id, fileKind: block.fileKind, text: block.text, path: block.path } };
  }
  if (block.kind === 'fixed') {
    return { type: FIXED, attrs: { [BLOCK_ID]: block.id, text: block.text, rule: block.rule } };
  }
  const node = block.kind === 'rich' ? richJson(block.node) : richJson({ type: 'paragraph', runs: block.runs });
  return { ...node, attrs: { ...node.attrs, [BLOCK_ID]: block.id } };
}

/** The editor's document for a branch; a branch with no blocks gets one empty paragraph, with a fresh id. */
export function toDocJson(blocks: readonly Block[], newId: () => string): DocJson {
  if (blocks.length === 0) return { type: 'doc', content: [{ type: PARAGRAPH, attrs: { [BLOCK_ID]: newId() } }] };
  return { type: 'doc', content: foldMarks(blocks) };
}

/** A mark line is no block of its own in the editor: the block under it carries what it says. */
function foldMarks(blocks: readonly Block[]): NodeJson[] {
  const content: NodeJson[] = [];
  for (let at = 0; at < blocks.length; at += 1) {
    const block = blocks[at]!;
    const next = blocks[at + 1];
    const mark = block.kind === 'fixed' ? markOf(block.text) : null;
    // A mark over another block the editor shows as it is stays in sight, as the line it is.
    if (!mark || !next || next.kind === 'fixed') {
      content.push(blockNode(block));
      continue;
    }
    const node = blockNode(next);
    content.push({ ...node, attrs: { ...node.attrs, [MARK]: mark, [MARK_ID]: block.id } });
    at += 1;
  }
  return content;
}

/** The ids the engine gave to the blocks it sent. */
export function knownIdsOf(blocks: readonly Block[]): Set<string> {
  return new Set(blocks.map((block) => block.id));
}

function idOf(node: NodeJson, newId: () => string): string {
  const id = node.attrs?.[BLOCK_ID];
  return typeof id === 'string' && id.length > 0 ? id : newId();
}

function isBlank(runs: readonly Run[]): boolean {
  return runs.every((run) => run.text.length === 0);
}

/**
 * What the editor sends to be saved: every top-level node, in order, with an id that is always a
 * string. An empty paragraph the engine never sent (the placeholder line of an empty branch, a new
 * line after Enter) says nothing yet and is left out.
 */
export function toEdits(doc: DocJson, knownIds: ReadonlySet<string>, newId: () => string, knownFixed: ReadonlySet<string> = new Set()): BlockEdit[] {
  const edits: BlockEdit[] = [];
  const present = new Set<string>();
  for (const node of doc.content) {
    const id = idOf(node, newId);
    present.add(id);
    const edit = editOf(node, id, knownIds);
    if (!edit) continue;
    const mark = markEdit(node, id, knownIds, present);
    if (mark) edits.push(mark);
    edits.push(edit);
  }
  // A read-only block the engine sent that is no longer in the document was taken away by the author from its menu: the
  // editor never lets one go any other way.
  for (const id of knownFixed) if (!present.has(id)) edits.push({ kind: 'removed', id });
  return edits;
}

/** The line that says the mark of a block, under the id it had, or under one of its own when the block is a copy. */
function markEdit(node: NodeJson, id: string, knownIds: ReadonlySet<string>, present: Set<string>): BlockEdit | null {
  const mark = node.attrs?.[MARK];
  if (mark !== 'only-me' && mark !== 'goes-out') return null;
  const had = node.attrs?.[MARK_ID];
  const markId = typeof had === 'string' && !present.has(had) ? had : `${id}-mark`;
  present.add(markId);
  return { kind: knownIds.has(markId) ? 'fixed' : 'newFixed', id: markId, text: markText(mark) };
}

/** The ids of the read-only blocks the engine sent. */
export function knownFixedOf(blocks: readonly Block[]): Set<string> {
  return new Set(blocks.filter((block) => block.kind === 'fixed').map((block) => block.id));
}

/** The id of each block the editor shows for what the engine sent: a mark line is part of the block under it. */
export function shownIdsOf(blocks: readonly Block[]): string[] {
  return foldMarks(blocks).map((node) => String(node.attrs?.[BLOCK_ID]));
}

/** What one top-level node of the editor is saved as, or nothing for an empty line the engine never sent. */
function editOf(node: NodeJson, id: string, knownIds: ReadonlySet<string>): BlockEdit | null {
  const text = stringAttr(node, 'text');
  if (node.type === MEDIA) return { kind: 'media', id, fileKind: node.attrs?.['fileKind'] as MediaBlockKind, text, path: stringAttr(node, 'path') };
  if (node.type === FIXED) return fixedEdit(node, id, text, knownIds);
  if (node.type === PARAGRAPH) return paragraphEdit(node, id, knownIds);
  const rich = RICH_TYPES.has(node.type) ? richBlockOf(node) : null;
  return rich ? { kind: 'rich', id, node: rich } : null;
}

/** A read-only block is saved as it is; one the engine never sent is a copy the author asked for (a scene break, which any text may be, is saved as it was). */
function fixedEdit(node: NodeJson, id: string, text: string, knownIds: ReadonlySet<string>): BlockEdit {
  const copy = !knownIds.has(id) && node.attrs?.['rule'] !== true;
  return copy ? { kind: 'newFixed', id, text } : { kind: 'fixed', id, text };
}

function stringAttr(node: NodeJson, name: string): string {
  return String(node.attrs?.[name] ?? '');
}

function paragraphEdit(node: NodeJson, id: string, knownIds: ReadonlySet<string>): BlockEdit | null {
  const runs = runsOf(node);
  return isBlank(runs) && !knownIds.has(id) ? null : { kind: 'paragraph', id, runs };
}

/** The block the engine would send for what the editor saves of one block, or null for one that was taken away. */
export function blockOfEdit(edit: BlockEdit, newId: () => string): Block | null {
  switch (edit.kind) {
    case 'paragraph':
      return { kind: 'paragraph', id: edit.id ?? newId(), runs: edit.runs };
    case 'rich':
      return { kind: 'rich', id: edit.id ?? newId(), node: edit.node };
    case 'media':
      return { kind: 'media', id: edit.id, fileKind: edit.fileKind, text: edit.text, path: edit.path };
    case 'fixed':
    case 'newFixed':
      return { kind: 'fixed', id: edit.id, text: edit.text, rule: false };
    default:
      return null;
  }
}

const isRun = (value: unknown): value is Run => typeof value === 'object' && value !== null && 'text' in value && 'bold' in value;

/** The runs of one text as they read: those with the same marks as one, and no blanks at its two ends, which a file does not keep. */
function tidyRuns(runs: readonly Run[]): Run[] {
  const joined: Run[] = [];
  for (const { text, ...marks } of runs.filter((run) => run.text.length > 0)) {
    const last = joined.at(-1);
    if (last && JSON.stringify({ ...last, text: '' }) === JSON.stringify({ text: '', ...marks })) last.text += text;
    else joined.push({ text, ...marks });
  }
  const [first] = joined;
  if (first) first.text = first.text.trimStart();
  const end = joined.at(-1);
  if (end) end.text = end.text.trimEnd();
  return joined;
}

/** What a block says, whatever its id is: two blocks with the same key read the same, marks included. */
export function blockKey(block: Block): string {
  const { kind } = block;
  const said = kind === 'paragraph' ? block.runs : kind === 'rich' ? block.node : kind === 'media' ? [block.path, block.text] : block.text;
  return JSON.stringify([kind, said], (_, value: unknown) => (Array.isArray(value) && value.length && value.every(isRun) ? tidyRuns(value) : value));
}

/** Whether a block is a paragraph, heading or list with no words in it: nothing to save yet. */
export function saysNothing(block: Block): boolean {
  if (block.kind === 'paragraph') return !block.runs.some((run) => run.text.trim());
  return block.kind === 'rich' && !richText(block.node).trim();
}

/** The plain text of each block of the editor's document. */
export function docTexts(doc: DocJson): string[] {
  return doc.content.map((node) => {
    if (node.type === FIXED) return String(node.attrs?.['text'] ?? '');
    if (node.type === MEDIA) return '';
    const rich = RICH_TYPES.has(node.type) ? richBlockOf(node) : null;
    return rich ? richText(rich) : runsOf(node).map((run) => run.text).join('');
  });
}

/** What each side has that the other lacks: the blocks that differ, with their order kept. */
export function differing<T = string>(mine: readonly T[], theirs: readonly T[], key: (item: T) => string = String): { mine: T[]; theirs: T[] } {
  const without = (from: readonly T[], other: readonly T[]): T[] => {
    const left = new Map<string, number>();
    for (const item of other) left.set(key(item), (left.get(key(item)) ?? 0) + 1);
    return from.filter((item) => {
      const count = left.get(key(item)) ?? 0;
      if (count > 0) left.set(key(item), count - 1);
      return count === 0;
    });
  };
  return { mine: without(mine, theirs), theirs: without(theirs, mine) };
}

/** A block of a branch to show in a comparison: its plain text, and the block itself when it is a heading, list, quote, table or code. */
export interface Shown {
  text: string;
  rich: RichBlock | null;
}

/** What to show for each block of an engine view or of the editor's own blocks. */
export function shownBlocks(blocks: readonly (Block | BlockEdit)[]): Shown[] {
  return blocks.flatMap((block): Shown[] => {
    if (block.kind === 'removed') return [];
    return [shownBlock(block)];
  });
}

function shownBlock(block: Exclude<Block | BlockEdit, { kind: 'removed' }>): Shown {
  if (block.kind === 'fixed' || block.kind === 'newFixed') return { text: block.text, rich: null };
  if (block.kind === 'media') return { text: block.text, rich: null };
  if (block.kind === 'rich') return { text: richText(block.node), rich: block.node };
  return { text: block.runs.map((run) => run.text).join(''), rich: null };
}

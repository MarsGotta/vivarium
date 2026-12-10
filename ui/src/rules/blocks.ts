// Plain TypeScript, no framework: how the engine's blocks become the editor's document and back.
// The editor never parses or serializes Markdown: it holds runs of text with bold and italic.
import type { Block, BlockEdit, Run } from '../engine/bindings';

export type MarkName = 'bold' | 'italic';

export interface NodeJson {
  type: string;
  attrs?: Record<string, unknown>;
  content?: NodeJson[];
  text?: string;
  marks?: { type: MarkName }[];
}

export interface DocJson extends NodeJson {
  type: 'doc';
  content: NodeJson[];
}

export const PARAGRAPH = 'paragraph';
export const FIXED = 'fixedBlock';
export const BLOCK_ID = 'blockId';

function marksOf(run: Run): { type: MarkName }[] {
  const marks: { type: MarkName }[] = [];
  if (run.bold) marks.push({ type: 'bold' });
  if (run.italic) marks.push({ type: 'italic' });
  return marks;
}

function textNode(run: Run): NodeJson {
  const marks = marksOf(run);
  return marks.length ? { type: 'text', text: run.text, marks } : { type: 'text', text: run.text };
}

function blockNode(block: Block): NodeJson {
  if (block.kind === 'fixed') {
    return { type: FIXED, attrs: { [BLOCK_ID]: block.id, text: block.text, rule: block.rule } };
  }
  const content = block.runs.filter((run) => run.text.length > 0).map(textNode);
  return content.length ? { type: PARAGRAPH, attrs: { [BLOCK_ID]: block.id }, content } : { type: PARAGRAPH, attrs: { [BLOCK_ID]: block.id } };
}

/** The editor's document for a branch; a branch with no blocks gets one empty paragraph, with a fresh id. */
export function toDocJson(blocks: readonly Block[], newId: () => string): DocJson {
  if (blocks.length === 0) return { type: 'doc', content: [{ type: PARAGRAPH, attrs: { [BLOCK_ID]: newId() } }] };
  return { type: 'doc', content: blocks.map(blockNode) };
}

/** How a stretch of text is marked, which decides what wraps it when prose is only read. */
export type Mark = 'none' | 'bold' | 'italic' | 'both';

/** The marks of a run of text. */
export function markOf(run: Run): Mark {
  if (run.bold) return run.italic ? 'both' : 'bold';
  return run.italic ? 'italic' : 'none';
}

/** The ids the engine gave to the blocks it sent. */
export function knownIdsOf(blocks: readonly Block[]): Set<string> {
  return new Set(blocks.map((block) => block.id));
}

function idOf(node: NodeJson, newId: () => string): string {
  const id = node.attrs?.[BLOCK_ID];
  return typeof id === 'string' && id.length > 0 ? id : newId();
}

/** The runs of a paragraph node: its text nodes with their bold and italic marks. */
export function runsOf(paragraph: NodeJson): Run[] {
  return (paragraph.content ?? [])
    .filter((child) => child.type === 'text' && typeof child.text === 'string')
    .map((child) => ({
      text: child.text ?? '',
      bold: (child.marks ?? []).some((mark) => mark.type === 'bold'),
      italic: (child.marks ?? []).some((mark) => mark.type === 'italic'),
    }));
}

function isBlank(runs: readonly Run[]): boolean {
  return runs.every((run) => run.text.length === 0);
}

/**
 * What the editor sends to be saved: every top-level node, in order, with an id that is always a
 * string. An empty paragraph the engine never sent (the placeholder line of an empty branch, a new
 * line after Enter) says nothing yet and is left out.
 */
export function toEdits(doc: DocJson, knownIds: ReadonlySet<string>, newId: () => string): BlockEdit[] {
  const edits: BlockEdit[] = [];
  for (const node of doc.content) {
    const id = idOf(node, newId);
    if (node.type === FIXED) {
      edits.push({ kind: 'fixed', id, text: String(node.attrs?.['text'] ?? '') });
    } else if (node.type === PARAGRAPH) {
      const runs = runsOf(node);
      if (isBlank(runs) && !knownIds.has(id)) continue;
      edits.push({ kind: 'paragraph', id, runs });
    }
  }
  return edits;
}

/** The plain text of each block of an engine view, for comparing two versions of a branch. */
export function textsOf(blocks: readonly Block[]): string[] {
  return blocks.map((block) => (block.kind === 'fixed' ? block.text : block.runs.map((run) => run.text).join('')));
}

/** The plain text of each block of the editor's document. */
export function docTexts(doc: DocJson): string[] {
  return doc.content.map((node) => (node.type === FIXED ? String(node.attrs?.['text'] ?? '') : runsOf(node).map((run) => run.text).join('')));
}

/** What each side has that the other lacks: the blocks that differ, with their order kept. */
export function differing(mine: readonly string[], theirs: readonly string[]): { mine: string[]; theirs: string[] } {
  const without = (from: readonly string[], other: readonly string[]): string[] => {
    const left = new Map<string, number>();
    for (const text of other) left.set(text, (left.get(text) ?? 0) + 1);
    return from.filter((text) => {
      const count = left.get(text) ?? 0;
      if (count > 0) left.set(text, count - 1);
      return count === 0;
    });
  };
  return { mine: without(mine, theirs), theirs: without(theirs, mine) };
}

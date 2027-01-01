// The mark of what is not published, or is released otherwise than its species does: the block stands in a card that says so
// («No sale al publicar»). The card is only drawn around the block; what the author chose is the block's mark.
import { Extension } from '@tiptap/core';
import type { Node as ProseNode } from '@tiptap/pm/model';
import { type EditorState, Plugin, type Transaction } from '@tiptap/pm/state';
import { Decoration, DecorationSet } from '@tiptap/pm/view';
import { placed } from './block-ops';
import { es } from '../copy/es';
import { FIXED, MEDIA, PARAGRAPH } from '../rules/writing/blocks';
import { MARK, markFor } from '../rules/writing/release';
import { CODE_BLOCK, DETAILS, DRAWN, QUOTE, TABLE, TASK_LIST } from '../rules/writing/rich';

const WORK: ReadonlySet<string> = new Set([TASK_LIST, DETAILS, TABLE, CODE_BLOCK, DRAWN, MEDIA]);

/** Whether a paragraph is one link and nothing else: the address of a page, a file or another part. */
function isLink(node: ProseNode): boolean {
  let linked = false;
  let words = false;
  node.forEach((run) => {
    if (run.marks.some((mark) => mark.type.name === 'link')) linked = true;
    else if (run.text?.trim()) words = true;
  });
  return linked && !words;
}

/** Whether a block of a part helps the author work and is not published. The engine decides the same when it copies the text. */
export function isWork(node: ProseNode): boolean {
  const { name } = node.type;
  return WORK.has(name) || (name === QUOTE && Boolean(node.attrs['notice'])) || (name === PARAGRAPH && isLink(node));
}

/** Whether the species keeps the block in Vivarium: where only the text goes out, whatever helps to work; elsewhere, lists of
 *  tasks, views of the roots and forms. The engine decides the same. */
export function keptByDefault(node: ProseNode, textOnly: boolean): boolean {
  if (textOnly) return isWork(node);
  return node.type.name === TASK_LIST || (node.type.name === DRAWN && /^(vista|ficha)\b/.test(String(node.attrs['info'] ?? '')));
}

/** Whether the block stays in Vivarium when the text is published. */
export function isKept(node: ProseNode, textOnly: boolean): boolean {
  const mark = node.attrs[MARK] as string | null | undefined;
  return mark ? mark === 'only-me' : keptByDefault(node, textOnly);
}

/** What the card of a block says, or null for one that goes out as its species has it. */
export function releaseLine(node: ProseNode, textOnly: boolean): string | null {
  if (node.attrs[MARK] === 'only-me') return es.insert.onlyMeMark;
  if (isKept(node, textOnly)) return es.insert.workMark;
  return keptByDefault(node, textOnly) ? es.insert.goesOutMark : null;
}

/** The transaction that keeps the block at `index` for the author, or sends it out, the other way round from now. */
export function toggleRelease(state: EditorState, index: number, textOnly: boolean): Transaction {
  const { node, pos } = placed(state.doc)[index]!;
  const mark = markFor(!isKept(node, textOnly), keptByDefault(node, textOnly));
  return state.tr.setNodeMarkup(pos, undefined, { ...node.attrs, [MARK]: mark });
}

const DRAWN_FOR = new WeakMap<ProseNode, { textOnly: boolean; set: DecorationSet }>();

function marksOf(doc: ProseNode, textOnly: boolean): DecorationSet {
  const known = DRAWN_FOR.get(doc);
  if (known?.textOnly === textOnly) return known.set;
  const marks: Decoration[] = [];
  doc.forEach((node, pos) => {
    const line = node.type.name === FIXED ? null : releaseLine(node, textOnly);
    if (line) marks.push(Decoration.node(pos, pos + node.nodeSize, { nodeName: 'div', class: line === es.insert.onlyMeMark ? 'vv-work vv-only-me' : 'vv-work', 'data-work': line, 'data-of': node.type.name }));
  });
  const set = DecorationSet.create(doc, marks);
  DRAWN_FOR.set(doc, { textOnly, set });
  return set;
}

export const WorkMarks = Extension.create<{ part: () => boolean; textOnly: () => boolean }>({
  name: 'workMarks',
  addOptions() {
    return { part: () => false, textOnly: () => true };
  },
  addProseMirrorPlugins() {
    const { part, textOnly } = this.options;
    return [new Plugin({ props: { decorations: ({ doc }) => (part() ? marksOf(doc, textOnly()) : null) } })];
  },
});

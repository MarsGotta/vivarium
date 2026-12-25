// The mark of what is not published: in a part, a list of tasks, a table, a chart or a picture stands in a card that says it
// stays here («No sale al publicar»). It is only drawn around the block: the text and the file know nothing of it.
import { Extension } from '@tiptap/core';
import type { Node as ProseNode } from '@tiptap/pm/model';
import { Plugin } from '@tiptap/pm/state';
import { Decoration, DecorationSet } from '@tiptap/pm/view';
import { es } from '../copy/es';
import { MEDIA, PARAGRAPH } from '../rules/blocks';
import { CODE_BLOCK, DETAILS, DRAWN, QUOTE, TABLE, TASK_LIST } from '../rules/rich';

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

const DRAWN_FOR = new WeakMap<ProseNode, DecorationSet>();

function marksOf(doc: ProseNode): DecorationSet {
  const known = DRAWN_FOR.get(doc);
  if (known) return known;
  const marks: Decoration[] = [];
  doc.forEach((node, pos) => {
    if (isWork(node)) marks.push(Decoration.node(pos, pos + node.nodeSize, { nodeName: 'div', class: 'vv-work', 'data-work': es.insert.workMark, 'data-of': node.type.name }));
  });
  const set = DecorationSet.create(doc, marks);
  DRAWN_FOR.set(doc, set);
  return set;
}

export const WorkMarks = Extension.create<{ part: () => boolean }>({
  name: 'workMarks',
  addOptions() {
    return { part: () => false };
  },
  addProseMirrorPlugins() {
    const { part } = this.options;
    return [new Plugin({ props: { decorations: ({ doc }) => (part() ? marksOf(doc) : null) } })];
  },
});

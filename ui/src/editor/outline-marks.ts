import { Extension } from '@tiptap/core';
import type { Node as ProseNode } from '@tiptap/pm/model';
import { Plugin, PluginKey } from '@tiptap/pm/state';
import { Decoration, DecorationSet } from '@tiptap/pm/view';
import { onceWhole } from './half-written';

export const OUTLINE_KEY = new PluginKey<DecorationSet>('vivarium-outline-links');

/** The letter a linked word leaves in the text sent to the engine: it takes the room and says nothing. */
const MASK = '⁣';

/**
 * The links of the Escaleta's text: decorations over the words that name a branch. Nothing about them reaches the document,
 * so the author's Markdown is never rewritten, and a decoration cannot be undone or saved.
 */
export const OutlineMarks = Extension.create({
  name: 'outlineMarks',
  addProseMirrorPlugins() {
    return [new Plugin({
      key: OUTLINE_KEY,
      state: {
        init: () => DecorationSet.empty,
        apply: (tr, old) => (tr.getMeta(OUTLINE_KEY) as DecorationSet | undefined) ?? old.map(tr.mapping, tr.doc),
      },
      props: { decorations: onceWhole((state) => OUTLINE_KEY.getState(state)) },
    })];
  },
});

/** A run of one text node: where it starts in the block's text, where it sits in the document, and how long it is. */
interface Piece {
  readonly at: number;
  readonly pos: number;
  readonly length: number;
}

/** A block that holds text, as the engine reads it and as the document places it. */
export interface TextBlock {
  readonly text: string;
  readonly pieces: readonly Piece[];
  /** Whether it sits in a cell of a table: the names of people are read only there. */
  readonly cell: boolean;
}

/** Whether the position is inside a table cell. */
function inCell(doc: ProseNode, pos: number): boolean {
  const $pos = doc.resolve(pos);
  for (let depth = $pos.depth; depth > 0; depth -= 1) {
    const name = $pos.node(depth).type.name;
    if (name === 'tableCell' || name === 'tableHeader') return true;
  }
  return false;
}

/** The text of every block that holds any, in UTF-16 units; the words of an existing link are masked, so they are never linked twice. */
export function textBlocks(doc: ProseNode): TextBlock[] {
  const blocks: TextBlock[] = [];
  doc.descendants((node, pos) => {
    if (!node.isTextblock) return true;
    let text = '';
    const pieces: Piece[] = [];
    node.forEach((child, offset) => {
      if (!child.isText || child.text === undefined) return;
      const linked = child.marks.some((mark) => mark.type.name === 'link');
      pieces.push({ at: text.length, pos: pos + 1 + offset, length: child.text.length });
      text += linked ? MASK.repeat(child.text.length) : child.text;
    });
    if (text.trim()) blocks.push({ text, pieces, cell: inCell(doc, pos) });
    return false;
  });
  return blocks;
}

/** A stretch of a block's text that names a branch, or a person (a root) when it is in a table cell. */
export interface BlockLink {
  readonly start: number;
  readonly end: number;
  readonly kind: 'branch' | 'root';
  /** The id of the branch or of the root it names. */
  readonly targetId: string;
  readonly label: string;
}

function positionAt(pieces: readonly Piece[], offset: number): number | null {
  const piece = pieces.find((candidate) => offset >= candidate.at && offset <= candidate.at + candidate.length);
  return piece ? piece.pos + (offset - piece.at) : null;
}

/** The decorations for the links of each block, in the order `textBlocks` gave them. */
export function outlineDecorations(doc: ProseNode, blocks: readonly TextBlock[], links: readonly (readonly BlockLink[])[]): DecorationSet {
  const decorations = blocks.flatMap((block, index) => (links[index] ?? []).flatMap((link) => {
    const from = positionAt(block.pieces, link.start);
    const to = positionAt(block.pieces, link.end);
    return from === null || to === null || to <= from ? [] : [outlineDecoration(from, to, link)];
  }));
  return DecorationSet.create(doc, decorations);
}

function outlineDecoration(from: number, to: number, link: BlockLink): Decoration {
  return Decoration.inline(from, to, {
    nodeName: 'a',
    href: '#',
    class: 'vv-outline-link',
    'data-outline-target': link.targetId,
    'data-outline-kind': link.kind,
    'data-outline-label': link.label,
  });
}

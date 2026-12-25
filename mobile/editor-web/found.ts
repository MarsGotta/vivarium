// The words of the search's result, marked in the page (E91). A decoration drawn over the text: nothing is added to the
// document, so nothing is edited, saved or undone by it.
import type { Editor } from '@tiptap/core';
import type { Node as ProseNode } from '@tiptap/pm/model';
import { Plugin, PluginKey } from '@tiptap/pm/state';
import { Decoration, DecorationSet } from '@tiptap/pm/view';

import { hasWords, positionOfOffset, wordsOf } from '../../ui/src/editor/block-text';
import type { FoundMark } from './protocol';

const KEY = new PluginKey<DecorationSet>('vivarium-found');

/** One place in the text where the sentence reads: the block, its number and how far into its words. */
interface Spot {
  readonly node: ProseNode;
  readonly pos: number;
  readonly index: number;
  readonly offset: number;
}

function spotsOf(doc: ProseNode, text: string): Spot[] {
  const spots: Spot[] = [];
  doc.forEach((node, pos, index) => {
    if (!hasWords(node)) return;
    const words = wordsOf(node).text;
    for (let at = words.indexOf(text); at >= 0; at = words.indexOf(text, at + 1)) spots.push({ node, pos, index, offset: at });
  });
  return spots;
}

/** The place the search saw it, or the nearest to it: the same sentence may be written twice. */
function nearest(spots: readonly Spot[], mark: FoundMark): Spot | undefined {
  const far = (spot: Spot): number => (mark.block ? Math.abs(spot.index - mark.block.index) * 1e6 + Math.abs(spot.offset - mark.block.offset) : 0);
  return [...spots].sort((one, other) => far(one) - far(other))[0];
}

function decorations(doc: ProseNode, mark: FoundMark | null): DecorationSet {
  const spot = mark ? nearest(spotsOf(doc, mark.text), mark) : undefined;
  if (!mark || !spot) return DecorationSet.empty;
  const at = (offset: number): number => positionOfOffset(spot.node, spot.pos, spot.offset + offset);
  return DecorationSet.create(doc, mark.matches.map(({ start, end }) => Decoration.inline(at(start), at(end), { class: 'vv-hit' })));
}

const plugin = new Plugin<DecorationSet>({
  key: KEY,
  state: {
    init: () => DecorationSet.empty,
    apply: (tr, held) => {
      const asked = tr.getMeta(KEY) as { mark: FoundMark | null } | undefined;
      return asked ? decorations(tr.doc, asked.mark) : held.map(tr.mapping, tr.doc);
    },
  },
  props: { decorations: (state) => KEY.getState(state) },
});

/** Marks the words and brings them into view; null takes the mark away. */
export function showFound(dom: HTMLElement, mark: FoundMark | null): void {
  const editor = (dom as HTMLElement & { editor?: Editor }).editor;
  if (!editor) return;
  if (!KEY.get(editor.state)) editor.registerPlugin(plugin);
  editor.view.dispatch(editor.state.tr.setMeta(KEY, { mark }).setMeta('addToHistory', false));
  dom.querySelector('.vv-hit')?.scrollIntoView({ block: 'center' });
}

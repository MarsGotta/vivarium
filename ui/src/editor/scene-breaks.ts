// A change of scene is three asterisks, in the page and in what is copied from it: a drawn line is lost where a part is pasted.
import { Extension, InputRule } from '@tiptap/core';
import { Fragment, type Node as ProseNode, Slice } from '@tiptap/pm/model';
import { Plugin, PluginKey, TextSelection } from '@tiptap/pm/state';
import { BLOCK_ID, FIXED, PARAGRAPH } from '../rules/writing/blocks';
import { newBlockId } from '../rules/ids';
import { isSceneBreak, isStars, STARS } from '../rules/writing/scenes';

/** The element of a row that divides the text: three asterisks when a scene opens after it, a line when not. */
export function breakElement(text: string): HTMLElement {
  const row = document.createElement('hr');
  row.className = breakClass(text);
  return row;
}

export function breakClass(text: string): string {
  return isSceneBreak(text) ? 'vv-fixed vv-rule vv-stars' : 'vv-fixed vv-rule';
}

/** Turns the paragraphs of what is pasted that say only asterisks into changes of scene, with a line after the last one to go on in. */
function withBreaks(slice: Slice): Slice {
  const { content } = slice;
  const stars = (node: ProseNode | null): boolean => node?.type.name === PARAGRAPH && isStars(node.textContent);
  let found = false;
  const blocks: ProseNode[] = [];
  content.forEach((node) => {
    const fixed = stars(node) ? node.type.schema.nodes[FIXED] : undefined;
    found ||= fixed !== undefined;
    blocks.push(fixed ? fixed.create({ [BLOCK_ID]: newBlockId(), text: STARS, rule: true }) : node);
  });
  if (!found) return slice;
  const last = content.lastChild;
  const ends = stars(last);
  if (ends && last) blocks.push(last.type.create({ [BLOCK_ID]: newBlockId() }));
  return new Slice(Fragment.from(blocks), stars(content.firstChild) ? 0 : slice.openStart, ends ? 1 : slice.openEnd);
}

/** `* * *` typed: the first asterisk and its space made a list, which is the break she was writing. */
const typedInList = new InputRule({
  find: /^\* \*$/,
  handler: ({ state, range }) => {
    const $from = state.doc.resolve(range.from);
    const list = $from.depth === 3 ? $from.node(1) : null;
    if (list?.type.name !== 'bulletList' || list.childCount !== 1 || $from.node(2).childCount !== 1) return null;
    const { nodes } = state.schema;
    const start = $from.before(1);
    const row = nodes[FIXED]!.create({ [BLOCK_ID]: newBlockId(), text: STARS, rule: true });
    state.tr.replaceWith(start, $from.after(1), [row, nodes[PARAGRAPH]!.create({ [BLOCK_ID]: newBlockId() })]);
    state.tr.setSelection(TextSelection.create(state.tr.doc, start + row.nodeSize + 1));
    return undefined;
  },
});

export const SceneBreaks = Extension.create({
  name: 'sceneBreaks',
  addInputRules() {
    return [typedInList];
  },
  addProseMirrorPlugins() {
    return [
      new Plugin({
        key: new PluginKey('vivarium-scene-breaks'),
        props: {
          transformPasted: (slice, view) => {
            const { $from } = view.state.selection;
            return $from.depth === 1 && $from.parent.type.name === PARAGRAPH ? withBreaks(slice) : slice;
          },
        },
      }),
    ];
  },
});

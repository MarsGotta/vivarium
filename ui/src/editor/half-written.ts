// A letter that takes two keys, the accent and then its vowel, is half written for a moment: macOS holds the accent in the page
// and swaps it for the whole letter. A mark drawn on that paragraph meanwhile puts new elements where the accent is, macOS lets go of
// it, and «pensó» ends as «pens´o». So what the app draws over the text stays as it was until the letter is whole.
import { Extension } from '@tiptap/core';
import type { Node as ProseNode } from '@tiptap/pm/model';
import { type EditorState, Plugin, PluginKey } from '@tiptap/pm/state';
import { Mapping, StepMap } from '@tiptap/pm/transform';
import { DecorationSet, type EditorView } from '@tiptap/pm/view';

interface Screen {
  view: EditorView | null;
}

const KEY = new PluginKey<Screen>('vivarium-half-written');
/** The editor's library takes in the finished letter 20 ms after the system says it is whole. */
const WHOLE_MS = 40;

function halfWritten(state: EditorState): boolean {
  return KEY.getState(state)?.view?.composing ?? false;
}

/** The set as it was drawn over `before`, in its place in `after`. */
function carried(set: DecorationSet, before: ProseNode, after: ProseNode): DecorationSet {
  const start = before.content.findDiffStart(after.content);
  const end = before.content.findDiffEnd(after.content);
  if (start === null || !end) return set;
  // Two equal letters together make both searches claim the same place.
  const shared = Math.max(0, start - Math.min(end.a, end.b));
  const change = new StepMap([start, end.a + shared - start, end.b + shared - start]);
  return set.map(new Mapping([change]), after);
}

/** What `draw` puts over the text, for a mark that arrives by itself while she types: it waits for a half-written letter. */
export function onceWhole(draw: (state: EditorState) => DecorationSet | null | undefined): (state: EditorState) => DecorationSet {
  let shown: { doc: ProseNode; set: DecorationSet } | null = null;
  return (state) => {
    if (!shown || !halfWritten(state)) shown = { doc: state.doc, set: draw(state) ?? DecorationSet.empty };
    else if (shown.doc !== state.doc) shown = { doc: state.doc, set: carried(shown.set, shown.doc, state.doc) };
    return shown.set;
  };
}

/** Says when a letter is half written, and draws what waited for it once it is whole. */
export const HalfWritten = Extension.create({
  name: 'halfWritten',
  addProseMirrorPlugins() {
    // One for the life of the editor: another text in it starts a new state, not a new screen.
    const screen: Screen = { view: null };
    let waiting: ReturnType<typeof setTimeout> | undefined;
    return [new Plugin<Screen>({
      key: KEY,
      state: { init: () => screen, apply: (_transaction, same) => same },
      props: {
        handleDOMEvents: {
          compositionend: (view) => {
            clearTimeout(waiting);
            waiting = setTimeout(() => {
              if (!view.isDestroyed && !view.composing) view.updateState(view.state);
            }, WHOLE_MS);
            return false;
          },
        },
      },
      view: (view) => {
        screen.view = view;
        return { destroy: () => clearTimeout(waiting) };
      },
    })];
  },
});

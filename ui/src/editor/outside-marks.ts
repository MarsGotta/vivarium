// The words another program added to the open text, marked for a while: the mark goes out by itself and is no part of the document.
import { Extension } from '@tiptap/core';
import type { Node as ProseNode } from '@tiptap/pm/model';
import { Plugin, PluginKey } from '@tiptap/pm/state';
import { Decoration, DecorationSet, type EditorView } from '@tiptap/pm/view';
import { newWords } from '../rules/language/new-words';
import { onceWhole } from './half-written';

const KEY = new PluginKey<DecorationSet>('vivarium-outside-marks');
/** How long the marks stay; the last moments of it, the style takes them out. */
const STAY_MS = 14_000;

interface Bounds {
  readonly from: number;
  readonly to: number;
}

/** The paragraphs of a document: the text of each, and where it starts. */
function paragraphs(doc: ProseNode): { texts: string[]; starts: number[] } {
  const texts: string[] = [];
  const starts: number[] = [];
  doc.descendants((node, pos) => {
    if (!node.isTextblock) return true;
    texts.push(node.textBetween(0, node.content.size, '', '\ufffc'));
    starts.push(pos + 1);
    return false;
  });
  return { texts, starts };
}

/** Marks what the text of `view` says now and `before` did not. Whether anything is marked. */
export function markOutside(view: EditorView, before: ProseNode): boolean {
  const was = paragraphs(before);
  const now = paragraphs(view.state.doc);
  const bounds = newWords(was.texts, now.texts).map(({ at, from, to }): Bounds => ({ from: (now.starts[at] ?? 0) + from, to: (now.starts[at] ?? 0) + to }));
  view.dispatch(view.state.tr.setMeta(KEY, bounds).setMeta('addToHistory', false));
  return bounds.length > 0;
}

function plugin(): Plugin<DecorationSet> {
  let going: ReturnType<typeof setTimeout> | undefined;
  return new Plugin<DecorationSet>({
    key: KEY,
    state: {
      init: () => DecorationSet.empty,
      apply(transaction, old) {
        const bounds = transaction.getMeta(KEY) as readonly Bounds[] | undefined;
        if (!bounds) return old.map(transaction.mapping, transaction.doc);
        return DecorationSet.create(transaction.doc, bounds.map(({ from, to }) => Decoration.inline(from, to, { class: 'vv-outside-new' })));
      },
    },
    props: { decorations: onceWhole((state) => KEY.getState(state)) },
    view: (editorView) => ({
      update: (view, previous) => {
        const marks = KEY.getState(view.state);
        if (marks === KEY.getState(previous) || marks === DecorationSet.empty || going) return;
        if (!marks?.find().length) return;
        going = setTimeout(() => {
          going = undefined;
          if (!editorView.isDestroyed) editorView.dispatch(editorView.state.tr.setMeta(KEY, []).setMeta('addToHistory', false));
        }, STAY_MS);
      },
      destroy: () => clearTimeout(going),
    }),
  });
}

export const OutsideMarks = Extension.create({ name: 'outsideMarks', addProseMirrorPlugins: () => [plugin()] });

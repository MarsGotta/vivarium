// The two blocks that ask for something before they are in the text (P20): a date, chosen in a calendar in the line, and a
// link, with its address and its words. Until then the text holds nothing; Escape, or going on writing elsewhere, sends the
// question away.
import { type Editor, Extension } from '@tiptap/core';
import type { Mark } from '@tiptap/pm/model';
import { type EditorState, Plugin, PluginKey, TextSelection } from '@tiptap/pm/state';
import { Decoration, DecorationSet } from '@tiptap/pm/view';
import { es } from '../copy/es';
import { longDay } from '../rules/writing/long-day';
import { focusSoon } from '../rules/focus-soon';

interface Ask {
  readonly kind: 'date' | 'link';
  readonly at: number;
}

const KEY = new PluginKey<Ask | null>('vivarium-asks');

function open(editor: Editor, kind: Ask['kind']): void {
  const { state, view } = editor;
  view.dispatch(state.tr.setMeta(KEY, { ask: { kind, at: state.selection.from } }));
  focusSoon(() => view.dom.querySelector<HTMLElement>('.vv-ask [data-first-field]'));
}

export const askDate = (editor: Editor): void => open(editor, 'date');
export const askLink = (editor: Editor): void => open(editor, 'link');

/** Takes the question away and writes `words`, with `marks`, where it stood. */
function answer(editor: Editor, words: string, marks: Mark[] = []): void {
  const { state, view } = editor;
  const ask = KEY.getState(state);
  if (!ask) return;
  const tr = state.tr.setMeta(KEY, { ask: null });
  if (words) {
    tr.replaceWith(ask.at, ask.at, state.schema.text(words, marks));
    tr.setSelection(TextSelection.create(tr.doc, ask.at + words.length));
  } else tr.setSelection(TextSelection.create(tr.doc, ask.at));
  view.dispatch(tr.scrollIntoView());
  view.focus();
}

function field(tag: 'ki-input' | 'ki-date-picker', label: string): HTMLElement & { value?: string } {
  const made = document.createElement(tag) as HTMLElement & { value?: string };
  made.setAttribute('label', label);
  made.setAttribute('label-hidden', '');
  made.setAttribute('size', 'sm');
  return made;
}

function dateQuestion(editor: Editor): HTMLElement {
  const box = document.createElement('span');
  const picker = field('ki-date-picker', es.insert.fill.date);
  picker.setAttribute('locale', 'es-ES');
  picker.setAttribute('data-first-field', '');
  picker.addEventListener('ki-change', (event) => {
    const words = longDay((event as CustomEvent<{ value: string }>).detail.value);
    if (words) answer(editor, words);
  });
  box.append(picker);
  return box;
}

/** The address, then the words the card says; ↵ in either puts the link in the line. */
function linkQuestion(editor: Editor): HTMLElement {
  const box = document.createElement('span');
  const address = field('ki-input', es.insert.fill.address);
  address.setAttribute('placeholder', es.insert.fill.address);
  address.setAttribute('type', 'url');
  address.setAttribute('data-first-field', '');
  const words = field('ki-input', es.insert.fill.text);
  words.setAttribute('placeholder', es.insert.fill.text);
  box.append(address, words);
  box.addEventListener('keydown', (event) => {
    if (event.key !== 'Enter') return;
    event.preventDefault();
    const written = (address.value ?? '').trim();
    if (!written) return;
    const href = /^[a-z][a-z0-9+.-]*:/i.test(written) ? written : `https://${written}`;
    const link = editor.schema.marks['link']!.create({ href });
    answer(editor, (words.value ?? '').trim() || written, [link]);
  });
  return box;
}

function question(editor: Editor, kind: Ask['kind']): HTMLElement {
  const box = kind === 'date' ? dateQuestion(editor) : linkQuestion(editor);
  box.className = `vv-ask vv-ask-${kind}`;
  box.contentEditable = 'false';
  box.addEventListener('keydown', (event) => {
    if (event.key !== 'Escape' || event.defaultPrevented) return;
    event.preventDefault();
    answer(editor, '');
  });
  return box;
}

function draw(state: EditorState, editor: Editor): DecorationSet {
  const ask = KEY.getState(state);
  if (!ask) return DecorationSet.empty;
  return DecorationSet.create(state.doc, [Decoration.widget(ask.at, () => question(editor, ask.kind), { key: `ask-${ask.kind}`, ignoreSelection: true, stopEvent: () => true })]);
}

/** Where the question is now, after `tr`: gone when its line is, or when the author writes. */
export const Asks = Extension.create({
  name: 'asks',
  addProseMirrorPlugins() {
    const { editor } = this;
    return [
      new Plugin<Ask | null>({
        key: KEY,
        state: {
          init: () => null,
          apply: (tr, previous) => {
            const meta = tr.getMeta(KEY) as { ask: Ask | null } | undefined;
            if (meta) return meta.ask;
            return tr.docChanged ? null : previous;
          },
        },
        props: { decorations: (state) => draw(state, editor) },
      }),
    ];
  },
});

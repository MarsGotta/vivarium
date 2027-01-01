// A note in the page: its title and its text, or the messages of a kept conversation, each in an editor of its own under who
// said it, all of them the desktop's `ProseEditor`. The page holds no Markdown and saves nothing: it tells every change.
import { PHONE_DRAWERS } from './drawn';
import { showFound } from './found';
import { ProseEditor } from '../../ui/src/editor/prose-editor';
import { applyText } from '../../ui/src/rules/text';
import type { Editor } from '@tiptap/core';
import type { FoundMark, FromEditor, NoteFailure, NotePlace, NoteShown, ToEditor } from './protocol';

export interface NoteHost {
  receive(message: ToEditor): void;
  destroy(): void;
  /** The editors of the note's places, for tests. */
  readonly editors: readonly ProseEditor[];
}

const nothing = (): void => undefined;
const NO_HOOKS = { scene: nothing, comment: nothing, draft: nothing, ask: nothing, dictate: nothing, createRoot: nothing, connect: nothing, used: nothing };

type Post = (message: FromEditor) => void;

/** TipTap keeps its editor on the element it draws, which is how the marks of the caret are read. */
const tiptapOf = (editor: ProseEditor): Editor | undefined => (editor.dom() as HTMLElement & { editor?: Editor }).editor;

function element<K extends keyof HTMLElementTagNameMap>(tag: K, name: string, within: HTMLElement): HTMLElementTagNameMap[K] {
  const made = within.ownerDocument.createElement(tag);
  made.className = name;
  within.appendChild(made);
  return made;
}

function grow(field: HTMLTextAreaElement): void {
  field.style.height = 'auto';
  if (field.scrollHeight) field.style.height = `${field.scrollHeight}px`;
}

function titleField(root: HTMLElement, note: NoteShown, post: Post, onEnter: () => void): HTMLTextAreaElement {
  const field = element('textarea', 'vv-note-title', root);
  field.rows = 1;
  field.value = note.title;
  field.placeholder = note.labels.title;
  field.setAttribute('aria-label', note.labels.title);
  field.addEventListener('input', () => {
    if (field.value.includes('\n')) field.value = field.value.replace(/\n+/g, ' ');
    grow(field);
    post({ type: 'noteTitle', title: field.value });
  });
  field.addEventListener('keydown', (event) => {
    if (event.key !== 'Enter') return;
    event.preventDefault();
    onEnter();
  });
  keepWhole(field);
  return field;
}

/** A long title takes the lines it needs, also once the page has its width and its type: neither is there as it is drawn. */
function keepWhole(field: HTMLTextAreaElement): void {
  if (typeof ResizeObserver !== 'undefined') new ResizeObserver(() => grow(field)).observe(field);
  void field.ownerDocument.fonts?.ready.then(() => grow(field));
}

/** The box one place is written in: a message stands under who said it, hers at the right, a proposal in a box. */
function placeBox(root: HTMLElement, place: NotePlace): HTMLElement {
  if (place.speaker === null) return element('div', 'vv-place', root);
  const message = element('div', `vv-message${place.mine ? ' vv-mine' : ''}${place.proposal ? ' vv-proposal' : ''}`, root);
  element('small', 'vv-speaker', message).textContent = place.speaker;
  return element('div', 'vv-place', message);
}

function labelOf(place: NotePlace, note: NoteShown): string {
  if (place.speaker === null) return note.labels.text;
  // Who speaks is read before what was said.
  const said = place.proposal ? '' : place.mine ? note.labels.question : note.labels.answer;
  return [place.speaker, said].filter(Boolean).join(', ');
}

interface Held {
  readonly editors: ProseEditor[];
  /** The number of the first block of each place in the file. */
  firsts: readonly number[];
  /** The place the bar acts on: the one she last wrote or selected in. */
  active: number;
  title: HTMLTextAreaElement | null;
  failure: HTMLElement | null;
}

function marksOf(editor: ProseEditor | undefined): Extract<FromEditor, { type: 'marks' }> {
  const tiptap = editor ? tiptapOf(editor) : undefined;
  return {
    type: 'marks',
    bold: tiptap?.isActive('bold') ?? false,
    italic: tiptap?.isActive('italic') ?? false,
    list: tiptap?.isActive('bulletList') ?? false,
    words: (editor?.selection.forRoot() ?? null) !== null,
  };
}

function editorFor(box: HTMLElement, note: NoteShown, at: number, held: Held, post: Post): ProseEditor {
  const place = note.places[at]!;
  let told = '';
  const select = (): void => {
    held.active = at;
    const marks = marksOf(held.editors[at]);
    const next = JSON.stringify(marks);
    if (next !== told) post(marks);
    told = next;
  };
  const editor: ProseEditor = new ProseEditor({
    element: box,
    label: labelOf(place, note),
    placeholder: place.speaker === null ? note.labels.placeholder : '',
    drawers: PHONE_DRAWERS,
    blocks: false,
    onEdit: () => {
      post({ type: 'noteEdit', at, edits: editor.edits(), held: editor.heldBlocks() });
      select();
    },
    onSelection: select,
    onComment: () => undefined,
  });
  editor.restore(place.base, place.held);
  editor.dom().addEventListener('focusin', () => {
    told = '';
    select();
    post({ type: 'focus', focused: true });
  });
  editor.dom().addEventListener('focusout', () => post({ type: 'focus', focused: false }));
  return editor;
}

function draw(root: HTMLElement, note: NoteShown, held: Held, post: Post): void {
  for (const editor of held.editors.splice(0)) editor.destroy();
  held.active = 0;
  held.firsts = note.places.map((place) => place.first);
  root.replaceChildren();
  root.style.setProperty('--vv-scale', String(note.scale));
  const talk = note.places.some((place) => place.speaker !== null);
  root.classList.toggle('vv-talk', talk);
  held.title = note.bare ? null : titleField(root, note, post, () => held.editors[0]?.focus());
  held.failure = element('div', 'vv-failed', root);
  held.failure.hidden = true;
  note.places.forEach((_, at) => held.editors.push(editorFor(placeBox(root, note.places[at]!), note, at, held, post)));
  if (held.title) grow(held.title);
  if (note.startTitle) held.title?.focus();
}

function tell(box: HTMLElement | null, failure: NoteFailure | null, post: Post): void {
  if (!box) return;
  box.hidden = failure === null;
  box.replaceChildren();
  if (!failure) return;
  box.setAttribute('role', 'alert');
  element('p', 'vv-failed-text', box).textContent = failure.text;
  const retry = element('button', 'vv-retry', box);
  retry.textContent = failure.retry;
  retry.addEventListener('click', () => post({ type: 'retry' }));
}

/** The place a result is read in: the one the search saw it in while it still says it, else the first that does. */
function placeOf(held: Held, mark: FoundMark): number {
  const says = (at: number): boolean => held.editors[at]?.dom().textContent?.includes(mark.text) ?? false;
  const seen = mark.block ? held.firsts.filter((first) => first <= mark.block!.index).length - 1 : -1;
  return says(seen) ? seen : held.editors.findIndex((_, at) => says(at));
}

/** The words of a result of the search, marked where it is read; its block is counted from the first of that place. */
function found(held: Held, mark: FoundMark | null): void {
  const here = mark ? placeOf(held, mark) : -1;
  const block = mark?.block ? { ...mark.block, index: mark.block.index - (held.firsts[here] ?? 0) } : null;
  held.editors.forEach((editor, at) => showFound(editor.dom(), mark && at === here ? { ...mark, block } : null));
}

/** For tests only: selects the characters `from` to `to` of the block `index` of the whole note, as her finger would. */
function selectText(held: Held, index: number, from: number, to: number): void {
  const blocks = held.editors.flatMap((editor) => [...editor.dom().querySelectorAll('p')].map((node) => ({ editor, node })));
  const hit = blocks[index];
  const text = hit?.node.ownerDocument.createTreeWalker(hit.node, NodeFilter.SHOW_TEXT).nextNode();
  const selection = window.getSelection();
  if (!hit || !text || !selection) return;
  hit.editor.dom().focus({ preventScroll: true });
  const range = hit.node.ownerDocument.createRange();
  range.setStart(text, from);
  range.setEnd(text, to);
  selection.removeAllRanges();
  selection.addRange(range);
  hit.node.ownerDocument.dispatchEvent(new Event('selectionchange'));
}

/** What acts on the words of the place she is in. */
function toWords(editor: ProseEditor, message: ToEditor, post: Post): void {
  switch (message.type) {
    case 'bold':
    case 'italic':
      editor.writing.toggleMark(message.type);
      break;
    case 'list':
      editor.writing.toggleList();
      break;
    case 'block':
      editor.writing.block(message.id, NO_HOOKS);
      break;
    case 'insert':
      editor.writing.dictation(message.text);
      break;
    case 'focus':
      editor.focus();
      break;
    case 'focusCaret':
      editor.focusCaret();
      break;
    case 'ask':
      if (message.question.kind !== 'selection') return;
      post({ type: 'answer', request: message.request, answer: { kind: 'selection', selection: editor.selection.forRoot() ? { ranges: [], quote: editor.selection.forRoot()!.words } : null } });
      return;
    default:
      return;
  }
}

export function createNoteHost(root: HTMLElement, post: Post): NoteHost {
  const held: Held = { editors: [], firsts: [], active: 0, title: null, failure: null };
  const receive = (message: ToEditor): void => {
    try {
      if (message.type === 'note') return draw(root, message.note, held, post);
      if (message.type === 'failed') return tell(held.failure, message.failure, post);
      if (message.type === 'scheme') return void (root.ownerDocument.documentElement.dataset['scheme'] = message.scheme);
      if (message.type === 'text') return applyText(root.ownerDocument.documentElement, message.text);
      if (message.type === 'found') return found(held, message.mark);
      if (message.type === 'selectText') return selectText(held, message.index, message.from, message.to);
      const editor = held.editors[held.active];
      if (editor) toWords(editor, message, post);
      if (message.type === 'bold' || message.type === 'italic' || message.type === 'list') post(marksOf(editor));
    } catch (error) {
      post({ type: 'error', request: 'request' in message ? message.request : null, message: error instanceof Error ? error.message : String(error) });
    }
  };
  return {
    receive,
    editors: held.editors,
    destroy: () => {
      for (const editor of held.editors.splice(0)) editor.destroy();
    },
  };
}

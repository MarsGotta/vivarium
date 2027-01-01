/**
 * @jest-environment jsdom
 *
 * The spelling of the phone's editor, in jsdom behind the host the WebView runs: the page collects the paragraphs and draws what the
 * engine marked (the desktop's `SpellingMarks`), tells the screen when the text moved, opens the menu when a marked word is pressed,
 * and puts a suggestion in place of the word as one step she can undo. The checking itself is the engine's and is not here.
 */
import type { Block } from '../../../ui/src/engine/bindings';
import { createEditorHost, type EditorHost } from '../../editor-web/host';
import type { Answer, FromEditor, Question } from '../../editor-web/protocol';

const blocks: Block[] = ['Nora vio la tristesa en el muelle.', 'Después nadie dijo nada.'].map(
  (text, index) => ({ kind: 'paragraph', id: `b${index}`, runs: [{ text, marks: [] }] }) as unknown as Block,
);

let host: EditorHost | null = null;
const posted: FromEditor[] = [];
function open(): EditorHost {
  host?.destroy();
  posted.length = 0;
  document.body.innerHTML = '<div id="editor"></div>';
  host = createEditorHost(document.getElementById('editor') as HTMLElement, (message) => posted.push(message), 5);
  host.receive({ type: 'load', text: 1, blocks, verse: false });
  return host;
}
afterEach(() => {
  host?.destroy();
  host = null;
});
const rect = { x: 0, y: 0, width: 0, height: 0, top: 0, left: 0, right: 0, bottom: 0, toJSON: () => ({}) };
Range.prototype.getBoundingClientRect = () => rect as DOMRect;
Range.prototype.getClientRects = () => ({ length: 0, item: () => null, [Symbol.iterator]: function* () { /* none */ } }) as unknown as DOMRectList;
document.elementFromPoint = () => null;
// jsdom has no layout to scroll.
Element.prototype.scrollIntoView = () => undefined;

let request = 0;
function ask<K extends Question['kind']>(handle: EditorHost, question: Extract<Question, { kind: K }>): Extract<Answer, { kind: K }> {
  posted.length = 0;
  request += 1;
  handle.receive({ type: 'ask', request, question });
  const reply = posted.find((message) => message.type === 'answer');
  if (!reply || reply.type !== 'answer') throw new Error('no answer');
  return reply.answer as Extract<Answer, { kind: K }>;
}

/** What the check says of the first paragraph: the word «tristesa» is wrong. */
function marked(handle: EditorHost) {
  const { token, paragraphs } = ask(handle, { kind: 'spellParagraphs', whole: true });
  const first = paragraphs.find((paragraph) => paragraph.id === 'b0');
  const start = (first?.text ?? '').indexOf('tristesa');
  const shown = ask(handle, { kind: 'spellShow', token, whole: true, underlined: true, results: [{ id: 'b0', ranges: [{ start, end: start + 8, word: 'tristesa' }] }] });
  return { token, paragraphs, shown };
}

describe('the spelling check over the text', () => {
  it('tells the screen the whole text is new when a part is loaded, and that it moved when she types', () => {
    const handle = open();
    expect(posted).toContainEqual({ type: 'spellEdited', whole: true });
    posted.length = 0;
    handle.receive({ type: 'typeAtEnd', index: 1, text: ' despacio' });
    expect(posted).toContainEqual({ type: 'spellEdited', whole: false });
  });

  it('collects the paragraphs with their ids and text, and draws the ranges the engine marked', () => {
    const handle = open();
    const { paragraphs, shown } = marked(handle);
    expect(paragraphs.map((paragraph) => paragraph.id)).toEqual(['b0', 'b1']);
    expect(paragraphs[0]?.text).toBe('Nora vio la tristesa en el muelle.');
    expect(shown).toEqual({ kind: 'spellShow', drawn: true, count: 1, words: ['tristesa'] });
    const marks = [...document.querySelectorAll('.vv-spell')];
    expect(marks.map((mark) => mark.textContent)).toEqual(['tristesa']);
    expect(marks[0]?.getAttribute('data-spelling')).toBe('tristesa');
  });

  it('draws nothing from an answer to text that has moved on, and counts what is already marked', () => {
    const handle = open();
    const { token } = marked(handle);
    const { token: next } = ask(handle, { kind: 'spellParagraphs', whole: false });
    handle.receive({ type: 'typeAtEnd', index: 1, text: ' otra' });
    const late = ask(handle, { kind: 'spellShow', token: next, whole: false, underlined: true, results: [{ id: 'b1', ranges: [{ start: 0, end: 7, word: 'Después' }] }] });
    expect(late.drawn).toBe(false);
    expect(document.querySelectorAll('.vv-spell')).toHaveLength(1);
    const stale = ask(handle, { kind: 'spellShow', token, whole: false, underlined: true, results: [] });
    expect(stale.drawn).toBe(false);
  });

  it('opens the menu of a marked word when it is pressed, and not for a word that is not marked', () => {
    const handle = open();
    marked(handle);
    posted.length = 0;
    document.querySelector<HTMLElement>('.vv-spell')?.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true }));
    const menu = posted.find((message) => message.type === 'spellMenu');
    expect(menu?.type === 'spellMenu' && menu.target.word).toBe('tristesa');
    posted.length = 0;
    document.querySelector<HTMLElement>('.vv-prose p')?.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true }));
    expect(posted.some((message) => message.type === 'spellMenu')).toBe(false);
  });

  it('goes without underlines when the tree says so: the words stay counted, and pressing one opens nothing', () => {
    const handle = open();
    marked(handle);
    const { token } = ask(handle, { kind: 'spellParagraphs', whole: false });
    const shown = ask(handle, { kind: 'spellShow', token, whole: false, underlined: false, results: [] });
    expect(shown.words).toEqual(['tristesa']);
    expect(document.querySelector('.vv-spell')?.closest('.vv-no-underlines')).not.toBeNull();
    posted.length = 0;
    document.querySelector<HTMLElement>('.vv-spell')?.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true }));
    expect(posted.some((message) => message.type === 'spellMenu')).toBe(false);
    // «Ir a la falta» still opens it: she asked for that word.
    handle.receive({ type: 'spellGo', index: 0 });
    expect(posted.some((message) => message.type === 'spellMenu')).toBe(true);
  });

  it('lists where each marked word sits, and «Ir a la falta» opens the menu of the nth', () => {
    const handle = open();
    marked(handle);
    const { targets } = ask(handle, { kind: 'spellTargets' });
    expect(targets.map((target) => target.word)).toEqual(['tristesa']);
    posted.length = 0;
    handle.receive({ type: 'spellGo', index: 0 });
    const menu = posted.find((message) => message.type === 'spellMenu');
    expect(menu?.type === 'spellMenu' && menu.target.word).toBe('tristesa');
    posted.length = 0;
    handle.receive({ type: 'spellGo', index: 5 });
    expect(posted.some((message) => message.type === 'spellMenu')).toBe(false);
  });

  it('puts the suggestion in place of the word as an edit of her own, and refuses when the text has moved', () => {
    const handle = open();
    marked(handle);
    const [target] = ask(handle, { kind: 'spellTargets' }).targets;
    if (!target) throw new Error('no mark');
    const stale = ask(handle, { kind: 'spellReplace', target: { ...target, word: 'otra' }, text: 'tristeza' });
    expect(stale.done).toBe(false);
    posted.length = 0;
    expect(ask(handle, { kind: 'spellReplace', target, text: 'tristeza' }).done).toBe(true);
    expect(handle.editor.dom().textContent).toContain('Nora vio la tristeza en el muelle.');
    expect(document.querySelectorAll('.vv-spell')).toHaveLength(0);
    // It is her edit: the page sends the text to be saved.
    expect(posted.some((message) => message.type === 'edit')).toBe(true);
  });

  it('draws the marks away when the engine says nothing is marked in a whole check', () => {
    const handle = open();
    marked(handle);
    const { token } = ask(handle, { kind: 'spellParagraphs', whole: true });
    ask(handle, { kind: 'spellShow', token, whole: true, underlined: true, results: [] });
    expect(document.querySelectorAll('.vv-spell')).toHaveLength(0);
  });
});

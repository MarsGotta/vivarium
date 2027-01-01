/**
 * @jest-environment jsdom
 *
 * The review of the phone's editor, in jsdom behind the same host the WebView runs: the leaves of the comments the engine sent, the
 * names of the roots, the norm's underlines, the selection a comment is made on and the answers the screen asks for. The blocks and the
 * cards are the engine's own payloads for the fixture's part (`__tests__/payloads/review`); nothing here parses Markdown.
 */
import { readFileSync } from 'node:fs';
import path from 'node:path';

import type { Block, CommentCard, MentionMark, NormReport } from '../../../ui/src/engine/bindings';
import { createEditorHost, type EditorHost } from '../../editor-web/host';
import type { Answer, FromEditor } from '../../editor-web/protocol';
import cardsJson from '../payloads/review/comments.json';
import normJson from '../payloads/review/norm.json';

const cards = JSON.parse(JSON.stringify(cardsJson)) as CommentCard[];
const norm = JSON.parse(JSON.stringify(normJson)) as NormReport;

// The text of the fixture's part (`ch-08-nora/part-1.md`), as the engine's blocks hold it: ids `b0` onward.
const blocks: Block[] = [
  'Nora bajó del faro a oscuras y contó los escalones para no pensar. Eran ciento doce. Siempre habían sido ciento doce. Tomás la esperaba abajo con un farol y el pregón de La subasta doblado en el bolsillo.',
  '—Marta ya no barre el muelle —dijo Tomás—. Se fue el día dos.',
  'Nora asintió como si lo supiera. Nora sabía que Marta se había ido, o eso decía, y no quiso desmentirse delante de nadie.',
].map((text, index) => ({ kind: 'paragraph', id: `b${index}`, runs: [{ text, marks: [] }] }) as unknown as Block);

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

function answer(handle: EditorHost, question: Parameters<EditorHost['receive']>[0] & { type: 'ask' }): Answer {
  posted.length = 0;
  handle.receive(question);
  const reply = posted.find((message) => message.type === 'answer');
  if (!reply || reply.type !== 'answer') throw new Error('no answer');
  return reply.answer;
}

describe('the comments over the text', () => {
  it('draws a leaf over the words of every comment, and the one she is on lit', () => {
    const handle = open();
    handle.receive({ type: 'comments', cards, active: null });
    const leaves = [...document.querySelectorAll('.vv-leaf')].map((leaf) => leaf.textContent);
    expect(leaves).toEqual(expect.arrayContaining(['Se fue el día dos.', 'Nora asintió como si lo supiera.', 'contó los escalones para no pensar']));
    const id = cards[0]?.comment.id ?? '';
    handle.receive({ type: 'activate', id, reveal: false });
    expect(document.querySelectorAll('.vv-leaf-on')).toHaveLength(1);
    expect(document.querySelector('.vv-leaf-on')?.getAttribute('data-comment-id')).toBe(id);
    handle.receive({ type: 'activate', id: null, reveal: false });
    expect(document.querySelectorAll('.vv-leaf-on')).toHaveLength(0);
  });

  it('answers where the comments sit, to save them with the text she edited', () => {
    const handle = open();
    handle.receive({ type: 'comments', cards, active: null });
    const reply = answer(handle, { type: 'ask', request: 1, question: { kind: 'review' } });
    if (reply.kind !== 'review') throw new Error('not a review');
    expect(reply.review.placements.map((placement) => placement.id).sort()).toEqual(cards.map((card) => card.comment.id).sort());
    expect(reply.review.placements.every((placement) => placement.ranges.length === 1)).toBe(true);
    expect(reply.paragraphs).toBe(3);
  });

  it('sends the edits of a save with where the comments are', () => {
    const handle = open();
    handle.receive({ type: 'comments', cards, active: null });
    posted.length = 0;
    handle.receive({ type: 'request', request: 7 });
    const edits = posted.find((message) => message.type === 'edits');
    expect(edits && edits.type === 'edits' ? edits.review.placements.length : 0).toBe(3);
  });

  it('says which question it could not answer, so that the screen does not wait for it', () => {
    const handle = open();
    handle.editor.edits = () => {
      throw new Error('no text');
    };
    posted.length = 0;
    handle.receive({ type: 'request', request: 7 });
    expect(posted).toEqual([{ type: 'error', request: 7, message: 'no text' }]);
  });

  it('has no selection to comment on until she selects words', () => {
    const handle = open();
    const reply = answer(handle, { type: 'ask', request: 2, question: { kind: 'selection' } });
    expect(reply).toEqual({ kind: 'selection', selection: null });
  });

  it('takes the words a test selects as hers, and changes nothing of the text', () => {
    const handle = open();
    handle.receive({ type: 'selectText', index: 1, from: 1, to: 5 });
    const reply = answer(handle, { type: 'ask', request: 4, question: { kind: 'selection' } });
    expect(reply.kind === 'selection' ? reply.selection?.quote : null).toBe('Mart');
    expect(posted.some((message) => message.type === 'edit' || message.type === 'error')).toBe(false);
  });
});

describe('the names of the roots and the norm over the text', () => {
  it('draws the names the engine found as links, and asks for every paragraph to look for them', () => {
    const handle = open();
    const asked = answer(handle, { type: 'ask', request: 3, question: { kind: 'mentionBlocks' } });
    if (asked.kind !== 'mentionBlocks') throw new Error('not blocks');
    expect(asked.blocks.map((block) => block.blockId)).toEqual(['b0', 'b1', 'b2']);
    const text = asked.blocks[0]?.text ?? '';
    const start = text.indexOf('Tomás');
    const marks: MentionMark[] = [{ rootId: 'roots/characters/tomas.md', blockId: 'b0', start, end: start + 5 }];
    handle.receive({ type: 'mentions', marks });
    expect([...document.querySelectorAll('.vv-mention')].map((mention) => mention.textContent)).toEqual(['Tomás']);
  });

  it('underlines the slips of the check and brings the current one into view', () => {
    const handle = open();
    const slips = norm.slips.filter((slip) => slip.blockId === 'b1' || slip.blockId === 'b0');
    // The check read another part: the slips that name no block of this text draw nothing and break nothing.
    handle.receive({ type: 'norm', slips, current: slips[0] ?? null });
    handle.receive({ type: 'norm', slips: [], current: null });
    expect(document.querySelectorAll('.vv-norm')).toHaveLength(0);
  });

  it('marks the slip she is on without moving its line, with the Mac’s own rule (Revisar)', () => {
    const rule = (sheet: string) => /^\.vv-norm-current \{([^}]*)\}/m.exec(readFileSync(path.join(__dirname, '../..', sheet), 'utf8'))?.[1];
    expect(rule('editor-web/editor.css')).toBe(rule('../ui/src/styles/vivarium.css'));
  });

  it('E54: tells each slip in its sentence, and corrects all of them in one change that one undo takes back', () => {
    const handle = open();
    const dash = (blockId: string) => ({ blockId, kind: 'dash' as const, markStart: 0, markEnd: 1, pieces: [{ start: 0, end: 2, replacement: '—' }] });
    const dialogue = ['- Vamos —dijo Iris.', '- Ahora no.'].map((text, index) => ({ kind: 'paragraph', id: `b${index}`, runs: [{ text, marks: [] }] }) as unknown as Block);
    handle.receive({ type: 'load', text: 1, blocks: dialogue, verse: false });
    const slips = [dash('b0'), dash('b1')];
    const told = answer(handle, { type: 'ask', request: 8, question: { kind: 'normSteps', slips, guesses: {} } });
    if (told.kind !== 'normSteps') throw new Error('not steps');
    expect(told.slips.map((step) => step.passage.map((piece) => piece.kind))).toEqual([['del', 'add', 'same'], ['del', 'add', 'same']]);
    const before = document.querySelector('.ProseMirror')?.textContent;
    handle.receive({ type: 'applyNorm', slips, words: [] });
    expect(document.querySelector('.ProseMirror')?.textContent).toBe('—Vamos —dijo Iris.—Ahora no.');
    handle.editor.stepHistory(false);
    expect(document.querySelector('.ProseMirror')?.textContent).toBe(before);
  });

  it('puts the keyboard where the caret is when she dictates, and writes what is inserted', () => {
    const handle = open();
    handle.receive({ type: 'focusCaret' });
    handle.receive({ type: 'insert', text: 'Nora' });
    expect(posted.some((message) => message.type === 'error')).toBe(false);
  });
});

describe('«Insertar» and «Añadir a una raíz» in the page (P20, P21)', () => {
  const lines = () => [...document.querySelectorAll('.ProseMirror > *')].map((node) => node.textContent);
  const caret = (handle: EditorHost, index: number) => handle.receive({ type: 'typeAtEnd', index, text: '' });

  it('puts a scene break on a line of its own after the paragraph, and undo takes it back without touching her words', () => {
    const handle = open();
    caret(handle, 0);
    const before = lines();
    handle.receive({ type: 'block', id: 'scene' });
    // The break is the line `***` of the file, drawn as the rule that divides two scenes.
    expect(handle.editor.edits().filter((edit) => (edit as { text?: string }).text === '***')).toHaveLength(1);
    // The drawn rule says which scene starts below it.
    expect(lines().filter((line) => line !== '' && line !== 'Escena 2')).toEqual(before);
    handle.editor.stepHistory(false);
    handle.editor.stepHistory(false);
    expect(lines()).toEqual(before);
  });

  it('never turns the paragraph that holds words into another block: the block goes on a new line', () => {
    const handle = open();
    caret(handle, 1);
    const before = lines();
    handle.receive({ type: 'block', id: 'h2' });
    expect(lines().filter((line) => line !== '')).toEqual(before);
    expect(document.querySelectorAll('.ProseMirror > h2')).toHaveLength(1);
  });

  it('writes a link to the part she chose where the caret is', () => {
    const handle = open();
    caret(handle, 2);
    handle.receive({ type: 'link', label: 'Parte (II)', href: 'part-2.md' });
    expect(document.querySelector('.ProseMirror a')?.getAttribute('href')).toBe('part-2.md');
  });

  it('says when words are selected and when they no longer are', () => {
    const handle = open();
    posted.length = 0;
    handle.receive({ type: 'selectText', index: 0, from: 0, to: 4 });
    document.dispatchEvent(new Event('selectionchange'));
    expect(posted.filter((message) => message.type === 'selected')).toEqual([{ type: 'selected', words: true }]);
  });
});

describe('the drawn blocks on the phone', () => {
  const fence = (id: string, info: string, text: string) => ({ kind: 'rich', id, node: { type: 'code', info, text } }) as unknown as Block;
  const show = (text: string, info = 'grafica') => {
    const handle = open();
    handle.receive({ type: 'load', text: 1, blocks: [fence('f0', info, text)], verse: false });
    return handle;
  };
  const said = (selector: string) => [...document.querySelectorAll(selector)].map((element) => element.textContent);

  it('shows a chart and a form in their reading form, and leaves the words of the file as they are', () => {
    const text = 'tipo: barras\ntitulo: Mareas de Nora\ndatos:\n  Iris: 4\n  Theo: 2';
    const handle = show(text);
    expect(said('.vv-reading .vv-title')).toEqual(['Mareas de Nora']);
    expect(said('.vv-reading .vv-row')).toEqual(['Iris4', 'Theo2']);
    expect([...document.querySelectorAll<HTMLElement>('.vv-bar')].map((bar) => bar.style.width)).toEqual(['100%', '50%']);
    expect(handle.editor.edits()).toEqual([{ kind: 'rich', id: 'f0', node: { type: 'code', info: 'grafica', text } }]);
    show('Barco: Tidewater\nPuerto: Mareas', 'ficha');
    expect(said('.vv-reading .vv-row')).toEqual(['BarcoTidewater', 'PuertoMareas']);
    show('tipo: cifra\nvalor: 112\ntexto: escalones');
    expect(said('.vv-figure, .vv-caption')).toEqual(['112', 'escalones']);
  });

  it('keeps as its words a block it cannot show whole', () => {
    const unread = 'tipo: barras\ndatos:\n  Iris: muchas';
    show(unread);
    expect(said('.vv-words')).toEqual([unread]);
    show('flowchart LR\n  Nora --> Iris', 'mermaid');
    expect(said('.vv-drawn pre')).toEqual(['flowchart LR\n  Nora --> Iris']);
  });
});

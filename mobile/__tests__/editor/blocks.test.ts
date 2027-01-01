/**
 * @jest-environment jsdom
 *
 * E155, E158, E166: a block she holds says whether it goes out when the work is published, and verse keeps its lines. The text
 * is from an invented bread guide.
 */
import type { Editor } from '../../../ui/node_modules/@tiptap/core';
import { type BlockRange, duplicateBlocks, moveBlocks, removeBlocks } from '../../../ui/src/editor/block-ops';
import type { Block } from '../../../ui/src/engine/bindings';
import { actOnBlock, heldBlock, watchHold, HOLD_MS } from '../../editor-web/blocks';
import { createEditorHost, type EditorHost } from '../../editor-web/host';
import type { FromEditor } from '../../editor-web/protocol';

const blocks: Block[] = ['La masa reposa una noche.', 'Preguntar al molinero.'].map(
  (text, index) => ({ kind: 'paragraph', id: `b${index}`, runs: [{ text, marks: [] }] }) as unknown as Block,
);

let host: EditorHost | null = null;
const posted: FromEditor[] = [];

function open(verse = false): EditorHost {
  posted.length = 0;
  document.body.innerHTML = '<div id="editor"></div>';
  host = createEditorHost(document.getElementById('editor') as HTMLElement, (message) => posted.push(message), 5);
  host.receive({ type: 'load', text: 1, blocks, verse });
  host.receive({ type: 'release', part: true, textOnly: true, dash: false });
  return host;
}

afterEach(() => {
  host?.destroy();
  host = null;
  jest.useRealTimers();
});

Element.prototype.scrollIntoView = () => undefined;

describe('the block she holds', () => {
  it('E155 · keeps it for her alone and lets it out again, on that block only', () => {
    const { editor } = open();
    expect(heldBlock(editor, 1, true)?.release).toBe('out');
    actOnBlock(editor, 'release', 1, true);
    expect(heldBlock(editor, 1, true)?.release).toBe('onlyMe');
    expect(heldBlock(editor, 0, true)?.release).toBe('out');
    expect(document.querySelector('.vv-work')?.getAttribute('data-work')).toContain('Solo para mí');
    actOnBlock(editor, 'release', 1, true);
    expect(heldBlock(editor, 1, true)?.release).toBe('out');
  });

  it('E166 · asks for the menu after a still press, and never while she scrolls', () => {
    jest.useFakeTimers();
    document.body.innerHTML = '<div id="text"><p>uno</p><p>dos</p></div>';
    const dom = document.getElementById('text') as HTMLElement;
    const held: number[] = [];
    watchHold(dom, (index) => held.push(index));
    const touch = (type: string, x: number) => {
      const event = new Event(type, { bubbles: true });
      Object.assign(event, { touches: [{ clientX: x, clientY: 0 }] });
      dom.children[1]?.dispatchEvent(event);
    };
    touch('touchstart', 0);
    touch('touchmove', 40);
    jest.advanceTimersByTime(HOLD_MS);
    expect(held).toEqual([]);
    touch('touchstart', 0);
    jest.advanceTimersByTime(HOLD_MS);
    expect(held).toEqual([1]);
  });

  it('E158 · reads a verse text line by line', () => {
    open(true);
    expect(document.querySelector('.vv-prose.vv-verse, .vv-verse')).not.toBeNull();
  });
});

/** The phone's page has no scenes and no menu of blocks: the keys are the only way to take a change of scene out. */
describe('the keys beside a change of scene', () => {
  const parted = [
    { kind: 'paragraph', id: 'b0', runs: [{ text: 'La masa reposa.', marks: [] }] },
    { kind: 'fixed', id: 'b1', text: '***', rule: true },
    { kind: 'paragraph', id: 'b2', runs: [{ text: 'El horno espera.', marks: [] }] },
  ] as unknown as Block[];

  it.each([['Backspace under it', 'Backspace', 'start', 2], ['Delete over it', 'Delete', 'end', 0]] as const)('takes it out with %s', (_way, key, edge, index) => {
    document.body.innerHTML = '<div id="editor"></div>';
    host = createEditorHost(document.getElementById('editor') as HTMLElement, (message) => posted.push(message), 5);
    host.receive({ type: 'load', text: 1, blocks: parted, verse: false });
    const { editor } = host.editor.dom() as unknown as { editor: Editor };
    let pos = 0;
    for (let at = 0; at < index; at += 1) pos += editor.state.doc.child(at).nodeSize;
    editor.commands.setTextSelection(edge === 'start' ? pos + 1 : pos + editor.state.doc.child(index).nodeSize - 1);
    editor.view.someProp('handleKeyDown', (handle) => handle(editor.view, new KeyboardEvent('keydown', { key })));
    expect(editor.state.doc.textContent).toBe('La masa reposa.El horno espera.');
    expect(editor.state.doc.childCount).toBe(2);
  });

  // A mark over a row is shown as the line it is: left behind, it would keep back the paragraph that comes after.
  it.each([
    ['Backspace', (editor: Editor) => {
      let pos = 0;
      for (let at = 0; at < 3; at += 1) pos += editor.state.doc.child(at).nodeSize;
      editor.commands.setTextSelection(pos + 1);
      editor.view.someProp('handleKeyDown', (handle) => handle(editor.view, new KeyboardEvent('keydown', { key: 'Backspace' })));
    }],
    ['the menu', () => actOnBlock(host!.editor, 'remove', 2, true)],
  ] as const)('takes the mark over it with %s', (_way, take) => {
    const [before, row, after] = parted;
    const mark = { kind: 'fixed', id: 'm1', text: '<!-- vivarium: only-me -->', rule: false } as unknown as Block;
    document.body.innerHTML = '<div id="editor"></div>';
    host = createEditorHost(document.getElementById('editor') as HTMLElement, (message) => posted.push(message), 5);
    host.receive({ type: 'load', text: 1, blocks: [before!, mark, row!, after!], verse: false });
    const { editor } = host.editor.dom() as unknown as { editor: Editor };
    take(editor);
    expect(editor.state.doc.content.content.map((node) => node.textContent)).toEqual(['La masa reposa.', 'El horno espera.']);
  });
});

/** With its scene's marker on the next line a row takes no mark: the line in sight over it speaks of the text after it. */
describe('a mark that waits past a change of scene', () => {
  const MARK = '<!-- vivarium: only-me -->';
  const ROW = '* * *';
  const paragraph = (id: string, text: string) => ({ kind: 'paragraph', id, runs: [{ text, marks: [] }] });
  const waiting = [
    paragraph('b0', 'La masa reposa.'),
    { kind: 'fixed', id: 'm1', text: MARK, rule: false },
    { kind: 'fixed', id: 'r2', text: `${ROW}\n<!-- scene: bbb222 -->`, rule: true },
    paragraph('b3', 'La receta de la abuela.'),
  ] as unknown as Block[];
  const [KEPT, SECRET] = ['La masa reposa.', 'La receta de la abuela.'];

  function load(): Editor {
    document.body.innerHTML = '<div id="editor"></div>';
    host = createEditorHost(document.getElementById('editor') as HTMLElement, (message) => posted.push(message), 5);
    host.receive({ type: 'load', text: 1, blocks: waiting, verse: false });
    return (host.editor.dom() as unknown as { editor: Editor }).editor;
  }

  const shown = (editor: Editor) =>
    editor.state.doc.content.content.map((node) => (node.type.name === 'fixedBlock' ? String(node.attrs['text']).split('\n')[0] : node.textContent));

  function after(change: (editor: Editor) => ReturnType<typeof moveBlocks> | undefined): (string | undefined)[] {
    const editor = load();
    const tr = change(editor);
    if (tr) editor.view.dispatch(tr);
    return shown(editor);
  }

  const at = (index: number): BlockRange => ({ from: index, to: index });

  it('stays where it is when the row is taken out, by key or from the menu', () => {
    const editor = load();
    let pos = 0;
    for (let index = 0; index < 3; index += 1) pos += editor.state.doc.child(index).nodeSize;
    editor.commands.setTextSelection(pos + 1);
    editor.view.someProp('handleKeyDown', (handle) => handle(editor.view, new KeyboardEvent('keydown', { key: 'Backspace' })));
    expect(shown(editor)).toEqual([KEPT, MARK, SECRET]);
    const again = load();
    actOnBlock(host!.editor, 'remove', 2, true);
    expect(shown(again)).toEqual([KEPT, MARK, SECRET]);
  });

  it('leaves with the text it speaks of, past the row', () => {
    expect(after((editor) => removeBlocks(editor.state, at(3)))).toEqual([KEPT, ROW]);
  });

  it('is not taken by the copy of the row, and the copy of the text takes one', () => {
    expect(after((editor) => duplicateBlocks(editor.state, at(2))?.tr)).toEqual([KEPT, ROW, MARK, ROW, SECRET]);
    expect(after((editor) => duplicateBlocks(editor.state, at(3))?.tr)).toEqual([KEPT, MARK, ROW, SECRET, MARK, SECRET]);
  });

  it('is not taken by the copy of the row when both are copied with the text', () => {
    const copy = after((editor) => duplicateBlocks(editor.state, { from: 1, to: 3 })?.tr);
    expect(copy).toEqual([KEPT, MARK, ROW, SECRET, ROW, MARK, SECRET]);
    expect(duplicateBlocks(load().state, { from: 2, to: 3 })?.range).toEqual({ from: 4, to: 6 });
  });

  it('goes where its text is moved, and nothing moved comes between them', () => {
    expect(after((editor) => moveBlocks(editor.state, at(3), 2))).toEqual([KEPT, MARK, SECRET, ROW]);
    expect(after((editor) => moveBlocks(editor.state, at(3), 0))).toEqual([MARK, SECRET, KEPT, ROW]);
    // Down past the mark, or dropped under the row: after the text the mark speaks of.
    for (const to of [2, 3]) expect(after((editor) => moveBlocks(editor.state, at(0), to))).toEqual([MARK, ROW, SECRET, KEPT]);
  });

  it('lets the row move on its own, which takes no mark', () => {
    expect(after((editor) => moveBlocks(editor.state, at(2), 0))).toEqual([ROW, KEPT, MARK, SECRET]);
    expect(after((editor) => moveBlocks(editor.state, at(2), 4))).toEqual([KEPT, MARK, SECRET, ROW]);
  });
});

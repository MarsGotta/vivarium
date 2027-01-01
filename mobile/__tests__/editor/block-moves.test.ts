/**
 * @jest-environment jsdom
 *
 * E155, E156: a block moved up with its «Solo para mí» line in sight over it goes past the block above, and takes the line. The
 * phone has no handles, so the desktop's editor is built here with them. The text is from an invented bread guide.
 */
import type { Editor } from '../../../ui/node_modules/@tiptap/core';

import { patchBlocks, selectedRange } from '../../../ui/src/editor/block-state';
import { ProseEditor } from '../../../ui/src/editor/prose-editor';
import type { Block } from '../../../ui/src/engine/bindings';

const MARK = '<!-- vivarium: only-me -->';
const ROW = '* * *';
const paragraph = (id: string, text: string) => ({ kind: 'paragraph', id, runs: [{ text, marks: [] }] });
const fixed = (id: string, text: string, rule = false) => ({ kind: 'fixed', id, text, rule });

let prose: ProseEditor | null = null;

afterEach(() => {
  prose?.destroy();
  prose = null;
});

Element.prototype.scrollIntoView = () => undefined;

function open(blocks: unknown[]): Editor {
  document.body.innerHTML = '<div id="editor"></div>';
  const none = () => undefined;
  prose = new ProseEditor({
    element: document.getElementById('editor') as HTMLElement,
    label: 'Texto',
    placeholder: '',
    onEdit: none,
    onSelection: none,
    onComment: none,
    mentionsChanged: none,
  });
  prose.load(blocks as Block[]);
  return (prose.dom() as unknown as { editor: Editor }).editor;
}

const shown = (editor: Editor) =>
  editor.state.doc.content.content.map((node) => (node.type.name === 'fixedBlock' ? String(node.attrs['text']).split('\n')[0] : node.textContent));

/** Option and the up arrow, with the block at `index` held whole. */
function up(editor: Editor, index?: number): void {
  if (index !== undefined) patchBlocks(editor.view, { anchor: index, head: index, selected: true });
  editor.view.someProp('handleKeyDown', (handle) => handle(editor.view, new KeyboardEvent('keydown', { key: 'ArrowUp', altKey: true })));
}

describe('moving up a block with its mark in sight', () => {
  it('goes past the block above, as often as it is pressed', () => {
    const editor = open([paragraph('b0', 'La masa reposa.'), paragraph('b1', 'El horno espera.'), fixed('m2', MARK), fixed('b3', '## Nota ##')]);
    up(editor, 3);
    expect(shown(editor)).toEqual(['La masa reposa.', MARK, '## Nota ##', 'El horno espera.']);
    expect(selectedRange(editor.state)).toEqual({ from: 2, to: 2 });
    up(editor);
    expect(shown(editor)).toEqual([MARK, '## Nota ##', 'La masa reposa.', 'El horno espera.']);
    up(editor);
    expect(shown(editor)).toEqual([MARK, '## Nota ##', 'La masa reposa.', 'El horno espera.']);
  });

  it('goes past a change of scene that stands between the mark and its block', () => {
    const scene = fixed('r2', `${ROW}\n<!-- scene: bbb222 -->`, true);
    const editor = open([paragraph('b0', 'La masa reposa.'), fixed('m1', MARK), scene, fixed('b3', '## Nota ##')]);
    up(editor, 3);
    expect(shown(editor)).toEqual(['La masa reposa.', MARK, '## Nota ##', ROW]);
  });
});

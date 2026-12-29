/**
 * @jest-environment jsdom
 *
 * E155, E158, E166: a block she holds says whether it goes out when the work is published, and verse keeps its lines. The text
 * is from an invented bread guide.
 */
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
  host.receive({ type: 'load', blocks, verse });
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

/**
 * @jest-environment jsdom
 *
 * E98, E91: the result of the search she opened on the phone is marked over the text of the editor, at the place the engine
 * said, and the mark is no edit: nothing is sent to be saved.
 */
import type { Block } from '../../../ui/src/engine/bindings';
import { createEditorHost, type EditorHost } from '../../editor-web/host';
import type { FromEditor } from '../../editor-web/protocol';

const blocks: Block[] = ['Nora left the radio on.', 'Iris turned the radio off.'].map(
  (text, index) => ({ kind: 'paragraph', id: `b${index}`, runs: [{ text, marks: [] }] }) as unknown as Block,
);

let host: EditorHost | null = null;
const posted: FromEditor[] = [];

function open(): EditorHost {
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

Element.prototype.scrollIntoView = () => undefined;

const marked = () => [...document.querySelectorAll('.vv-hit')].map((one) => [one.textContent, one.closest('p')?.textContent]);
const radio = (text: string) => ({ text, matches: [{ start: text.indexOf('radio'), end: text.indexOf('radio') + 5 }] });

describe('the words of a search result over the text', () => {
  it('marks the word in the sentence that was found, and takes the mark away', () => {
    const handle = open();
    handle.receive({ type: 'found', mark: { ...radio('Iris turned the radio off.'), block: { index: 1, offset: 0 } } });
    expect(marked()).toEqual([['radio', 'Iris turned the radio off.']]);

    handle.receive({ type: 'found', mark: null });
    expect(marked()).toEqual([]);
  });

  it('changes nothing of the text and asks for no save', async () => {
    const handle = open();
    posted.length = 0;
    handle.receive({ type: 'found', mark: { ...radio('Nora left the radio on.'), block: null } });
    await new Promise((done) => setTimeout(done, 30));
    expect(posted.filter((message) => message.type === 'edit' || message.type === 'edits' || message.type === 'error')).toEqual([]);
    expect(handle.editor.typedCount()).toBe(0);
  });

  it('marks nothing when the sentence is no longer written', () => {
    const handle = open();
    handle.receive({ type: 'found', mark: { ...radio('Lena sold the radio.'), block: null } });
    expect(marked()).toEqual([]);
  });
});

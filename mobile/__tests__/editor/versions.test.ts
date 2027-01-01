/**
 * @jest-environment jsdom
 *
 * E124: the two versions of a passage drawn in the phone's page, where the passage is. The boxes are no edit, what she presses
 * goes back to the screen, and a text that does not hold what a box says gets none.
 */
import type { Block } from '../../../ui/src/engine/bindings';
import { createEditorHost, type EditorHost } from '../../editor-web/host';
import type { FromEditor, ToEditor } from '../../editor-web/protocol';

const paragraph = (text: string, id: string) => ({ kind: 'paragraph', id, runs: [{ text, marks: [] }] }) as unknown as Block;
const blocks = ['Nora left the radio on.', 'Iris shut the door.'].map((text, index) => paragraph(text, `b${index}`));
const words = { pick: 'Seguir con esta', both: 'Dejar las dos', later: 'Decidirlo después' };
const versions = (held: string): ToEditor => ({
  type: 'versions',
  words,
  places: [{ from: 0, to: 1, held: 0, boxes: [{ name: 'Este iPhone', icon: 'smartphone', when: 'hoy', none: 'Aquí no está este pasaje.', blocks: [paragraph(held, 'x')] }, { name: 'Mac', icon: 'laptop', when: 'ayer', none: 'Aquí no está este pasaje.', blocks: [paragraph('Nora switched the radio off.', 'y')] }] }],
});

Element.prototype.scrollIntoView = () => undefined;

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

const names = () => [...document.querySelectorAll('.vv-versions-head > b')].map((one) => one.textContent);
const press = (label: string) => [...document.querySelectorAll('button')].find((one) => one.textContent === label)?.click();

describe('two versions of a passage in the text', () => {
  it('E124 · draws both with their device, asks for no save and takes them away', async () => {
    const handle = open();
    posted.length = 0;
    handle.receive(versions('Nora left the radio on.'));
    expect(names()).toEqual(['Este iPhone', 'Mac']);
    await new Promise((done) => setTimeout(done, 30));
    expect(posted.filter((message) => message.type === 'edits' || message.type === 'error')).toEqual([]);
    handle.receive({ type: 'versions', places: [], words });
    expect(names()).toEqual([]);
  });

  it('E124 · what she presses goes back to the screen', () => {
    open().receive(versions('Nora left the radio on.'));
    press('Seguir con esta');
    press('Decidirlo después');
    expect(posted.filter((message) => message.type === 'version')).toEqual([{ type: 'version', choice: 'first' }, { type: 'version', choice: 'later' }]);
  });

  it('E124 · a text that does not hold what the box says is left as it is', () => {
    open().receive(versions('Nora left the radio off.'));
    expect(names()).toEqual([]);
    expect(posted).toContainEqual({ type: 'version', choice: 'refused' });
  });

  it('E124 · a version without the passage says it is not there, and can still be chosen', () => {
    const message = versions('Nora left the radio on.') as Extract<ToEditor, { type: 'versions' }>;
    const [place] = message.places;
    const [own, other] = place!.boxes;
    open().receive({ ...message, places: [{ ...place!, boxes: [own, { ...other, blocks: [] }] }] });
    expect(document.querySelector('.vv-versions-none')?.textContent).toBe('Aquí no está este pasaje.');
    expect([...document.querySelectorAll('button')].filter((one) => one.textContent === 'Seguir con esta')).toHaveLength(2);
  });
});

// A note in the page (E101, E105): its title and its words, or the messages of a kept conversation under who said them, with
// no sign of Markdown, each change told as it is made.
import { createNoteHost } from '../../editor-web/note-host';
import type { FromEditor, NotePlace, NoteShown } from '../../editor-web/protocol';
import type { Block } from '../../src/platform/blocks';

const run = (text: string, bold = false) => ({ text, bold, italic: false, strike: false, code: false, link: null });
const paragraph = (id: string, ...runs: ReturnType<typeof run>[]): Block => ({ kind: 'paragraph', id, runs });
const place = (speaker: string | null, blocks: Block[], mine = false, first = 0): NotePlace => ({ speaker, mine, proposal: false, first, base: blocks, held: blocks });
const labels = { title: 'Título', text: 'Nota', placeholder: 'Escribe lo que quieras. Se guarda solo.', question: 'Tu pregunta', answer: 'La respuesta' };
const note = (places: NotePlace[], more: Partial<NoteShown> = {}): NoteShown => ({ title: 'El faro', places, labels, startTitle: false, scale: 1, ...more });

const drawn = (shown: NoteShown) => {
  document.body.innerHTML = '<div id="editor"></div>';
  const posted: FromEditor[] = [];
  const root = document.getElementById('editor')!;
  const host = createNoteHost(root, (message) => posted.push(message));
  host.receive({ type: 'note', note: shown });
  return { host, root, posted };
};

it('draws a kept conversation with who speaks before each message and no sign of Markdown', () => {
  const { root, host } = drawn(note([place('Tú', [paragraph('b0', run('¿Quién enciende el faro?'))], true), place('Claude', [paragraph('b0', run('Lo enciende '), run('Nora', true), run('.'))])]));
  expect([...root.querySelectorAll('.vv-speaker')].map((one) => one.textContent)).toEqual(['Tú', 'Claude']);
  expect(root.textContent).toContain('Lo enciende Nora.');
  expect(root.textContent).not.toMatch(/\*\*|>/);
  expect(host.editors[1]!.dom().getAttribute('aria-label')).toBe('Claude, La respuesta');
  host.destroy();
});

it('tells the title and each place as she changes them', () => {
  const { root, host, posted } = drawn(note([place(null, [paragraph('b0', run('Siete barcas.'))])]));
  const title = root.querySelector('textarea')!;
  title.value = 'Barcas';
  title.dispatchEvent(new Event('input'));
  host.receive({ type: 'insert', text: 'Ocho. ' });
  expect(posted).toContainEqual({ type: 'noteTitle', title: 'Barcas' });
  const edit = posted.find((one) => one.type === 'noteEdit');
  expect(edit).toMatchObject({ type: 'noteEdit', at: 0 });
  expect(JSON.stringify(edit)).toContain('Ocho.');
  host.destroy();
});

it('tells a change of scene as one, so that a note given back is drawn as she left it', () => {
  const breaks = ['***', '- - -', '***\n<!-- scene: noche -->'];
  const blocks = [paragraph('b0', run('Siete barcas.')), ...breaks.map((text, at): Block => ({ kind: 'fixed', id: `f${at}`, text, rule: true })), { kind: 'fixed', id: 'f9', text: '<!-- una nota -->', rule: false } as Block];
  const { root, host, posted } = drawn(note([place(null, blocks)]));
  const lines = root.querySelectorAll('hr, .vv-scene').length;
  host.receive({ type: 'insert', text: 'Ocho. ' });
  const told = posted.find((one): one is Extract<FromEditor, { type: 'noteEdit' }> => one.type === 'noteEdit')!;
  expect(told.held.slice(1)).toEqual(blocks.slice(1));
  host.destroy();
  const again = drawn(note([{ ...place(null, blocks), held: told.held }]));
  expect(again.root.querySelectorAll('hr, .vv-scene').length).toBe(lines);
  again.host.destroy();
});

it('says under the title that her words are not saved, with the way to try again', () => {
  const { root, host, posted } = drawn(note([place(null, [])]));
  host.receive({ type: 'failed', failure: { text: 'No se ha podido guardar. Lo escrito sigue aquí.', retry: 'Volver a intentarlo' } });
  expect(root.querySelector('[role="alert"]')!.textContent).toContain('Lo escrito sigue aquí.');
  root.querySelector('button')!.click();
  expect(posted).toContainEqual({ type: 'retry' });
  host.receive({ type: 'failed', failure: null });
  expect((root.querySelector('.vv-failed') as HTMLElement).hidden).toBe(true);
  host.destroy();
});

it('marks a result in the message the search saw it in, also when another says the same', () => {
  const { root, host } = drawn(note([place('Tú', [paragraph('b0', run('Zarpan hoy.'))], true, 1), place('Claude', [paragraph('b0', run('Sí.')), paragraph('b1', run('Zarpan hoy.')), paragraph('b2', run('Zarpan hoy.'))], false, 3)]));
  const marked = () => [...root.querySelectorAll('.vv-place')].map((one) => [...one.querySelectorAll('p')].map((line) => line.querySelectorAll('.vv-hit').length));
  const found = (index: number) => host.receive({ type: 'found', mark: { text: 'Zarpan hoy.', matches: [{ start: 0, end: 6 }], block: { index, offset: 0 } } });
  found(1);
  expect(marked()).toEqual([[1], [0, 0, 0]]);
  found(4);
  expect(marked()).toEqual([[0], [0, 1, 0]]);
  found(5);
  expect(marked()).toEqual([[0], [0, 0, 1]]);
  // The message it was in no longer says it: the first that does.
  found(3);
  host.receive({ type: 'found', mark: null });
  expect(marked()).toEqual([[0], [0, 0, 0]]);
  host.destroy();
});

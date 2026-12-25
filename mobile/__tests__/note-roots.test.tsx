// «Añadir a una raíz» from a note not written yet: the addition is told the name its first save gives the file, and a note that
// cannot be saved is said.
import renderer, { act } from 'react-test-renderer';

import { NoteStore, type NoteBridge } from '../src/lib/note-store';

const ID = 'notebook/notes/el-faro.md';
const paragraph = (text: string) => ({ kind: 'paragraph' as const, id: 'b0', runs: [{ text, bold: false, italic: false, strike: false, code: false, link: null }] });
let mockBroken = false;
const mockSources: { document: string; words: string }[] = [];
const mockSpace = {
  roots: () => '{"types":[],"roots":[]}',
  additionOptions: (_work: string, source: string) => {
    mockSources.push(JSON.parse(source) as { document: string; words: string });
    return JSON.stringify({ roots: [], near: [], recent: [], source: 'El faro', draft: false, saved: null, occurrences: 1 });
  },
};
const bridge = {
  createNotePage: () => {
    if (mockBroken) throw new Error('disk');
    return JSON.stringify({ entry: { id: ID, revision: 'r1', kind: 'note', title: 'El faro', date: '2026-12-20', edited: null }, source: 'x', title: 'El faro', parts: [{ speaker: null, mine: true, proposal: false, first: 0, blocks: [paragraph('Theo miente.')] }] });
  },
} as unknown as NoteBridge;

jest.mock('../src/lib/held-notes', () => ({ readHeldNotes: () => [], writeHeldNotes: () => undefined }));
jest.mock('../src/lib/space-context', () => ({ useSpace: () => ({ space: mockSpace, reload: () => undefined }) }));
jest.mock('../src/screens/Roots', () => ({ openRoot: () => undefined }));
jest.mock('expo-router', () => ({ router: { navigate: jest.fn() } }));

// eslint-disable-next-line @typescript-eslint/no-require-imports
const { useNoteRoots } = require('../src/notes/note-roots') as typeof import('../src/notes/note-roots');

async function add() {
  const store = new NoteStore();
  store.bind(bridge);
  const key = store.begin('mareas');
  store.typed('mareas', key, 0, [paragraph('Theo miente.')], [paragraph('Theo miente.')]);
  let roots!: ReturnType<typeof useNoteRoots>;
  function Pane() {
    roots = useNoteRoots(store.note('mareas', key)!, store);
    return null;
  }
  act(() => void renderer.create(<Pane />));
  await act(async () => roots.open('Theo miente.'));
  return roots.ctl;
}

beforeEach(() => {
  jest.useFakeTimers();
  mockBroken = false;
  mockSources.length = 0;
});

it('adds from a new note under the name its file has just been given', async () => {
  const ctl = await add();
  expect(mockSources).toEqual([expect.objectContaining({ document: ID, words: 'Theo miente.' })]);
  expect(ctl.asked?.step.name).toBe('choose');
});

it('says so when the note cannot be saved, and asks for nothing', async () => {
  mockBroken = true;
  const ctl = await add();
  expect(mockSources).toEqual([]);
  expect(ctl.toast?.text).toBeTruthy();
});

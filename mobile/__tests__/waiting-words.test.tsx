// What she wrote and no file has yet is said on every other screen, with the way to it: the words of a part, the text of a root and a
// note another program changed.
import { Clipboard } from 'react-native';
import renderer, { act } from 'react-test-renderer';

import type { Part } from '../src/space/part';

let mockSegments = ['(shell)', 'mapa'];
let mockParams: { work?: string; part?: string; root?: string } = {};
const mockPush = jest.fn();
const mockChoose = jest.fn();
jest.mock('expo-file-system', () => require('../jest/files-fake').files);
jest.mock('../src/platform/record', () => ({ gaveUp: () => undefined }));
jest.mock('expo-router', () => ({ router: { push: (to: object) => mockPush(to) }, useSegments: () => mockSegments, useGlobalSearchParams: () => mockParams }));
const mockReading = { works: [], views: { mareas: { nodes: [{ id: 'noche', label: 'Capítulo 3' }, { id: 'noche/a.md', label: 'Parte (I)', parentId: 'noche' }] } } };
const mockGone = 'roots/characters/theo.md';
const mockVoice = { blocked: false, kinds: [{ id: 'narrative', items: [{ name: 'Frases cortas.' }] }] };
const mockSpace = {
  linkedSpace: () => 'el-mac',
  voice: () => JSON.stringify(mockVoice),
  root: (_work: string, root: string) => {
    if (root === mockGone) throw new Error('not found');
    return JSON.stringify({ summary: { id: root, name: 'Nora' } });
  },
};
jest.mock('../src/space/space-context', () => ({ useSpace: () => ({ space: mockSpace, reading: mockReading, choose: mockChoose }) }));
jest.mock('../src/features/phone/use-sync', () => ({ useSync: () => ({}) }));
jest.mock('../src/features/writing/write-parts', () => ({ useKeyboard: () => ({ shown: false, height: 0 }) }));
jest.mock('../src/ui/Icon', () => ({ Icon: () => null }));

const { dropWords, holdWords } = require('../src/space/held-words') as typeof import('../src/space/held-words');
const { dropText, holdText } = require('../src/space/held-root-text') as typeof import('../src/space/held-root-text');
const { dropField, heldField, holdField } = require('../src/space/held-voice') as typeof import('../src/space/held-voice');
const { noteStore } = require('../src/features/notebook/note-store') as typeof import('../src/features/notebook/note-store');
const { WaitingWords } = require('../src/features/writing/WaitingWords') as typeof import('../src/features/writing/WaitingWords');

const place = (part: string, space: string | null = 'el-mac') => ({ space, work: 'mareas', part });
const hold = (part: string, label = part, space: string | null = 'el-mac') => act(() => void holdWords({ ...place(part, space), as: { label } as Part, kept: false }));
let tree: renderer.ReactTestRenderer;
const said = () => JSON.stringify(tree.toJSON());
const press = (testID: string) => act(() => tree.root.findAll((one) => one.props.testID === testID && typeof one.props.onPress === 'function')[0]!.props.onPress());
/** She goes to another screen. */
function go(route: string, params: typeof mockParams = {}) {
  mockSegments = ['(shell)', route];
  mockParams = params;
  act(() => tree.update(<WaitingWords />));
}

const root = { space: 'el-mac', work: 'mareas', root: 'nora' };
const holdRootText = () => act(() => void holdText({ ...root, revision: 'r1', base: [], blocks: [], edits: [] }));
const voice = { space: 'el-mac', field: 'narrative/declared' };
const ofTrait = (name: string) => ({ space: 'el-mac', field: `narrative/${name}/how` });
const holdTrait = (name: string, text: string) => act(() => void holdField({ ...ofTrait(name), text, over: '' }));
const gone = { ...root, root: 'roots/characters/theo.md' };
const paragraph = (text: string) => ({ kind: 'paragraph' as const, id: text, runs: [{ text, bold: false, italic: false, strike: false, code: false, link: null }] });
const holdGoneText = () => act(() => void holdText({ ...gone, revision: 'r1', base: [], blocks: [paragraph('Theo vuelve al faro.'), paragraph('Iris lo espera.')], edits: [] }));

/** She writes in a note whose file another program changed meanwhile. */
function writeOverAnotherProgram() {
  const entry = { id: 'notes/faro.md', revision: 'r1', kind: 'note', title: 'El faro', date: null, edited: null };
  const bridge = {
    linkedSpace: () => 'el-mac',
    readNote: () => JSON.stringify({ entry, source: 'x', title: entry.title, parts: [{ speaker: null, mine: true, proposal: false, first: 0, blocks: [] }] }),
    saveNote: () => 'null',
    keepBothNotes: () => undefined,
    createNotePage: () => '',
    removeNote: () => undefined,
  };
  act(() => {
    noteStore.bind(bridge);
    noteStore.open('mareas', entry.id);
    noteStore.titled('mareas', entry.id, 'El faro viejo');
    noteStore.flush('mareas', entry.id);
  });
}

beforeEach(() => {
  for (const part of ['noche/a.md', 'zeed.md']) dropWords(place(part));
  dropText(root);
  dropText(gone);
  dropField(voice);
  dropField(ofTrait('Frases cortas.'));
  dropField(ofTrait('Ritmo lento'));
  noteStore.forget();
  mockChoose.mockClear();
  mockPush.mockClear();
  mockSegments = ['(shell)', 'mapa'];
  mockParams = {};
  act(() => void (tree = renderer.create(<WaitingWords />)));
});
afterEach(() => act(() => tree.unmount()));

it('says which text waits, with its place in the work, and opens it', () => {
  expect(tree.toJSON()).toBeNull();
  hold('noche/a.md');
  expect(said()).toContain('Hay texto sin guardar');
  expect(said()).toContain('Capítulo 3 · Parte (I)');
  press('waiting-noche/a.md');
  expect(mockPush).toHaveBeenCalledWith({ pathname: '/escribir', params: { work: 'mareas', part: 'noche/a.md', title: 'Capítulo 3 · Parte (I)' } });
});

it('calls a document as she knows it, and says nothing of what was written in another space', () => {
  hold('zeed.md', 'Semilla');
  hold('noche/a.md', 'Parte (I)', 'otro');
  expect(said()).toContain('Semilla');
  expect(said()).not.toContain('Parte (I)');
});

it('says also what was written before the device met a Mac', () => {
  hold('zeed.md', 'Semilla', null);
  expect(said()).toContain('Semilla');
});

it('says nothing over the part itself, nor once its file has it', () => {
  hold('noche/a.md');
  go('escribir', { work: 'mareas', part: 'noche/a.md' });
  expect(tree.toJSON()).toBeNull();
  go('escribir', { work: 'mareas', part: 'noche/b.md' });
  expect(said()).toContain('Parte (I)');
  act(() => dropWords(place('noche/a.md')));
  expect(tree.toJSON()).toBeNull();
});

it('goes when she closes it, until she has been in the part and leaves it still unsaved', () => {
  hold('noche/a.md');
  press('waiting-words-close');
  expect(tree.toJSON()).toBeNull();
  hold('noche/a.md');
  go('buscar');
  expect(tree.toJSON()).toBeNull();
  go('escribir', { work: 'mareas', part: 'noche/a.md' });
  go('mapa');
  expect(said()).toContain('Parte (I)');
});

it('says also the text of a root that waits, and opens its page', () => {
  holdRootText();
  expect(said()).toContain('Nora');
  press('waiting-nora');
  expect(mockPush).toHaveBeenCalledWith({ pathname: '/raiz', params: { work: 'mareas', root: 'nora' } });
  go('raiz', { work: 'mareas', root: 'nora' });
  expect(tree.toJSON()).toBeNull();
  go('mapa');
  act(() => dropText(root));
  expect(tree.toJSON()).toBeNull();
});

it('says also a note that waits for her to choose, and opens it in its tree', () => {
  writeOverAnotherProgram();
  expect(said()).toContain('El faro viejo');
  press('waiting-notes/faro.md');
  expect(mockChoose).toHaveBeenCalledWith('mareas');
  expect(mockPush).toHaveBeenCalledWith({ pathname: '/notas', params: { work: 'mareas', note: 'notes/faro.md', asked: expect.any(String) } });
  go('notas');
  expect(tree.toJSON()).toBeNull();
});

it('says also a text of her voice that waits, and opens its page', () => {
  act(() => void holdField({ ...voice, text: 'Seca.', over: '' }));
  expect(said()).toContain('Tu voz');
  press('waiting-voice');
  expect(mockPush).toHaveBeenCalledWith('/voz');
  go('voz');
  expect(tree.toJSON()).toBeNull();
});

it('keeps the words of a trait that is no longer there, to be copied or let go, and those of one that is still to its page', () => {
  const copied = jest.spyOn(Clipboard, 'setString').mockImplementation(() => undefined);
  holdTrait('Frases cortas.', 'Sin rodeos.');
  holdTrait('Ritmo lento', 'Despacio al llegar.');
  press('waiting-voice');
  expect(said()).toContain('Despacio al llegar.');
  expect(said()).toContain('Ritmo lento');
  expect(said()).not.toContain('Sin rodeos.');
  // Its page has no field for the words of the trait that is gone.
  go('voz');
  expect(said()).toContain('Despacio al llegar.');
  press('gone-copy-narrative/Ritmo lento/how');
  expect(copied).toHaveBeenCalledWith('Despacio al llegar.');
  press('gone-discard-narrative/Ritmo lento/how');
  press('gone-discard-narrative/Ritmo lento/how');
  expect(tree.toJSON()).toBeNull();
  expect(heldField(ofTrait('Frases cortas.'))).not.toBeNull();
  copied.mockRestore();
});

it('says the text of a root that is no longer there, and lets her copy it', () => {
  const copied = jest.spyOn(Clipboard, 'setString').mockImplementation(() => undefined);
  holdGoneText();
  expect(said()).toContain('theo');
  expect(said()).toContain('Theo vuelve al faro.');
  expect(said()).not.toContain('Ábrelo');
  press('gone-copy-roots/characters/theo.md');
  expect(copied).toHaveBeenCalledWith('Theo vuelve al faro.\n\nIris lo espera.');
  expect(said()).toContain('Copiado');
  copied.mockRestore();
});

it('lets go of that text only once she has said it twice', () => {
  holdGoneText();
  press('gone-discard-roots/characters/theo.md');
  expect(said()).toContain('No se puede recuperar');
  press('gone-keep-roots/characters/theo.md');
  expect(said()).toContain('Theo vuelve al faro.');
  press('gone-discard-roots/characters/theo.md');
  press('gone-discard-roots/characters/theo.md');
  expect(tree.toJSON()).toBeNull();
});

// What the phone does with what she types in a note (E99, E100, E105): saved by itself after a pause, never lost, and both
// texts kept when the file changed too.
import { AGAIN, NoteStore, PAUSE, type NoteBridge } from '../src/features/notebook/note-store';

let mockHeld: unknown[] = [];
jest.mock('../src/space/held-notes', () => ({
  readHeldNotes: () => mockHeld,
  writeHeldNotes: (notes: unknown[]) => (mockHeld = JSON.parse(JSON.stringify(notes)) as unknown[]),
}));

const WORK = 'mareas';
const ID = 'notebook/notes/faro.md';
const entry = (revision: string) => ({ id: ID, revision, kind: 'note', title: 'El faro', date: '2026-12-20', edited: null });
const page = (revision: string) => ({ entry: entry(revision), source: 'Uno.\n', title: 'El faro', parts: [{ speaker: null, mine: true, proposal: false, first: 0, blocks: [{ kind: 'paragraph', id: 'b0', runs: [] }] }] });
const words = (text: string) => [{ kind: 'paragraph' as const, id: 'b0', runs: [{ text, bold: false, italic: false, strike: false, code: false, link: null }] }];

let calls: string[];
let answer: 'saved' | 'conflict' | 'broken';
const bridge: NoteBridge = {
  readNote: () => JSON.stringify(page('r1')),
  createNotePage: (_work, title) => (calls.push(`create ${title}`), JSON.stringify(page('r1'))),
  saveNote: (_work, _id, draft) => {
    calls.push(`save ${(JSON.parse(draft) as { revision: string }).revision}`);
    if (answer === 'broken') throw new Error('disk');
    return JSON.stringify(answer === 'conflict' ? null : entry('r2'));
  },
  keepBothNotes: () => void calls.push('keep both'),
  removeNote: (_work, _id, revision) => void calls.push(`remove ${revision}`),
};

const of = (space: string | null): NoteBridge => ({ ...bridge, linkedSpace: () => space });

const opened = () => {
  const store = new NoteStore();
  store.bind(bridge);
  store.open(WORK, ID);
  return store;
};
const type = (store: NoteStore, key: string, text: string) => store.typed(WORK, key, 0, words(text), words(text));

beforeEach(() => {
  jest.useFakeTimers();
  mockHeld = [];
  calls = [];
  answer = 'saved';
});

it('leaves no file for a note with nothing in it', () => {
  const store = new NoteStore();
  store.bind(bridge);
  const key = store.begin(WORK);
  type(store, key, '  ');
  jest.advanceTimersByTime(PAUSE);
  store.leave(WORK, key);
  expect(calls).toEqual([]);
});

it('creates a new note after a pause and saves it over the revision it got', () => {
  const store = new NoteStore();
  store.bind(bridge);
  const key = store.begin(WORK);
  store.titled(WORK, key, 'El faro');
  jest.advanceTimersByTime(PAUSE);
  type(store, key, 'Dos.');
  jest.advanceTimersByTime(PAUSE);
  expect(calls).toEqual(['create El faro', 'save r1']);
  expect(mockHeld).toEqual([]);
});

it('keeps what she typed when it cannot be written, and tries again by itself', () => {
  const store = opened();
  answer = 'broken';
  type(store, ID, 'Dos.');
  jest.advanceTimersByTime(PAUSE);
  expect(store.note(WORK, ID)?.state).toBe('failed');
  expect(mockHeld).toHaveLength(1);
  answer = 'saved';
  jest.advanceTimersByTime(AGAIN);
  expect(store.note(WORK, ID)?.state).toBe('rest');
});

it('writes, after the app was closed, what it had not saved', () => {
  answer = 'broken';
  type(opened(), ID, 'Dos.');
  answer = 'saved';
  calls = [];
  const again = new NoteStore();
  again.bind(bridge);
  expect(calls).toEqual(['save r1']);
  expect(mockHeld).toEqual([]);
});

it('keeps both texts and waits for her when the file changed too', () => {
  const store = opened();
  answer = 'conflict';
  type(store, ID, 'Dos.');
  jest.advanceTimersByTime(PAUSE);
  expect(calls).toEqual(['save r1', 'keep both']);
  expect(store.note(WORK, ID)?.state).toBe('conflict');
  type(store, ID, 'Tres.');
  jest.advanceTimersByTime(PAUSE);
  expect(calls).toHaveLength(2);
  answer = 'saved';
  store.keep(WORK, ID);
  expect(store.note(WORK, ID)?.state).toBe('rest');
});

it('takes a note out only after what she typed is in it', () => {
  const store = opened();
  type(store, ID, 'Dos.');
  expect(store.remove(WORK, ID, null)).toBe(true);
  expect(calls).toEqual(['save r1', 'remove r2']);
  expect(store.note(WORK, ID)).toBeNull();
});

/** A note of the space `a` that could not be written, as the device holds it when the app closes. */
const leftIn = (space: string | null) => {
  const store = new NoteStore();
  store.bind(of(space));
  store.open(WORK, ID);
  answer = 'broken';
  type(store, ID, 'Dos.');
  jest.advanceTimersByTime(PAUSE);
  answer = 'saved';
  calls = [];
  jest.clearAllTimers();
  return store;
};

it('writes nothing held for one space into another, and keeps it on the device', () => {
  leftIn('a');
  const other = new NoteStore();
  other.bind(of('b'));
  jest.advanceTimersByTime(AGAIN);
  expect(calls).toEqual([]);
  expect(other.note(WORK, ID)).toBeNull();
  const key = other.begin(WORK);
  other.titled(WORK, key, 'Otra');
  jest.advanceTimersByTime(PAUSE);
  expect(mockHeld).toHaveLength(1);
  new NoteStore().bind(of('a'));
  expect(calls).toContain('save r1');
});

it('lets go of the memory of another space when it is bound to a new one', () => {
  const store = leftIn('a');
  store.bind(of(null));
  jest.advanceTimersByTime(AGAIN);
  expect(calls).toEqual([]);
  expect(store.note(WORK, ID)).toBeNull();
  expect(mockHeld).toHaveLength(1);
});

it('forgets the notes of a space she took off the device', () => {
  const store = leftIn('a');
  store.forget();
  jest.advanceTimersByTime(AGAIN);
  store.bind(of(null));
  expect(calls).toEqual([]);
  expect(mockHeld).toEqual([]);
});

it('writes, in the same space, what was held when the app was closed', () => {
  leftIn('a');
  new NoteStore().bind(of('a'));
  expect(calls).toEqual(['save r1']);
  expect(mockHeld).toEqual([]);
});

it('writes, once the space has an id, what was held before the device met a Mac', () => {
  leftIn(null);
  new NoteStore().bind(of('a'));
  expect(calls).toEqual(['save r1']);
  expect(mockHeld).toEqual([]);
});

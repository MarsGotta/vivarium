// The phone's side of the record of errors: what is handed to the engine, and nothing of what she wrote with it.
const mockNoted: string[] = [];
jest.mock('vivarium-bridge', () => ({ noteTrouble: (json: string) => mockNoted.push(json) }), { virtual: true });

// eslint-disable-next-line @typescript-eslint/no-require-imports
const record = require('../src/platform/record') as typeof import('../src/platform/record');

const MARK = 'Nora guarda la llave ZAFIRO';
const last = () => JSON.parse(mockNoted.at(-1) ?? 'null') as Record<string, unknown>;

beforeEach(() => mockNoted.splice(0));

test('a call that throws is noted by its tag, with the ids it was given and no other word of them', () => {
  record.knowWorks(['mareas']);
  const space = record.watchFailures({
    save(_work: string, _document: string, _text: string): void {
      throw Object.assign(new Error(MARK), { tag: 'Conflict', inner: {} });
    },
  });

  expect(() => space.save('mareas', 'branches/ep1/part-1.md', MARK)).toThrow(MARK);

  expect(last()).toMatchObject({ kind: 'failed', command: 'save', code: 'Conflict', detail: null });
  expect(last().ids).toEqual([
    ['workId', 'mareas'],
    ['documentId', 'branches/ep1/part-1.md'],
  ]);
  expect(mockNoted.join()).not.toContain('ZAFIRO');
});

test('an answer that refuses is noted, and one that does as asked is not', async () => {
  const space = record.watchFailures({ send: () => Promise.resolve({ tag: 'Failed' }), read: () => ({ tag: 'Done' }) });

  space.read();
  expect(mockNoted).toHaveLength(0);
  await space.send();
  expect(last()).toMatchObject({ command: 'send', code: 'Failed' });
});

test('without the engine a call still ends as it would have', () => {
  mockNoted.push = () => {
    throw new Error('no bridge');
  };

  expect(() => record.gaveUp('book-share')).not.toThrow();
});

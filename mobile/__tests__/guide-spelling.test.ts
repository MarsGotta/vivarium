// The practice guide belongs to no work, so its spelling is checked with none.
jest.mock('../src/features/team/ai-context', () => ({ useAi: () => ({}) }));

// eslint-disable-next-line @typescript-eslint/no-require-imports
const { enginePort } = require('../src/features/writing/use-spelling') as typeof import('../src/features/writing/use-spelling');

it('checks the spelling of the practice guide with no work', () => {
  const asked: unknown[] = [];
  const space = { checkSpelling: (work: unknown) => (asked.push(work), { tag: 'Failed', inner: { detail: '' } }) };
  enginePort(space as never, '').check([]);
  expect(asked).toEqual([undefined]);
});

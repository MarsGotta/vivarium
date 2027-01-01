import { opensCycle } from '../src/features/review/close-model';

it('E154 · approving a text of a work that comes out together opens its cycle only where a Mac keeps it', () => {
  expect([opensCycle(true, 'ready'), opensCycle(true, 'away'), opensCycle(true, 'none'), opensCycle(false, 'ready')]).toEqual([true, true, false, false]);
});

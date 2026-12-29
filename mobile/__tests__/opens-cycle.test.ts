import { opensCycle } from '../src/model/close';

it('E154 · approving a text of a work that comes out together opens its cycle only where a Mac keeps it', () => {
  expect([opensCycle(true, 'ready'), opensCycle(true, 'away'), opensCycle(true, 'none'), opensCycle(false, 'ready')]).toEqual([true, true, false, false]);
});

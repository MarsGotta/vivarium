// The app after she starts over with another space: an empty one is opened, every screen begins again on it, and the look stays.
import renderer, { act } from 'react-test-renderer';
import { useEffect } from 'react';

import { SpaceProvider, useSpace } from '../src/space/space-context';
import { lostLines } from '../src/features/settings/start-over';

const mockOpened: { appearance: string; text: string }[] = [];
jest.mock('vivarium-bridge', () => ({
  zoneAt: () => 0,
  Space: {
    open: () => {
      const kept = { appearance: 'system', text: '{"size":18}' };
      mockOpened.push(kept);
      return {
        spaceStatus: () => JSON.stringify({ state: 'space', works: [] }),
        appearance: (next?: string) => JSON.stringify((kept.appearance = next ?? kept.appearance)),
        textSettings: (next?: string) => (kept.text = next ?? kept.text),
      };
    },
  },
}));
jest.mock('../src/space/space', () => ({ prepareSpace: () => '/space' }));

let held: ReturnType<typeof useSpace>;
let mounted = 0;
function Screen() {
  held = useSpace();
  useEffect(() => {
    mounted += 1;
  }, []);
  return null;
}

test('only «done» opens another space, and then every screen is a new one with the look she chose', () => {
  act(() => {
    renderer.create(
      <SpaceProvider>
        <Screen />
      </SpaceProvider>,
    );
  });
  held.space!.appearance('dark' as never);
  held.space!.textSettings('{"size":22}');
  const first = held.space;
  for (const ended of ['busy', 'changed']) {
    act(() => void expect(held.renew(() => ended)).toBe(ended));
    expect([held.space, mounted]).toEqual([first, 1]);
  }
  act(() => void expect(held.renew(() => 'done')).toBe('done'));
  expect(held.space).not.toBe(first);
  expect(mounted).toBe(2);
  expect(mockOpened).toHaveLength(2);
  expect(mockOpened[1]).toEqual({ appearance: 'dark', text: '{"size":22}' });
});

test('many texts are named up to six, and the rest is said by its number', () => {
  const names = { workTitle: () => undefined, partLabel: () => undefined };
  const leaving = { versions: 0, requests: 0, drafts: 1, records: 0, stamp: '' };
  const files = (count: number) => Array.from({ length: count }, (_unused, at) => `obra/branches/p${at}.md`);
  expect(lostLines({ ...leaving, files: files(7) }, names)).toHaveLength(8);
  expect(lostLines({ ...leaving, files: files(9) }, names).slice(-3)).toEqual(['«p5»', 'Y 3 textos más', '1 árbol a medio empezar']);
});

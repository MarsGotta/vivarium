// The words of the open work reach what is on screen (E149, E152, E166): the shared copy redraws nothing by itself on the
// phone, so what reads the space is drawn again when she opens another tree or its species changes.
import { memo } from 'react';
import renderer, { act } from 'react-test-renderer';
import { say } from '@ui/copy/words';

import { SpaceProvider, useSpace } from '../src/lib/space-context';

const topic = { id: 'tema', singular: 'Tema', plural: 'Temas', gender: 'masculine', numbered: true };
const lesson = { id: 'leccion', singular: 'Lección', plural: 'Lecciones', gender: 'feminine', numbered: true };
const mockLevels: Record<string, unknown[]> = { bread: [topic], garden: [lesson] };

jest.mock('vivarium-bridge', () => ({
  Space: { open: () => ({ species: (id: string) => JSON.stringify({ id: 'free', own: true, levels: mockLevels[id] }) }) },
  zoneAt: () => 0,
}));
jest.mock('../src/lib/space', () => ({ prepareSpace: () => '/space', prepareDeviceFolder: () => '/device' }));
jest.mock('../src/lib/space-writes', () => ({ watchWrites: (space: unknown) => space }));
jest.mock('../src/model/reading', () => ({
  readSpace: () => ({ works: [{ id: 'bread' }, { id: 'garden' }], views: { bread: { types: [] }, garden: { types: [] } } }),
}));
jest.mock('../src/model/library', () => ({ treeInProgress: (works: unknown[]) => works[0] ?? null }));

let space!: ReturnType<typeof useSpace>;
const Shown = memo(function Shown() {
  space = useSpace();
  return <>{say('{=unit}')}</>;
});

it('E149, E166 · says the other tree’s words when she opens it, and the new ones when its species changes', () => {
  let tree!: renderer.ReactTestRenderer;
  act(() => {
    tree = renderer.create(
      <SpaceProvider>
        <Shown />
      </SpaceProvider>,
    );
  });
  expect(tree.toJSON()).toBe('tema');
  act(() => space.choose('garden'));
  expect(tree.toJSON()).toBe('lección');
  mockLevels['garden'] = [{ ...lesson, singular: 'Receta', plural: 'Recetas' }];
  act(() => space.reload());
  expect(tree.toJSON()).toBe('receta');
  act(() => tree.unmount());
});

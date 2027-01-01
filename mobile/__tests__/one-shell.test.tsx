// The shell keeps the writing screen, with what she has typed and not saved yet, for as long as the app lives: nothing opens another
// over it, and no swipe takes it away.
import renderer, { act } from 'react-test-renderer';

import type { BringIn } from '../src/features/bring-in/use-bring-in';

const mockRouter = { navigate: jest.fn(), dismissTo: jest.fn() };
const mockChoose = jest.fn();
const mockThrough = ({ children }: { children?: unknown }) => children ?? null;
jest.mock('expo-router', () => {
  const React = require('react') as typeof import('react');
  return { router: mockRouter, Stack: (props: object) => React.createElement('Stack', props) };
});
jest.mock('vivarium-bridge', () => ({}));
jest.mock('../src/space/space-context', () => ({ useSpace: () => ({ space: null, reload: () => undefined, choose: mockChoose }), SpaceProvider: mockThrough }));
jest.mock('../src/features/phone/hub-context', () => ({ useHub: () => ({ mac: null, state: { kind: 'none' } }), HubProvider: mockThrough }));
jest.mock('../src/features/phone/use-sync', () => ({ useSync: () => ({ now: () => undefined }) }));
jest.mock('../src/features/phone/mac-links', () => ({ linksFor: () => [] }));
jest.mock('../src/platform/pick-folder', () => ({ pickFolder: async () => null }));
jest.mock('../src/space/use-fresh', () => ({ useFresh: () => [] }));
jest.mock('react-native-safe-area-context', () => ({ SafeAreaProvider: mockThrough }));
jest.mock('expo-font', () => ({ useFonts: () => [true] }));
jest.mock('expo-status-bar', () => ({ StatusBar: () => null }));
jest.mock('../src/theme/faces', () => ({ PROSE_FACES: {} }));
jest.mock('../src/features/cloud/cloud-provider', () => ({ CloudProvider: mockThrough }));
jest.mock('../src/features/team/ai-context', () => ({ AiProvider: mockThrough }));
jest.mock('../src/space/leaving', () => ({ LeavingKeeper: () => null }));
jest.mock('../src/features/settings/look-provider', () => ({ LookProvider: mockThrough }));
jest.mock('../src/platform/record-boundary', () => ({ RecordedErrors: mockThrough }));
jest.mock('../src/features/search/search-provider', () => ({ SearchProvider: mockThrough }));
jest.mock('../src/features/phone/sync-context', () => ({ SyncProvider: mockThrough }));
jest.mock('../src/features/notebook/notes/use-notes', () => ({ HeldNotesWriter: () => null }));
jest.mock('../src/features/phone/ConflictSheet', () => ({ ConflictSheet: () => null }));

const { useBringIn } = require('../src/features/bring-in/use-bring-in') as typeof import('../src/features/bring-in/use-bring-in');
const { default: Layout } = require('../src/app/_layout') as typeof import('../src/app/_layout');

it('goes back to the shell «Añadir árbol» was opened over, with the tree it brought in', () => {
  let state!: BringIn;
  const Bringing = () => ((state = useBringIn('cuaderno-azul', 'iPhone')), null);
  act(() => void renderer.create(<Bringing />));
  act(() => state.openTree());
  expect(mockChoose).toHaveBeenCalledWith('cuaderno-azul');
  // In a stack `navigate` puts another one on top.
  expect(mockRouter.navigate).not.toHaveBeenCalled();
  expect(mockRouter.dismissTo).toHaveBeenCalledWith('/ramas');
});

it('is no page to swipe back from, though the welcome may be under it', () => {
  let tree!: renderer.ReactTestRenderer;
  act(() => void (tree = renderer.create(<Layout />)));
  const { screenOptions } = tree.root.find((node) => String(node.type) === 'Stack').props;
  const swipes = (name: string) => screenOptions({ route: { name } }).gestureEnabled;
  expect([swipes('(shell)'), swipes('nuevo-arbol'), swipes('traer')]).toEqual([false, true, true]);
});

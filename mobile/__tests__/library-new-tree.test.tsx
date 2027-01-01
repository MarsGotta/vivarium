// The Biblioteca's ways into «Nuevo árbol»: the iPhone's row under «Empezar uno» and the iPad's button open it, and a conversation
// left half way is offered to take up again or discard, as the desktop's library does, from the engine's own payloads.
import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import { tokens as progress } from '@kimen/react-native/theme/onmars/ki-progress';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import renderer, { act } from 'react-test-renderer';
import type { NewTreeOptions } from '@engine/bindings';

import { readSpace, type Reading } from '../src/space/reading';
import { Library } from '../src/features/library/Library';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';
import answered from './payloads/new-tree/answered.json';
import options from './payloads/new-tree/options.json';

let mockWidth = 393;
const mockPush = jest.fn();
const mockDiscard = jest.fn();
const mockReload = jest.fn();
const none = (payload: unknown) => JSON.stringify(payload);
const mockReading: Reading = readSpace({
  spaceStatus: () => none({ kind: 'space', folder: 'Espacio de autoría', path: '/Documents/Espacio de autoría', works: [] }),
  workTree: () => '{}',
  resume: () => '{}',
});
const mockSpace = {
  newTreeOptions: () => JSON.stringify({ ...(options as unknown as NewTreeOptions), drafts: [answered] }),
  discardTreeDraft: (id: string) => mockDiscard(id),
};
const mockState = { space: mockSpace, reading: mockReading, choose: jest.fn(), reload: mockReload };
jest.mock('../src/space/space-context', () => ({ useSpace: () => mockState }));
jest.mock('../src/features/phone/hub-context', () => ({ useHub: () => ({ mac: null }) }));
jest.mock('../src/features/phone/use-sync', () => ({ useSync: () => ({ running: false, progress: null }) }));
jest.mock('expo-router', () => ({ useFocusEffect: () => undefined, router: { navigate: jest.fn(), push: (...args: unknown[]) => mockPush(...args) } }));
jest.mock('react-native/Libraries/Utilities/useWindowDimensions', () => ({
  __esModule: true,
  default: () => ({ width: mockWidth, height: 852, scale: 3, fontScale: 1 }),
}));

let drawn: renderer.ReactTestRenderer | null = null;
function draw(): renderer.ReactTestRenderer {
  act(() => {
    drawn = renderer.create(
      <SafeAreaProvider initialMetrics={{ frame: { x: 0, y: 0, width: mockWidth, height: 852 }, insets: { top: 59, left: 0, right: 0, bottom: 34 } }}>
        <KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon, progress].map(vivariumGroup)}>
          <Library />
        </KimenThemeProvider>
      </SafeAreaProvider>,
    );
  });
  return drawn!;
}
const byId = (tree: renderer.ReactTestRenderer, id: string) => tree.root.findAll((node) => node.props.testID === id && typeof node.type !== 'string');
const texts = (tree: renderer.ReactTestRenderer) => tree.root.findAll((node) => String(node.type) === 'Text').map((node) => node.children.join(''));

beforeEach(() => {
  mockWidth = 393;
  mockPush.mockClear();
  mockDiscard.mockClear();
  mockReload.mockClear();
});
afterEach(() => act(() => drawn?.unmount()));

describe('the way into a new tree', () => {
  it('opens «Nuevo árbol» from the iPhone’s row and offers the conversation left half way', () => {
    const tree = draw();
    expect(texts(tree)).toEqual(expect.arrayContaining(['Las noches largas', 'Nuevo árbol · la conversación quedó a medias.']));
    act(() => byId(tree, 'new-tree')[0]?.props.onPress());
    expect(mockPush).toHaveBeenLastCalledWith('/nuevo-arbol');
    act(() => byId(tree, `tree-draft-${answered.id}`)[0]?.props.onPress());
    expect(mockPush).toHaveBeenLastCalledWith({ pathname: '/nuevo-arbol', params: { draft: answered.id } });
    act(() => byId(tree, `tree-draft-discard-${answered.id}`)[0]?.props.onPress());
    expect(mockDiscard).toHaveBeenCalledWith(answered.id);
    expect(mockReload).toHaveBeenCalled();
  });

  it('opens it from the iPad’s button, which no longer waits', () => {
    mockWidth = 1180;
    const tree = draw();
    const start = byId(tree, 'new-tree')[0];
    expect(start?.props.disabled).toBeFalsy();
    act(() => start?.props.onClick());
    expect(mockPush).toHaveBeenLastCalledWith('/nuevo-arbol');
    expect(texts(tree)).toEqual(expect.arrayContaining(['Semilla con premisa · 2 raíces propuestas']));
  });
});

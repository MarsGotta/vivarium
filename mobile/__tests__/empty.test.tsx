import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import { tokens as progress } from '@kimen/react-native/theme/onmars/ki-progress';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import renderer, { act } from 'react-test-renderer';

import { library } from '../src/model/copy';
import { readSpace, type Reading } from '../src/model/reading';
import { Library } from '../src/screens/Library';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';
import status from './payloads/space-status.json';
import cuentos from './payloads/work-cuentos.json';
import cuentosResume from './payloads/resume-cuentos.json';
import tidewater from './payloads/work-tidewater.json';
import tidewaterResume from './payloads/resume-tidewater.json';

let mockReading: Reading | null;
let mockWidth = 393;
jest.mock('../src/lib/space-context', () => ({ useSpace: () => ({ reading: mockReading, choose: jest.fn() }) }));
jest.mock('../src/lib/hub-context', () => ({ useHub: () => ({ mac: null }) }));
jest.mock('../src/lib/use-sync', () => ({ useSync: () => ({ running: false, progress: null }) }));
jest.mock('expo-router', () => ({ useFocusEffect: () => undefined, router: { navigate: jest.fn(), push: jest.fn() } }));
jest.mock('react-native/Libraries/Utilities/useWindowDimensions', () => ({
  __esModule: true,
  default: () => ({ width: mockWidth, height: 852, scale: 3, fontScale: 1 }),
}));

const none = (payload: unknown) => JSON.stringify(payload);
/** What the bridge reads of a space with no works at all. */
const empty: Reading = readSpace({
  spaceStatus: () => none({ kind: 'space', folder: 'Espacio de autoría', path: '/Documents/Espacio de autoría', works: [] }),
  workTree: () => '{}',
  resume: () => '{}',
});
/** What it reads once the first copy brought the works. */
const filled: Reading = readSpace({
  spaceStatus: () => none(status),
  workTree: (id) => none(id === 'tidewater' ? tidewater : cuentos),
  resume: (id) => none(id === 'tidewater' ? tidewaterResume : cuentosResume),
});

function screen() {
  return (
      <SafeAreaProvider initialMetrics={{ frame: { x: 0, y: 0, width: mockWidth, height: 852 }, insets: { top: 59, left: 0, right: 0, bottom: 34 } }}>
        <KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon, progress].map(vivariumGroup)}>
          <Library />
        </KimenThemeProvider>
      </SafeAreaProvider>
  );
}

function shown(): renderer.ReactTestRenderer {
  let tree!: renderer.ReactTestRenderer;
  act(() => {
    tree = renderer.create(screen());
  });
  return tree;
}

const has = (tree: renderer.ReactTestRenderer, id: string): boolean => tree.root.findAll((node) => node.props.testID === id && typeof node.type === 'string').length > 0;
const words = (tree: renderer.ReactTestRenderer): string => tree.root.findAll((node) => String(node.type) === 'Text').map((text) => text.children.join('')).join('|');

describe('Biblioteca with no works', () => {
  for (const [name, width] of [['iPhone', 393], ['iPad', 1180]] as const) {
    it(`says there are no trees yet and invites her to start one by talking, on the ${name}`, () => {
      mockWidth = width;
      mockReading = empty;
      const tree = shown();
      expect(has(tree, 'library-empty')).toBe(true);
      expect(words(tree)).toContain(library.noTrees.title);
      expect(words(tree)).toContain(library.noTrees.line);
      expect(words(tree)).not.toContain('Tidewater');
    });

    it(`gives way to the trees once the first copy has brought them, on the ${name}`, () => {
      mockWidth = width;
      mockReading = empty;
      const tree = shown();
      expect(has(tree, 'library-empty')).toBe(true);
      mockReading = filled;
      // The same screen, read again after the first copy: the space context hands over the new reading.
      act(() => tree.update(screen()));
      const again = tree;
      expect(has(again, 'library-empty')).toBe(false);
      expect(words(again)).toContain('Tidewater');
      expect(words(again)).not.toContain(library.noTrees.title);
    });
  }

  it('draws nothing while the space is not read', () => {
    mockWidth = 393;
    mockReading = null;
    expect(has(shown(), 'library-empty')).toBe(false);
  });
});

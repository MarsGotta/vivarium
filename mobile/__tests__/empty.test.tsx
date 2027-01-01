import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import { tokens as progress } from '@kimen/react-native/theme/onmars/ki-progress';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import renderer, { act } from 'react-test-renderer';
import type { ComponentType } from 'react';

import Index from '../src/app/index';
import { branches, library, welcome } from '../src/copy/copy';
import { readSpace, type Reading } from '../src/space/reading';
import { BranchesPage, PhoneBranches } from '../src/features/tree/Branches';
import { useNames } from '../src/features/phone/ConflictSheet';
import { Cuaderno } from '../src/features/notebook/Cuaderno';
import { Library } from '../src/features/library/Library';
import { Welcome } from '../src/features/library/Welcome';
import { PhoneRoots, RootsPage } from '../src/features/roots/Roots';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';
import status from './payloads/space-status.json';
import cuentos from './payloads/work-cuentos.json';
import cuentosResume from './payloads/resume-cuentos.json';
import tidewater from './payloads/work-tidewater.json';
import tidewaterResume from './payloads/resume-tidewater.json';

let mockReading: Reading | null;
let mockFailure: string | null = null;
let mockWidth = 393;
jest.mock('../src/space/space-context', () => ({ useSpace: () => ({ space: null, reading: mockReading, failure: mockFailure, current: mockReading?.works.at(-1) ?? null, choose: jest.fn() }) }));
jest.mock('../src/features/phone/hub-context', () => ({ useHub: () => ({ mac: null, state: { kind: 'none' } }) }));
jest.mock('../src/features/phone/PairingSheet', () => ({ PairingSheet: () => null }));
jest.mock('../src/features/phone/use-sync', () => ({ useSync: () => ({ state: { conflicts: [] }, running: false, progress: null }) }));
jest.mock('expo-router', () => ({ Redirect: ({ href }: { href: string }) => `to ${href}`, useFocusEffect: () => undefined, useGlobalSearchParams: () => ({}), useSegments: () => [], router: { navigate: jest.fn(), push: jest.fn() } }));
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

function screen(Screen: ComponentType = Library) {
  return (
      <SafeAreaProvider initialMetrics={{ frame: { x: 0, y: 0, width: mockWidth, height: 852 }, insets: { top: 59, left: 0, right: 0, bottom: 34 } }}>
        <KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon, progress].map(vivariumGroup)}>
          <Screen />
        </KimenThemeProvider>
      </SafeAreaProvider>
  );
}

function shown(Screen?: ComponentType): renderer.ReactTestRenderer {
  let tree!: renderer.ReactTestRenderer;
  act(() => {
    tree = renderer.create(screen(Screen));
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

describe('the tabs about the open tree, with none', () => {
  beforeEach(() => void (mockWidth = 393));
  for (const [name, Screen] of [['Ramas', PhoneBranches], ['Raíces', PhoneRoots], ['Cuaderno', Cuaderno]] as const) {
    it(`${name} says there are none and leads to the library, and says nothing of it once there is one`, () => {
      mockReading = empty;
      const tree = shown(Screen);
      expect(words(tree)).toContain(library.noTrees.title);
      expect(has(tree, 'no-tree-library')).toBe(true);
      mockReading = filled;
      act(() => tree.update(screen(Screen)));
      expect(has(tree, 'no-tree')).toBe(false);
    });
  }

  it('a tree with nothing written says so under its heading', () => {
    const [work] = filled.works.slice(-1);
    mockReading = { ...filled, views: { ...filled.views, [work!.id]: { ...filled.views[work!.id]!, nodes: [] } } };
    expect(words(shown(PhoneBranches))).toContain(branches.none);
  });
});

describe('the iPad with no part open', () => {
  beforeEach(() => void (mockWidth = 1180));
  it('offers the part she follows, and says there are no trees when there are none', () => {
    mockReading = filled;
    const tree = shown(BranchesPage);
    expect(has(tree, 'follow')).toBe(true);
    expect(words(tree)).toContain(filled.works.at(-1)!.followed!.short);
    mockReading = empty;
    act(() => tree.update(screen(BranchesPage)));
    expect(has(tree, 'follow')).toBe(false);
    expect(words(tree)).toContain(library.noTrees.title);
  });
});

describe('the pages beside the iPad sidebar, with no tree', () => {
  beforeEach(() => void (mockWidth = 1180));
  for (const [name, Screen] of [['Raíces', RootsPage], ['Cuaderno', Cuaderno]] as const) {
    it(`${name} says there are none, and is only the paper once there is one`, () => {
      mockReading = empty;
      const tree = shown(Screen);
      expect(words(tree)).toContain(library.noTrees.title);
      mockReading = filled;
      act(() => tree.update(screen(Screen)));
      expect(has(tree, 'no-tree')).toBe(false);
    });
  }
});

describe('a space that could not be read', () => {
  beforeEach(() => {
    [mockWidth, mockReading, mockFailure] = [393, null, 'the disk said no'];
  });
  afterEach(() => void (mockFailure = null));
  for (const [name, Screen] of [['Biblioteca', Library], ['Ramas', PhoneBranches]] as const) {
    it(`${name} says so, and does not say there are no trees`, () => {
      const said = words(shown(Screen));
      expect(said).toContain(library.unread);
      expect(said).not.toContain(library.noTrees.title);
    });
  }
});

describe('the welcome’s words', () => {
  it.each([393, 1180])('says the motto and «Cómo hablamos aquí» as the boards write them, at %i points', (width) => {
    mockWidth = width;
    const said = words(shown(Welcome));
    for (const line of ['Donde crece lo que escribes', 'Tu obra entera, con todo lo que la sostiene.', 'Cada trozo que escribes: un capítulo, un tema, un poema.', 'Lo que sabes de ella: personas, lugares, ideas, fuentes.', 'El tipo de obra, y cómo la nombras.']) expect(said).toContain(line);
  });
});

describe('where the app opens', () => {
  const opens = (reading: Reading | null, failure: string | null = null) => {
    [mockWidth, mockReading, mockFailure] = [393, reading, failure];
    const tree = shown(Index);
    mockFailure = null;
    return tree;
  };
  it('on the welcome the first time, and the trees that arrive meanwhile do not take it from her', () => {
    const tree = opens(empty);
    expect(words(tree)).toContain(welcome.tagline);
    mockReading = filled;
    act(() => tree.update(screen(Index)));
    expect(words(tree)).toContain(welcome.tagline);
  });
  it('where she writes, once there is a tree', () => {
    expect(JSON.stringify(opens(filled).toJSON())).toContain('to /ramas');
  });
  it('in the library, which says it, when her space could not be read', () => {
    expect(JSON.stringify(opens(null, 'the disk said no').toJSON())).toContain('to /biblioteca');
  });
});

test('two parts with the same name are told apart by the branch they are in', () => {
  mockReading = filled;
  const named: (string | undefined)[] = [];
  const Named = () => {
    const names = useNames();
    const parts = filled.views['tidewater']!.nodes.filter((node) => node.label === 'Parte (I)');
    named.push(...parts.map((node) => names.partLabel('tidewater', node.id)));
    return null;
  };
  shown(Named);
  expect(named.length).toBeGreaterThan(1);
  expect(new Set(named).size).toBe(named.length);
  expect(named[0]).toMatch(/^Capítulo .+ · Parte \(I\)$/);
});

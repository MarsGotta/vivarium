// E91: a result of the search that the roots' own view keeps is read in «Descubrimientos», with the strip and its sentence.
import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import type { ReactNode } from 'react';
import { Text } from 'react-native';
import renderer, { act } from 'react-test-renderer';
import type { SearchResult } from '@engine/bindings';

import { SearchContext } from '../src/lib/search-context';
import type { SearchSession } from '../src/model/search';
import { DiscoveriesScreen } from '../src/screens/Discoveries';
import { openResult } from '../src/search/open';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';

const mockNavigate = jest.fn();
jest.mock('expo-router', () => ({ useLocalSearchParams: () => ({ work: 'mareas' }), useFocusEffect: () => undefined, router: { navigate: (to: unknown) => mockNavigate(to), back: jest.fn() } }));
jest.mock('../src/lib/space-context', () => ({ useSpace: () => ({ space: null, reading: null, current: null }) }));
jest.mock('../src/search/strip', () => ({
  SearchStrip: ({ here }: { here: (result: SearchResult) => boolean }) => {
    const { useTrip } = jest.requireActual('../src/lib/search-context');
    const { Text: Line } = jest.requireActual('react-native');
    return useTrip(here) ? <Line>the strip</Line> : null;
  },
}));
jest.mock('../src/shell/bar', () => ({ WideBar: () => null }));
jest.mock('../src/shell/wide', () => ({ Detail: ({ children }: { children: ReactNode }) => children }));
jest.mock('../src/shell/phone', () => ({ NavBar: () => null, PhoneScreen: ({ children }: { children: ReactNode }) => children }));
jest.mock('../src/screens/Roots', () => ({ openRoot: jest.fn() }));
jest.mock('../src/screens/NewRoot', () => ({ NewRoot: () => null }));
jest.mock('../src/screens/RootChat', () => ({ RootChat: () => null }));

/** A sentence of a note that the view of the roots keeps, under a kind the code does not know. */
const result = {
  ordinal: 1,
  text: 'Iris ya lo sabe.',
  matches: [{ start: 0, end: 4 }],
  before: null,
  after: null,
  at: { kind: 'block', index: 0, offset: 0 },
  place: { area: 'notebook', entryId: 'n1', entryKind: 'whatever', inRoots: true, title: 'Lo que calla el puerto' },
} as unknown as SearchResult;

const words = (tree: renderer.ReactTestRenderer) =>
  tree.root
    .findAll((node) => String(node.type) === 'Text')
    .map((node) => node.children.filter((child) => typeof child === 'string').join(''))
    .join('\n');

function draw(trip: SearchResult | null): renderer.ReactTestRenderer {
  const state = { trip };
  const session = { subscribe: () => () => undefined, get: () => state } as unknown as SearchSession;
  let tree!: renderer.ReactTestRenderer;
  act(
    () =>
      void (tree = renderer.create(
        <KimenThemeProvider theme={selectVivariumTheme} groups={[icon].map(vivariumGroup)}>
          <SearchContext.Provider value={session}>
            <DiscoveriesScreen />
          </SearchContext.Provider>
        </KimenThemeProvider>,
      )),
  );
  return tree;
}

it('opens «Descubrimientos» for an entry its view keeps, and the Cuaderno’s own page for any other note (E91)', () => {
  const where = { work: 'mareas', view: null, partOfConversation: () => null };
  openResult(result, where);
  expect(mockNavigate).toHaveBeenLastCalledWith({ pathname: '/quien-sabe', params: { work: 'mareas' } });
  openResult({ ...result, place: { ...result.place, inRoots: false, entryKind: 'note' } } as SearchResult, where);
  expect(mockNavigate).toHaveBeenLastCalledWith({ pathname: '/notas', params: { entry: 'n1' } });
});

it('shows there the strip, and the note with its sentence (E91)', () => {
  const tree = draw(result);
  expect(words(tree)).toContain('the strip');
  expect(words(tree)).toContain('Lo que calla el puerto');
  expect(tree.root.findAll((node) => node.props.testID === 'found-sentence').length).toBeGreaterThan(0);
  expect(words(draw(null))).not.toContain('Lo que calla el puerto');
});

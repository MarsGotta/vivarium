// Cronología by months on the phone (iPhoneLibreCrono): the order, what this month ends, and the way to date what has none.
import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import renderer, { act } from 'react-test-renderer';

import type { Seasons } from '@ui/rules/seasons';

import { SeasonsBody } from '../src/screens/chronology-seasons';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';

const mockPush = jest.fn();
const mockMentions: Record<string, object[]> = { higos: [{ branchId: 'a', paragraph: 2 }], centeno: [{ branchId: 'a', paragraph: 1 }] };
jest.mock('expo-router', () => ({ useFocusEffect: () => undefined, router: { push: (...args: unknown[]) => mockPush(...args) } }));
jest.mock('../src/model/clock', () => ({ today: () => '2026-11-15' }));
jest.mock('../src/lib/space-context', () => ({ useSpace: () => ({ space: {}, reading: { views: { pan: { nodes: [{ id: 'a' }] } } } }) }));
jest.mock('../src/lib/use-roots', () => ({
  useReads: () => ({ rootMentions: (_work: string, root: string) => JSON.stringify({ rows: mockMentions[root] ?? [] }) }),
}));

const span = (property: string, from: number, to: number) => ({ property, colour: 0, from, to, dated: null, written: '', soft: false });
const seasons: Seasons = {
  legend: ['Siembra'],
  rows: [
    { id: 'higos', name: 'Higos', kind: 'k', seasons: [span('Siembra', 9, 11)] },
    { id: 'centeno', name: 'Centeno', kind: 'k', seasons: [span('Siembra', 10, 12)] },
  ],
  undated: [{ id: 'pasas', name: 'Pasas', kind: 'k', property: 'Siega' }],
};

const draw = (byReading: boolean, onByReading = jest.fn()) => {
  let tree!: renderer.ReactTestRenderer;
  act(() => void (tree = renderer.create(
    <KimenThemeProvider theme={selectVivariumTheme} groups={[icon].map(vivariumGroup)}>
      <SeasonsBody seasons={seasons} work="pan" byReading={byReading} onByReading={onByReading} />
    </KimenThemeProvider>,
  )));
  return tree;
};
const drawn = (tree: renderer.ReactTestRenderer, prefix: string) =>
  [...new Set(tree.root.findAll((node) => String(node.props.testID ?? '').startsWith(prefix)).map((node) => String(node.props.testID)))];
const texts = (tree: renderer.ReactTestRenderer) => JSON.stringify(tree.toJSON());

test('E162 · this month says only what it opens or ends, without a verb that is not hers', () => {
  const said = texts(draw(false));
  expect(said).toContain('Cuándo pasa cada cosa.');
  expect(said).toContain('Último mes de «Siembra»');
  expect(said).not.toContain('Primer mes');
});

test('E162 · by reading order the root named first goes first', () => {
  expect(drawn(draw(false), 'season-').filter((id) => id !== 'season-ticks' && id !== 'seasons-order')).toEqual(['season-Higos', 'season-Centeno']);
  expect(drawn(draw(true), 'season-').filter((id) => id !== 'season-ticks' && id !== 'seasons-order')).toEqual(['season-Centeno', 'season-Higos']);
});

test('E162 · «Ponerle fecha» opens the root on the property that would hold it', () => {
  const tree = draw(false);
  const row = tree.root.findAll((node) => node.props.testID === 'date-Pasas' && typeof node.props.onPress === 'function')[0]!;
  act(() => row.props.onPress());
  expect(mockPush).toHaveBeenCalledWith({ pathname: '/raiz', params: { work: 'pan', root: 'pasas', property: 'Siega' } });
});

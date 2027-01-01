// The parts of Cronología on the phone, over the read the engine sends for the invented Tidewater: what a screen reader says of each one is
// what the Mac says of it.
import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import renderer, { act } from 'react-test-renderer';

import { ChronologyScreen } from '../src/features/story/Chronology';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';
import mockTimeline from './payloads/roots/timeline.json';

let mockNodes: object[] = [];
jest.mock('expo-router', () => ({ useFocusEffect: () => undefined, router: { back: jest.fn() }, useLocalSearchParams: () => ({}) }));
jest.mock('../src/space/space-context', () => ({
  useSpace: () => ({ space: { workTimeline: () => JSON.stringify(mockTimeline) }, reading: { views: { tidewater: { nodes: mockNodes } } }, current: { id: 'tidewater', title: 'Tidewater' } }),
}));

const node = (part: string, status: string) => ({ id: `branches/ep1-first-tide/ch-01-nora/${part}.md`, firm: true, status, level: { noun: 'parte', gender: 'feminine' } });

it('says «aprobada» of a part of a work that comes out together, and «publicada» of one that is out', () => {
  mockNodes = [node('part-1', 'approved'), node('part-2', 'published')];
  let tree!: renderer.ReactTestRenderer;
  act(
    () =>
      void (tree = renderer.create(
        <SafeAreaProvider initialMetrics={{ frame: { x: 0, y: 0, width: 393, height: 852 }, insets: { top: 59, left: 0, right: 0, bottom: 34 } }}>
          <KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon].map(vivariumGroup)}>
            <ChronologyScreen />
          </KimenThemeProvider>
        </SafeAreaProvider>,
      )),
  );
  const said = tree.root.findAll((one) => one.props.accessible === true).map((one) => one.props.accessibilityLabel as string);
  expect(said).toEqual(expect.arrayContaining(['1 (I), aprobada', '1 (II), publicada']));
  act(() => tree.unmount());
});

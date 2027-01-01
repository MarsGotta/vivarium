// What a press on a screen does: a row, a card or a menu item that looks pressable goes somewhere.
import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import { tokens as progress } from '@kimen/react-native/theme/onmars/ki-progress';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import renderer, { act } from 'react-test-renderer';

import { PhoneBranches } from '../src/features/tree/Branches';
import { Sidebar } from '../src/shell/sidebar';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';
import resume from './payloads/resume-tidewater.json';
import status from './payloads/space-status.json';
import view from './payloads/work-tidewater.json';

const mockPush = jest.fn();
const work = status.works.find((item) => item.id === 'tidewater')!;
const mockState = { space: {}, reading: { works: [work], views: { tidewater: view }, resumes: { tidewater: resume } }, current: work };
jest.mock('../src/features/phone/hub-context', () => ({ useHub: () => ({ mac: null }) }));
jest.mock('../src/space/space-context', () => ({ useSpace: () => mockState }));
jest.mock('expo-router', () => ({
  useFocusEffect: () => undefined,
  router: { navigate: jest.fn(), push: (...args: unknown[]) => mockPush(...args), back: jest.fn() },
  useGlobalSearchParams: () => ({}),
  useSegments: () => [],
}));
jest.mock('react-native/Libraries/Utilities/useWindowDimensions', () => ({ __esModule: true, default: () => ({ width: 393, height: 852, scale: 3, fontScale: 1 }) }));

const wrap = (child: React.ReactElement) => (
  <SafeAreaProvider initialMetrics={{ frame: { x: 0, y: 0, width: 393, height: 852 }, insets: { top: 59, left: 0, right: 0, bottom: 34 } }}>
    <KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon, progress].map(vivariumGroup)}>{child}</KimenThemeProvider>
  </SafeAreaProvider>
);
const make = (child: React.ReactElement) => {
  let tree!: renderer.ReactTestRenderer;
  act(() => void (tree = renderer.create(wrap(child))));
  act(() => void jest.advanceTimersByTime(10));
  return tree;
};
const press = (tree: renderer.ReactTestRenderer, id: string) => {
  const found = tree.root.findAll((node) => node.props.testID === id && typeof node.props.onPress === 'function' && !node.props.disabled)[0];
  if (found) act(() => found.props.onPress());
};

beforeEach(() => {
  jest.useFakeTimers();
  mockPush.mockClear();
});

test('the «Seguir en…» card opens the part she follows', () => {
  press(make(<PhoneBranches />), 'follow');
  expect(mockPush).toHaveBeenCalledWith({ pathname: '/escribir', params: { work: 'tidewater', part: resume.follow.branchId, title: work.followed.short } });
});

test('on the iPad’s author menu «Guía de práctica» opens the guide', () => {
  const tree = make(
    <Sidebar title="Tidewater" tree={null} mode="ramas" author="Autora" onMode={() => undefined} onHide={() => undefined} cloud={{ icon: 'cloud', word: '' }}>
      {null}
    </Sidebar>,
  );
  press(tree, 'author-menu');
  press(tree, 'menu-target');
  expect(mockPush).toHaveBeenCalledWith({ pathname: '/documento', params: { doc: 'guide' } });
});

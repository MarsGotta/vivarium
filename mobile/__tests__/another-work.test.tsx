// The shell keeps one of each screen mounted, and opening another work only changes what it is about. What she had chosen, filtered or could
// take back in one work is nothing to the next: each screen begins again there. How it was for her is in the tests of the map and the outline.
import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import renderer, { act } from 'react-test-renderer';

import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';

let mockParams: Record<string, string> = {};
let mockCurrent = 'tidewater';
let mockBegun = 0;
/** A screen that keeps which one it was when it began, as the real ones keep what she chooses. */
function mockScreen() {
  const { createElement, useState } = require('react') as typeof import('react');
  const [nth] = useState(() => (mockBegun += 1));
  return createElement('Begun', { nth });
}

jest.mock('expo-router', () => ({ router: { back: jest.fn(), navigate: jest.fn(), push: jest.fn() }, useFocusEffect: () => undefined, useLocalSearchParams: () => mockParams }));
jest.mock('../src/space/space-context', () => ({ useSpace: () => ({ space: null, reading: null, current: { id: mockCurrent, title: mockCurrent } }) }));
jest.mock('../src/features/story/maps/MapScreen', () => ({ MapScreen: mockScreen }));
jest.mock('../src/features/material/Material', () => ({ MaterialView: mockScreen }));
jest.mock('../src/features/story/Chronology', () => ({ ChronologyScreen: mockScreen }));
jest.mock('../src/features/story/discoveries/Discoveries', () => ({ DiscoveriesScreen: mockScreen }));
jest.mock('../src/features/documents/Document', () => ({ Document: mockScreen }));
jest.mock('../src/features/publishing/Deliveries', () => ({ Deliveries: mockScreen }));
jest.mock('../src/features/story/metrics/Metrics', () => ({ Metrics: mockScreen }));
jest.mock('../src/features/notebook/Decisions', () => ({ Decisions: mockScreen }));
jest.mock('../src/features/notebook/Revisions', () => ({ Revisions: mockScreen }));

const ROUTES: Record<string, () => React.JSX.Element> = {
  mapa: require('../src/app/(shell)/mapa').default,
  canon: require('../src/app/(shell)/canon').default,
  cronologia: require('../src/app/(shell)/cronologia').default,
  'quien-sabe': require('../src/app/(shell)/quien-sabe').default,
  documento: require('../src/app/(shell)/documento').default,
  entregas: require('../src/app/(shell)/entregas').default,
  metricas: require('../src/app/(shell)/metricas').default,
  decisiones: require('../src/app/(shell)/decisiones').default,
  revisiones: require('../src/app/(shell)/revisiones').default,
};

beforeEach(() => {
  jest.useFakeTimers();
  mockParams = {};
  mockCurrent = 'tidewater';
});
afterEach(() => jest.useRealTimers());

it.each(Object.entries(ROUTES))('/%s begins again for another work, and only then', (_name, Route) => {
  const page = () => (
    <SafeAreaProvider initialMetrics={{ frame: { x: 0, y: 0, width: 393, height: 852 }, insets: { top: 59, left: 0, right: 0, bottom: 34 } }}>
      <KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon].map(vivariumGroup)}>
        <Route />
      </KimenThemeProvider>
    </SafeAreaProvider>
  );
  let tree!: renderer.ReactTestRenderer;
  act(() => void (tree = renderer.create(page())));
  /** Which one is on the screen after a change of what is open. */
  const after = (change: () => void): number => {
    change();
    act(() => tree.update(page()));
    act(() => void jest.advanceTimersByTime(10));
    return tree.root.find((node) => String(node.type) === 'Begun').props.nth as number;
  };
  const first = after(() => undefined);
  expect(after(() => (mockParams = { work: 'tidewater', asked: '1' }))).toBe(first);
  const second = after(() => (mockParams = { work: 'sal' }));
  expect(second).not.toBe(first);
  expect(after(() => (mockCurrent = 'sal'))).toBe(second);
  expect(after(() => (mockParams = {}))).toBe(second);
  expect(after(() => (mockCurrent = 'tidewater'))).not.toBe(second);
  act(() => tree.unmount());
});

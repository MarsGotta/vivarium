// The iPad turns: the boards are drawn in landscape, the app must still work upright, and a turn must keep what she wrote. These are
// the pieces of layout and of the screenshot switch that decide it, read without a simulator.
import { readFileSync, readdirSync, statSync } from 'node:fs';
import { join, relative } from 'node:path';
import { Modal } from 'react-native';
import renderer, { act } from 'react-test-renderer';

import { sameHeld, type Held } from '../src/e2e/rotation';
import { BAR, BESIDE_FROM, FULL_ROW_FROM, PANEL, SIDEBAR, fullRow, panelPlacement, shellFor } from '../src/model/layout';
import { Text, View } from 'react-native';
import { SafeAreaProvider } from 'react-native-safe-area-context';

import { SidePanel } from '../src/review/frame';
import { AppModal, ORIENTATIONS } from '../src/ui/modal';
import { STATUS_BAR, boardInsets } from '../src/ui/insets';

let mockWidth = 1180;
jest.mock('react-native/Libraries/Utilities/useWindowDimensions', () => ({
  __esModule: true,
  default: () => ({ width: mockWidth, height: mockWidth > 1000 ? 820 : 1180, scale: 2, fontScale: 1 }),
}));
jest.mock('expo-screen-orientation', () => ({ OrientationLock: { LANDSCAPE: 5, PORTRAIT_UP: 3 }, lockAsync: jest.fn() }), { virtual: true });
// eslint-disable-next-line @typescript-eslint/no-require-imports
const { orientationOf, shaped } = require('../src/e2e/orientation') as typeof import('../src/e2e/orientation');

const src = join(__dirname, '../src');
function sources(dir: string): string[] {
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) return name === 'generated' ? [] : sources(path);
    return /\.tsx?$/.test(name) ? [path] : [];
  });
}

describe('the iPad in either orientation', () => {
  it('keeps the sidebar both ways on an iPad Air 11-inch', () => {
    expect(shellFor(1180)).toBe('sidebar');
    expect(shellFor(820)).toBe('sidebar');
  });

  it('puts the right column beside the text in landscape and over it upright', () => {
    expect(SIDEBAR + PANEL + BESIDE_FROM).toBeLessThanOrEqual(1180);
    expect(panelPlacement(1180)).toBe('beside');
    expect(panelPlacement(820)).toBe('over');
    expect(panelPlacement(SIDEBAR + PANEL + BESIDE_FROM)).toBe('beside');
    expect(panelPlacement(SIDEBAR + PANEL + BESIDE_FROM - 1)).toBe('over');
  });

  it('keeps the documents\' and the library\'s full rows in landscape, and stacks them upright', () => {
    expect(fullRow(1180)).toBe(true);
    expect(fullRow(820)).toBe(false);
    expect(fullRow(FULL_ROW_FROM)).toBe(true);
  });

  it('never lays the top under the 24 point status bar the boards draw, and keeps a taller one', () => {
    // iPadOS 27 says 10 points at the top in landscape (seen on the simulator) and 24 upright; an iPhone says 62.
    expect(boardInsets({ top: 10, bottom: 20, left: 0, right: 0 })).toEqual({ top: STATUS_BAR, bottom: 20, left: 0, right: 0 });
    expect(boardInsets({ top: 24, bottom: 20, left: 0, right: 0 }).top).toBe(24);
    expect(boardInsets({ top: 62, bottom: 34, left: 0, right: 0 }).top).toBe(62);
  });
});

describe('the column at the right of the writing screen', () => {
  function column(width: number): Record<string, unknown> {
    mockWidth = width;
    let tree!: renderer.ReactTestRenderer;
    act(() => {
      tree = renderer.create(
        <SafeAreaProvider initialMetrics={{ frame: { x: 0, y: 0, width, height: 820 }, insets: { top: 10, left: 0, right: 0, bottom: 20 } }}>
          <SidePanel header={<Text>Chat</Text>} testID="panel" fromTop>
            <View />
          </SidePanel>
        </SafeAreaProvider>,
      );
    });
    const panel = tree.root.findAll((node) => node.props.testID === 'panel' && typeof node.type === 'string')[0];
    return Object.assign({}, ...[panel?.props.style].flat()) as Record<string, unknown>;
  }

  it('stands beside the text from the top of the screen in landscape', () => {
    const style = column(1180);
    expect(style['position']).toBeUndefined();
    expect(style['width']).toBe(PANEL);
    expect(style['paddingTop']).toBe(STATUS_BAR);
  });

  it('lies over the right edge of the text upright, under the bar whose button closes it, so the text keeps its column', () => {
    const style = column(820);
    expect(style).toMatchObject({ position: 'absolute', top: STATUS_BAR + BAR, right: 0, bottom: 0, width: PANEL });
  });
});

describe('every modal turns with the window', () => {
  it('lists every orientation, whatever a screen passes', () => {
    let tree!: renderer.ReactTestRenderer;
    act(() => {
      tree = renderer.create(<AppModal visible={false} transparent />);
    });
    const modal = tree.root.findByType(Modal);
    expect(modal.props.supportedOrientations).toEqual(ORIENTATIONS);
    expect(ORIENTATIONS).toEqual(expect.arrayContaining(['portrait', 'landscape-left', 'landscape-right']));
  });

  it('is the only way the app opens a React Native modal', () => {
    const direct = sources(src).filter((path) => {
      const text = readFileSync(path, 'utf8');
      return /import \{[^}]*\bModal\b[^}]*\} from 'react-native'/.test(text) || /<Modal[\s>]/.test(text);
    });
    expect(direct.map((path) => relative(src, path))).toEqual(['ui/modal.tsx']);
  });
});

describe('the screenshot builds hold an orientation', () => {
  it('reads only the two orientations it knows', () => {
    expect(orientationOf('landscape')).toBe('landscape');
    expect(orientationOf('portrait')).toBe('portrait');
    expect(orientationOf(undefined)).toBeNull();
    expect(orientationOf('upside-down')).toBeNull();
  });

  it('knows a window has turned by its shape', () => {
    expect(shaped('landscape', { width: 1180, height: 820 })).toBe(true);
    expect(shaped('landscape', { width: 820, height: 1180 })).toBe(false);
    expect(shaped('portrait', { width: 820, height: 1180 })).toBe(true);
  });

  it('is read only by the screenshot code, so a normal build turns as iOS decides', () => {
    const readers = sources(src).filter((path) => readFileSync(path, 'utf8').includes('process.env.EXPO_PUBLIC_E2E_ORIENTATION'));
    expect(readers.map((path) => relative(src, path))).toEqual(['e2e/orientation.ts']);
    const screenOrientation = sources(src).filter((path) => readFileSync(path, 'utf8').includes("from 'expo-screen-orientation'"));
    expect(screenOrientation.map((path) => relative(src, path))).toEqual(['e2e/orientation.ts']);
  });

  it('asks iOS for the whole screen only in a build that holds an orientation', () => {
    // eslint-disable-next-line @typescript-eslint/no-require-imports
    const configOf = require('../app.config.js') as (input: { config: { ios: Record<string, unknown> } }) => { ios: Record<string, unknown> };
    const config = { ios: { supportsTablet: true } };
    const saved = { e2e: process.env.EXPO_PUBLIC_E2E, orientation: process.env.EXPO_PUBLIC_E2E_ORIENTATION };
    try {
      delete process.env.EXPO_PUBLIC_E2E;
      delete process.env.EXPO_PUBLIC_E2E_ORIENTATION;
      expect(configOf({ config })).toBe(config);
      process.env.EXPO_PUBLIC_E2E = '1';
      expect(configOf({ config })).toBe(config);
      process.env.EXPO_PUBLIC_E2E_ORIENTATION = 'landscape';
      expect(configOf({ config }).ios).toEqual({ supportsTablet: true, requireFullScreen: true });
    } finally {
      if (saved.e2e === undefined) delete process.env.EXPO_PUBLIC_E2E;
      else process.env.EXPO_PUBLIC_E2E = saved.e2e;
      if (saved.orientation === undefined) delete process.env.EXPO_PUBLIC_E2E_ORIENTATION;
      else process.env.EXPO_PUBLIC_E2E_ORIENTATION = saved.orientation;
    }
  });
});

describe('the rotation proof', () => {
  const at: Held = { edits: '[{"id":"b0"}]', typed: 1, selection: '{"quote":"Nora"}', state: 'unsaved', window: { width: 1180, height: 820 } };

  it('lets the window change and nothing she wrote or chose', () => {
    expect(sameHeld(at, { ...at, window: { width: 820, height: 1180 } })).toBe(true);
    expect(sameHeld(at, { ...at, edits: '[{"id":"b0","text":"x"}]' })).toBe(false);
    expect(sameHeld(at, { ...at, selection: null })).toBe(false);
    expect(sameHeld(at, { ...at, state: 'saved' })).toBe(false);
    expect(sameHeld(at, { ...at, typed: 2 })).toBe(false);
  });
});

import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import renderer, { act } from 'react-test-renderer';

import type { LinkState, MacFacts } from '../src/model/link';
import { Settings } from '../src/screens/Settings';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';

let mockHub: { mac: { name: string } | null; state: LinkState; facts: MacFacts | null; refresh: () => Promise<void> };
jest.mock('../src/lib/hub-context', () => ({ useHub: () => mockHub }));
jest.mock('../src/screens/PairingSheet', () => ({ PairingSheet: () => null }));
jest.mock('expo-router', () => ({ router: { navigate: jest.fn(), push: jest.fn() } }));
jest.mock('react-native/Libraries/Utilities/useWindowDimensions', () => ({
  __esModule: true,
  default: () => ({ width: 393, height: 852, scale: 3, fontScale: 1 }),
}));

/** The words the screen shows for each row of the Conexiones group, as one line each. */
function rows(): string[] {
  let tree!: renderer.ReactTestRenderer;
  act(() => {
    tree = renderer.create(
      <SafeAreaProvider initialMetrics={{ frame: { x: 0, y: 0, width: 393, height: 852 }, insets: { top: 59, left: 0, right: 0, bottom: 34 } }}>
        <KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon].map(vivariumGroup)}>
          <Settings />
        </KimenThemeProvider>
      </SafeAreaProvider>,
    );
  });
  const lines = ['mac-row', 'claude-row', 'codex-row'].map((id) => {
    const row = tree.root.findAll((node) => node.props.testID === id && typeof node.type === 'string')[0];
    const words = (row?.findAll((node) => String(node.type) === 'Text') ?? []).map((text) => text.children.join(''));
    return words.join(' · ');
  });
  const connect = tree.root.findAll((node) => node.props.testID === 'connect-mac' && typeof node.type === 'string').length;
  return [...lines, connect > 0 ? 'Conectar' : ''];
}

const mac = { name: 'Mac de prueba' };

describe('Ajustes › Conexiones', () => {
  it('says the Mac is reached by the wifi, and Claude and Codex as the Mac said', () => {
    mockHub = { mac, state: { kind: 'connected', route: 'wifi' }, facts: { name: 'Mac de prueba', claude: true, codex: false }, refresh: async () => undefined };
    const [macRow, claude, codex, connect] = rows();
    expect(macRow).toContain('Tu Mac');
    expect(macRow).toContain('Conectado por la wifi');
    expect(claude).toContain('en el Mac');
    expect(claude).toContain('Conectada');
    expect(codex).toContain('Sin conectar');
    expect(connect).toBe('');
  });

  it('says Tailscale when that is the way', () => {
    mockHub = { mac, state: { kind: 'connected', route: 'tailscale' }, facts: { name: 'Mac de prueba', claude: false, codex: false }, refresh: async () => undefined };
    expect(rows()[0]).toContain('Conectado por Tailscale');
  });

  it('says there is no connection, and shows nothing about Claude and Codex it does not know', () => {
    mockHub = { mac, state: { kind: 'offline' }, facts: null, refresh: async () => undefined };
    const [macRow, claude, codex, connect] = rows();
    expect(macRow).toContain('Sin conexión');
    expect(claude).not.toContain('Conectada');
    expect(codex).not.toContain('Conectada');
    expect(connect).toBe('');
  });

  it('offers to connect when no Mac is paired, or when the Mac has forgotten this phone', () => {
    mockHub = { mac: null, state: { kind: 'none' }, facts: null, refresh: async () => undefined };
    expect(rows()[3]).toBe('Conectar');
    mockHub = { mac, state: { kind: 'forgotten' }, facts: null, refresh: async () => undefined };
    const [macRow, , , connect] = rows();
    expect(macRow).toContain('Sin conexión');
    expect(connect).toBe('Conectar');
  });
});

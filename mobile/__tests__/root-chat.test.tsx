import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import renderer, { act } from 'react-test-renderer';

import type { ChatController } from '../src/features/team/use-chat';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';

const PART = 'branches/ep4-the-storm/ch-07-iris/part-1.md';
const mockUseChat = jest.fn();
const controller = { standing: 'ready', conversations: [], queued: [], current: null, trouble: null, deciding: null, lost: false, load: jest.fn(async () => undefined), send: jest.fn(async () => true), decide: jest.fn(), stop: jest.fn(), pick: jest.fn(), running: false, conversationId: null } as unknown as ChatController;

jest.mock('expo-router', () => ({ useFocusEffect: () => undefined, router: { navigate: jest.fn(), push: jest.fn() } }));
jest.mock('../src/features/team/use-chat', () => ({ useChat: (...args: unknown[]) => mockUseChat(...args) }));
jest.mock('../src/space/space-context', () => ({ useSpace: () => ({ space: {} }) }));
jest.mock('../src/features/team/ai-context', () => ({ useAi: () => ({ queue: [], client: null, refresh: jest.fn(), standing: 'ready' }) }));
jest.mock('react-native/Libraries/Utilities/useWindowDimensions', () => ({
  __esModule: true,
  default: () => ({ width: 393, height: 852, scale: 3, fontScale: 1 }),
}));

const { RootChat } = require('../src/features/roots/RootChat') as typeof import('../src/features/roots/RootChat');

describe('the chat a root’s page opens', () => {
  it('is the part’s chat, told the root is open, with the desktop’s words for the root and no draft to ask for', () => {
    mockUseChat.mockReturnValue(controller);
    let tree!: renderer.ReactTestRenderer;
    act(() => {
      tree = renderer.create(
        <SafeAreaProvider initialMetrics={{ frame: { x: 0, y: 0, width: 393, height: 852 }, insets: { top: 59, left: 0, right: 0, bottom: 34 } }}>
          <KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon].map(vivariumGroup)}>
            <RootChat work="tidewater" part={PART} name="Nora" wide={false} onClose={() => undefined} />
          </KimenThemeProvider>
        </SafeAreaProvider>,
      );
    });
    const [ports, panel] = mockUseChat.mock.calls[0] as [{ work: string; part: string }, string];
    expect(ports).toMatchObject({ work: 'tidewater', part: PART });
    expect(panel).toBe('raiz');
    const input = tree.root.findAll((node) => node.props.testID === 'chat-input' && typeof node.type !== 'string')[0];
    expect(input?.props.value).toBe('Sobre «Nora»: ');
    expect(tree.root.findAll((node) => node.props.testID === 'chat-draft')).toHaveLength(0);
    // Nothing is sent until she sends it.
    expect(controller.send).not.toHaveBeenCalled();
  });
});

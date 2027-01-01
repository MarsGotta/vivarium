// The redesigned Tu voz (P14, boards iPhoneVoz, iPhoneVozRasgo, iPhoneVozIdeal, iPadVoz, iPadVozRasgo): traits with their own editor, the
// ideal voice with its passages and notes, and the proposals the Mac brings. Every change is the desktop's `change_voice`.
import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import { Alert } from 'react-native';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import renderer, { act } from 'react-test-renderer';
import type { VoiceView } from '@engine/bindings';

import { watchWrites } from '../src/space/space-writes';
import { fieldEdits, fieldText } from '../src/features/voice/voice-model';
import { Voice } from '../src/features/voice/Voice';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';
import voiceJson from './payloads/voice.json';

const base = voiceJson as unknown as VoiceView;
let mockView: VoiceView = base;
const mockSpace = {
  voice: () => JSON.stringify(mockView),
  changeVoice: jest.fn((_kind: string, _action: string) => JSON.stringify(mockView)),
  declineVoice: jest.fn(),
  voiceHistory: jest.fn(() => '[]'),
  voiceSentences: jest.fn(() => JSON.stringify([{ workId: 'tidewater', branchId: 'b', label: '8 (II)', text: 'La barca golpeaba.' }])),
};
const mockClient = { ask: jest.fn(), submit: jest.fn(), discard: jest.fn() };
/** Told of each change that was written: it goes to the Mac. */
const mockWrote = jest.fn();
const mockWatched = watchWrites(mockSpace, mockWrote);
let mockStanding = 'ready';
jest.mock('expo-file-system', () => require('../jest/files-fake').files);
jest.mock('../src/platform/record', () => ({ gaveUp: () => undefined }));
jest.mock('../src/space/space-context', () => ({ useSpace: () => ({ space: mockWatched }) }));
jest.mock('../src/features/phone/use-sync', () => ({ useSync: () => ({ now: jest.fn() }) }));
jest.mock('../src/space/use-work', () => ({ useWork: () => ({ work: { id: 'tidewater', title: 'Tidewater' } }) }));
jest.mock('../src/features/team/ai-context', () => ({ useAi: () => ({ standing: mockStanding, client: mockClient, queue: [], refresh: jest.fn(), onSent: () => () => undefined }) }));
jest.mock('expo-router', () => ({ useFocusEffect: () => undefined, router: { navigate: jest.fn(), push: jest.fn(), back: jest.fn(), canGoBack: () => true }, useLocalSearchParams: () => ({}) }));
let mockWidth = 393;
jest.mock('react-native/Libraries/Utilities/useWindowDimensions', () => ({
  __esModule: true,
  default: () => ({ width: mockWidth, height: mockWidth > 700 ? 820 : 852, scale: 2, fontScale: 1 }),
}));

let tree!: renderer.ReactTestRenderer;
async function render(width = 393) {
  mockWidth = width;
  await act(async () => {
    tree = renderer.create(
      <SafeAreaProvider initialMetrics={{ frame: { x: 0, y: 0, width, height: 820 }, insets: { top: 24, left: 0, right: 0, bottom: 20 } }}>
        <KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon].map(vivariumGroup)}>
          <Voice />
        </KimenThemeProvider>
      </SafeAreaProvider>,
    );
  });
  await settle();
}

/** The reads through the bridge run a turn after the screen paints. */
const settle = () => act(async () => void jest.advanceTimersByTime(1));

const found = (id: string) => tree.root.findAll((node) => node.props.testID === id);
async function press(id: string) {
  const target = found(id).find((node) => typeof node.props.onPress === 'function');
  if (!target) throw new Error(`no ${id}`);
  await act(async () => target.props.onPress());
  await settle();
}
const field = (id: string) => {
  const target = found(id).find((node) => typeof node.props.onChangeText === 'function');
  if (!target) throw new Error(`no ${id}`);
  return target;
};
async function write(id: string, text: string) {
  await act(async () => field(id).props.onChangeText(text));
  await act(async () => field(id).props.onBlur());
  await settle();
}
const actions = () => mockSpace.changeVoice.mock.calls.map((call) => JSON.parse(call[1]) as Record<string, unknown>);
const words = () => JSON.stringify(tree.toJSON());
const first = base.kinds[0]!.items[0]!;

const proposal = {
  workId: 'tidewater',
  branchId: 'branches/ep4/part-1.md',
  id: 'p1',
  toward: 'current',
  text: 'Cierra en lo que cambia.',
  quote: 'La barca se fue.',
  cut: null,
  evidence: null,
  how: 'No explica lo que viene después.',
  replaces: null,
  replacedHow: '',
  quotes: [],
  agent: null,
  level: { noun: 'capítulo', gender: 'masculine' },
  number: 8,
  place: '8 (I)',
  kind: 'narrative',
  towardDeclared: false,
};

beforeEach(() => {
  jest.useFakeTimers();
  jest.clearAllMocks();
  mockView = base;
  (require('../jest/files-fake') as typeof import('../jest/files-fake')).disk.clear();
  mockStanding = 'ready';
  mockClient.ask.mockResolvedValue({ kind: 'away' });
});
afterEach(() => {
  act(() => tree.unmount());
  jest.useRealTimers();
});

describe('E77: a trait', () => {
  it('opens from the list and «Quiero cambiarlo» is saved at once, with no save button', async () => {
    await render();
    await press('trait-narrative-0');
    await press('trait-change');
    expect(actions()).toEqual([{ type: 'markTrait', at: { index: 0, stamp: first.stamp }, change: true }]);
    expect(mockWrote).toHaveBeenCalledTimes(1);
    expect(found('save-voice')).toHaveLength(0);
  });

  it('stays in the current voice and shows in La distancia', async () => {
    mockView = { ...base, kinds: base.kinds.map((kind, at) => (at === 0 ? { ...kind, items: kind.items.map((item, index) => (index === 0 ? { ...item, change: true } : item)) } : kind)) };
    await render();
    expect(words()).toContain('Quiero cambiarlo');
    await press('seg-distance');
    expect(words()).toContain('Cerca de la cabeza de quien mira');
  });

  it('writes what she types in «Cómo es» when she leaves it, over what it said', async () => {
    await render();
    await press('trait-narrative-0');
    await write('trait-how', 'Nunca sabe más que ella.');
    expect(actions()).toEqual([
      { type: 'writeTrait', at: { index: 0, stamp: first.stamp }, whenNot: false, was: first.how, edits: fieldEdits(first.howBlocks, 'Nunca sabe más que ella.') },
    ]);
  });

  it('writes nothing for a field or a name she only looked at', async () => {
    await render();
    await press('trait-narrative-0');
    await act(async () => field('trait-how').props.onBlur());
    await act(async () => field('trait-name').props.onBlur());
    expect(mockSpace.changeVoice).not.toHaveBeenCalled();
  });

  it('only reads a text with formatting, so that nothing of it is dropped', () => {
    const bold = [{ kind: 'paragraph' as const, id: 'b0', runs: [{ text: 'Seco', bold: true, italic: false, strike: false, code: false, link: null }] }];
    expect(fieldText(bold)).toBeNull();
  });

  it('adds a trait by its name', async () => {
    await render();
    await press('add-trait-narrative');
    await write('trait-name', 'Cierra pronto');
    expect(actions()).toEqual([{ type: 'addTrait', name: 'Cierra pronto', how: [], whenNot: [] }]);
  });

  it('removes a trait only after she confirms', async () => {
    const alert = jest.spyOn(Alert, 'alert').mockImplementation((_title, _body, buttons) => buttons?.at(-1)?.onPress?.());
    await render();
    await press('trait-narrative-0');
    await press('trait-more');
    await press('trait-remove');
    expect(actions()).toEqual([{ type: 'removeTrait', at: { index: 0, stamp: first.stamp } }]);
    alert.mockRestore();
  });

  it('adds a passage found in her parts', async () => {
    await render();
    await press('trait-narrative-0');
    await press('trait-add-passage');
    await act(async () => field('passage-search').props.onChangeText('barca'));
    await press('passage-found');
    expect(actions()).toEqual([{ type: 'addExample', at: { index: 0, stamp: first.stamp }, example: { text: 'La barca golpeaba.', workId: 'tidewater', branchId: 'b' } }]);
  });

  it('keeps the list beside the trait on the iPad', async () => {
    await render(1180);
    await press('trait-narrative-0');
    expect(found('trait-list').length).toBeGreaterThan(0);
    await press('list-narrative-1');
    expect(field('trait-name').props.value).toBe(base.kinds[0]!.items[1]!.name);
  });
});

describe('a text of her voice that cannot be written', () => {
  const full = (): string => {
    throw new Error('no space left on device');
  };
  const typed = 'Nunca sabe más que ella.';

  it('is not told as changed from outside, and is there to be written when she comes back to it', async () => {
    await render();
    await press('trait-narrative-0');
    mockSpace.changeVoice.mockImplementationOnce(full).mockImplementationOnce(full);
    await write('trait-how', typed);
    expect(words()).not.toContain('Este texto ha cambiado');
    expect(field('trait-how').props.value).toBe(typed);
    await press('nav-back');
    mockSpace.changeVoice.mockClear();
    await press('trait-narrative-0');
    expect(field('trait-how').props.value).toBe(typed);
    await act(async () => jest.advanceTimersByTime(800));
    expect(actions()).toEqual([
      { type: 'writeTrait', at: { index: 0, stamp: first.stamp }, whenNot: false, was: first.how, edits: fieldEdits(first.howBlocks, typed) },
    ]);
  });

  it('does not go over what the file says by then until she writes again', async () => {
    await render();
    await press('trait-narrative-0');
    mockSpace.changeVoice.mockImplementationOnce(full).mockImplementationOnce(full);
    await write('trait-how', typed);
    await press('nav-back');
    const changed = { ...first, how: 'Otra cosa.' };
    mockView = { ...base, kinds: base.kinds.map((kind, at) => (at === 0 ? { ...kind, items: [changed, ...kind.items.slice(1)] } : kind)) };
    mockSpace.changeVoice.mockClear();
    // The app is opened again, and reads what the files say by then.
    act(() => tree.unmount());
    await render();
    await press('trait-narrative-0');
    expect(field('trait-how').props.value).toBe(typed);
    expect(words()).toContain('Ahora dice: «Otra cosa.»');
    await act(async () => jest.advanceTimersByTime(800));
    await press('nav-back');
    expect(mockSpace.changeVoice).not.toHaveBeenCalled();
  });
});

describe('a pasted passage', () => {
  it('stays in its sheet when it cannot be saved, and is added on the next press', async () => {
    await render();
    await press('trait-narrative-0');
    await press('trait-add-passage');
    await act(async () => field('passage-paste').props.onChangeText('La campana sonó una sola vez.'));
    mockSpace.changeVoice.mockImplementationOnce(() => {
      throw new Error('disk');
    });
    await press('passage-add');
    expect(field('passage-paste').props.value).toBe('La campana sonó una sola vez.');
    await press('passage-add');
    expect(actions().at(-1)).toMatchObject({ type: 'addExample', example: { text: 'La campana sonó una sola vez.' } });
    expect(found('passage-paste')).toHaveLength(0);
  });
});

describe('the ideal voice', () => {
  it('keeps what she declares and the note on a passage', async () => {
    await render();
    await press('seg-ideal');
    await write('declared-narrative', 'Seca y cercana.');
    await write('passage-note', 'El gesto carga la frase.');
    expect(actions().map((action) => action.type)).toEqual(['declare', 'setNote']);
  });

  it('shows the passage marked last first, and names each by its place in the file', async () => {
    const [first] = base.kinds;
    const marked = (date: string, text: string) => ({ date, text, place: '8 (II)', note: '', own: false, at: null });
    mockView = { ...base, kinds: [{ ...first!, passages: [marked('2026-12-02', 'La marcada antes.'), marked('2026-12-13', 'La marcada después.')] }] } as unknown as VoiceView;
    await render();
    await press('seg-ideal');
    const shown = tree.root.findAll((node) => typeof node.type === 'string' && /^La marcada/.test([node.props.children].join(''))).map((node) => [node.props.children].join(''));
    expect(shown).toEqual(['La marcada después.', 'La marcada antes.']);
    await press('passage-remove');
    expect(actions()).toEqual([{ type: 'removePassage', index: 1, text: 'La marcada después.' }]);
  });

  it('says no count of the passages when there is none', async () => {
    const [first] = base.kinds;
    mockView = { ...base, kinds: [{ ...first!, passages: [] }] };
    await render();
    await press('seg-ideal');
    expect(words()).not.toContain('0 pasajes');
  });
});

describe('a proposal of a close', () => {
  const asked = () => mockClient.ask.mock.calls.map((call) => JSON.parse(call[0] as string) as { type: string; step?: Record<string, unknown> });
  const reply = { kind: 'reply', reply: { type: 'polish', polish: false, pending: [proposal] } };

  it('comes from the Mac, and is accepted edited through the close’s own decision', async () => {
    mockClient.ask.mockImplementation((call: string) => Promise.resolve(call.includes('"close"') ? { kind: 'reply', reply: { type: 'close' } } : reply));
    await render();
    await press('voice-proposal-card');
    expect(mockSpace.changeVoice).not.toHaveBeenCalled();
    await press('proposal-edit');
    await act(async () => field('proposal-how').props.onChangeText('Corta en el cambio.'));
    await press('proposal-accept');
    expect(asked().find((call) => call.type === 'close')?.step).toEqual({ kind: 'decide', proposalId: 'p1', choice: { kind: 'accept', edited: 'Cierra en lo que cambia.\nCorta en el cambio.' } });
  });

  it('is rejected as not hers, and remembered so', async () => {
    mockClient.ask.mockImplementation((call: string) => Promise.resolve(call.includes('"close"') ? { kind: 'reply', reply: { type: 'close' } } : reply));
    await render();
    await press('voice-proposal-card');
    await press('proposal-reject');
    await press('reason-notMe');
    await press('proposal-reject-confirm');
    expect(asked().find((call) => call.type === 'close')?.step).toEqual({ kind: 'decide', proposalId: 'p1', choice: { kind: 'reject', reason: null } });
    expect(mockSpace.declineVoice).toHaveBeenCalledWith('Cierra en lo que cambia.');
  });

  it('cannot be decided while the Mac is away, and says so', async () => {
    mockStanding = 'away';
    mockView = { ...base, pending: [proposal] as unknown as VoiceView['pending'] };
    await render();
    await press('voice-proposal-card');
    expect(found('proposal-away').length).toBeGreaterThan(0);
    expect(found('proposal-accept').some((node) => node.props.disabled)).toBe(true);
  });
});

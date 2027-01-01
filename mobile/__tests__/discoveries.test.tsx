// «Descubrimientos» on the iPhone and the iPad (P22, P5, P19): what it shows of the engine's read and what her presses ask of the
// bridge. The read is of the invented story: the cartas of Iris, over three parts.
import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import type { ReactElement, ReactNode } from 'react';
import renderer, { act } from 'react-test-renderer';
import type { Discoveries, RootCatalogue } from '../../ui/src/engine/bindings';

import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';

let mockWidth = 393;
let mockSpace: ReturnType<typeof bridge> | null = null;
let mockParams: Record<string, string> = { work: 'mareas' };
const mockNavigate = jest.fn();
const mockPush = jest.fn();
jest.mock('expo-router', () => ({ useLocalSearchParams: () => mockParams, useFocusEffect: () => undefined, router: { navigate: (to: unknown) => mockNavigate(to), back: jest.fn(), push: (to: unknown) => mockPush(to) } }));
jest.mock('../src/space/space-context', () => ({ useSpace: () => ({ space: mockSpace, reading: null, current: null }) }));
jest.mock('../src/features/roots/use-roots', () => ({ useCatalogue: () => ({ catalogue: null }) }));
jest.mock('react-native/Libraries/Utilities/useWindowDimensions', () => ({ __esModule: true, default: () => ({ width: mockWidth, height: 852, scale: 3, fontScale: 1 }) }));
jest.mock('react-native-safe-area-context', () => ({ useSafeAreaInsets: () => ({ top: 0, left: 0, right: 0, bottom: 0 }), SafeAreaProvider: ({ children }: { children: ReactNode }) => children, SafeAreaView: ({ children }: { children: ReactNode }) => children }));
jest.mock('../src/features/search/strip', () => ({ SearchStrip: () => null }));
jest.mock('../src/features/search/found', () => ({ FoundUnlisted: () => null, inKnowledge: () => false }));
jest.mock('../src/shell/bar', () => ({ WideBar: ({ children }: { children: ReactNode }) => children }));
jest.mock('../src/ui/wide', () => ({ Detail: ({ children }: { children: ReactNode }) => children }));
jest.mock('../src/ui/phone', () => ({ NavBar: ({ actions }: { actions: ReactNode }) => actions, PhoneScreen: ({ children }: { children: ReactNode }) => children }));
jest.mock('../src/ui/frame', () => ({
  PhoneSheet: ({ children, testID }: { children: ReactNode; testID: string }) => {
    const { View } = jest.requireActual('react-native');
    return <View testID={testID}>{children}</View>;
  },
  SidePanel: ({ children, testID, header }: { children: ReactNode; testID: string; header: ReactNode }) => {
    const { View } = jest.requireActual('react-native');
    return (
      <View testID={testID}>
        {header}
        {children}
      </View>
    );
  },
}));
jest.mock('../src/features/roots/NewRoot', () => ({ NewRoot: () => null }));
jest.mock('../src/features/roots/RootChat', () => ({ RootChat: () => null }));

const { DiscoveriesScreen } = require('../src/features/story/discoveries/Discoveries') as typeof import('../src/features/story/discoveries/Discoveries');
const { PrepareScene } = require('../src/features/story/discoveries/prepare-scene') as typeof import('../src/features/story/discoveries/prepare-scene');
const { NamedEarly } = require('../src/features/story/discoveries/named-early') as typeof import('../src/features/story/discoveries/named-early');
const { FoundInParts, FoundLines } = require('../src/features/documents/outline/found') as typeof import('../src/features/documents/outline/found');

const read: Discoveries = {
  readerOnly: false,
  level: 'chapter',
  groups: [{ label: '1', title: 'Mareas', name: '1 · Mareas' }, { label: '2', title: null, name: '2' }],
  parts: [
    { id: 'uno.md', label: '1', group: 0, published: true },
    { id: 'dos.md', label: '2', group: 0, published: false },
    { id: 'tres.md', label: '3', group: 1, published: false },
  ],
  here: 1,
  people: [{ id: 'nora', name: 'Nora Vance' }, { id: 'iris', name: 'Iris Calloway' }, { id: 'theo', name: 'Theo Marlow' }],
  secrets: [
    {
      id: 'cartas',
      name: 'Las cartas',
      line: null,
      consequence: 'Nora deja de escribir.',
      clues: [{ part: 0, text: 'Un sello sin fecha.' }],
      claims: [
        { who: 'iris', know: 'knows', since: 0, always: false, planned: null, believes: null, sentence: 'Iris abre la caja.' },
        { who: 'nora', know: null, since: null, always: false, planned: { know: 'knows', at: 2 }, believes: 'que se perdieron', sentence: null },
        { who: 'theo', know: null, since: null, always: false, planned: { know: 'knows', at: null }, believes: null, sentence: null },
      ],
      unnamed: null,
      named: null,
      trail: [],
      open: true,
    },
  ],
  moments: [
    { secret: 0, who: ['iris'], know: 'knows', at: 0, pending: false, when: 'past', was: null },
    { secret: 0, who: ['nora'], know: 'knows', at: 2, pending: true, when: 'coming', was: null },
    { secret: 0, who: ['theo'], know: 'knows', at: null, pending: true, when: 'undecided', was: '2' },
  ],
  looks: [{ kind: 'knowsFirst', secret: 0, who: 'nora', know: 'knows', at: 1, other: 2, key: 'k1', fact: 'f1' }],
  unit: { noun: 'parte', feminine: true },
};

const guide: Discoveries = {
  ...read,
  readerOnly: true,
  people: [],
  secrets: [
    {
      id: 'marea',
      name: 'Marea viva',
      line: 'La que sube más de lo normal.',
      consequence: null,
      clues: [],
      claims: [],
      unnamed: null,
      named: 0,
      trail: [{ kind: 'named', at: 0, sentence: 'Habrá marea viva.' }, { kind: 'explained', at: 2, sentence: 'Una marea viva es…' }],
      open: true,
    },
  ],
  moments: [{ secret: 0, who: ['reader'], know: 'knows', at: 2, pending: true, when: 'coming', was: null }],
  looks: [{ kind: 'namedFirst', secret: 0, who: null, know: 'knows', at: 0, other: 2, key: 'k2', fact: 'f2' }],
};

/** A bridge that answers with `what` and keeps what is asked of it. */
function bridge(what: Discoveries) {
  return {
    discoveries: jest.fn(() => JSON.stringify(what)),
    whoKnows: jest.fn(() => JSON.stringify({ people: what.people, secrets: [], notes: [] })),
    documentView: jest.fn((): string => {
      throw new Error('no outline');
    }),
    workViews: jest.fn(() => JSON.stringify({ route: false })),
    changeDiscovery: jest.fn((_work: string, _root: string, _change: string) => JSON.stringify({ undo: 'u1', written: false, wasPlanned: null })),
    setMetricsAside: jest.fn((_work: string, _change: string) => 'Done'),
    undoAddition: jest.fn(),
    removeNote: jest.fn((_work: string, _id: string, _revision: string) => undefined),
    rememberRoute: jest.fn(),
  };
}

function draw(node: ReactElement): renderer.ReactTestRenderer {
  let tree!: renderer.ReactTestRenderer;
  act(() => void (tree = renderer.create(<KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon].map(vivariumGroup)}>{node}</KimenThemeProvider>)));
  return tree;
}

function screen(what: Discoveries, width = 393): renderer.ReactTestRenderer {
  mockWidth = width;
  mockSpace = bridge(what);
  return draw(<DiscoveriesScreen />);
}

const text = (tree: renderer.ReactTestRenderer) =>
  tree.root
    .findAll((node) => String(node.type) === 'Text')
    .map((node) => node.children.map((child) => (typeof child === 'string' ? child : '')).join(''))
    .join('\n');
const has = (tree: renderer.ReactTestRenderer, id: string) => tree.root.findAll((node) => node.props.testID === id).length > 0;
const press = (tree: renderer.ReactTestRenderer, id: string) => {
  const found = tree.root.findAll((node) => node.props.testID === id && typeof node.props.onPress === 'function')[0];
  if (!found) throw new Error(`nothing to press: ${id}`);
  act(() => void (found.props.onPress as () => void)());
};
const asked = () => mockSpace!.changeDiscovery.mock.calls.map((call) => JSON.parse(call[2]) as unknown);

beforeEach(() => {
  mockParams = { work: 'mareas' };
  jest.clearAllMocks();
});

it('shows each moment by when it happens, with who reads always there (E142, E169)', () => {
  const tree = screen(read);
  for (const id of ['group-coming', 'group-undecided', 'past', 'whose-reader', 'whose-nora']) expect(has(tree, id)).toBe(true);
  expect(text(tree)).toContain('Nora se entera.');
  expect(text(tree)).toContain('Elegir');
  expect(has(tree, 'discovery-sheet')).toBe(false);
});

it('chooses where in the sheet, writes it in the root and offers to undo it (E142, E169)', () => {
  const tree = screen(read);
  press(tree, 'moment-cartas-theo-to');
  expect(has(tree, 'discovery-sheet')).toBe(true);
  press(tree, 'choice-3');
  expect(asked()).toEqual([{ kind: 'place', who: 'theo', know: 'knows', part: 'tres.md' }]);
  expect(has(tree, 'discovery-sheet')).toBe(false);
  press(tree, 'discovery-notice-act');
  expect(mockSpace!.undoAddition).toHaveBeenCalledWith('mareas', 'u1');
});

it('asks for the sentence once a moment is placed in a part already written (E142)', () => {
  const tree = screen(read);
  mockSpace!.changeDiscovery.mockReturnValueOnce(JSON.stringify({ undo: 'u1', written: true, wasPlanned: null }));
  press(tree, 'moment-cartas-theo-to');
  press(tree, 'choice-2');
  press(tree, 'discovery-notice-act');
  expect(mockPush).toHaveBeenCalledWith({ pathname: '/escribir', params: { work: 'mareas', part: 'dos.md' } });
});

it('says so and can try again when it could not be written (E169)', () => {
  const tree = screen(read);
  mockSpace!.changeDiscovery.mockImplementationOnce(() => {
    throw new Error('stale');
  });
  press(tree, 'moment-cartas-nora-to');
  press(tree, 'choice-2');
  expect(has(tree, 'discovery-notice')).toBe(true);
  press(tree, 'discovery-notice-act');
  expect(asked()).toHaveLength(2);
});

it('slides a row on the iPhone to choose where, and each root is a card with its line down (E175)', () => {
  const tree = screen(read);
  const row = tree.root.findAll((node) => node.props.testID === 'slide-moment-cartas-nora-to' && typeof node.props.onAccessibilityAction === 'function')[0]!;
  act(() => void (row.props.onAccessibilityAction as () => void)());
  expect(has(tree, 'choices')).toBe(true);
  press(tree, 'seg-path');
  expect(has(tree, 'line-cartas')).toBe(true);
  expect(mockSpace!.rememberRoute).toHaveBeenCalledWith('mareas', true);
});

it('keeps what was chosen on «Recorrido» and tells its history, at the right on the iPad (E170)', () => {
  const tree = screen(read, 1180);
  expect(has(tree, 'discovery-side')).toBe(true);
  press(tree, 'seg-path');
  press(tree, 'line-head-cartas');
  expect(has(tree, 'history')).toBe(true);
  expect(text(tree)).toContain('Iris abre la caja.');
  press(tree, 'open-root');
  expect(mockPush).toHaveBeenCalledWith({ pathname: '/raiz', params: { work: 'mareas', root: 'cartas' } });
});

it('waits for a press on an iPad too narrow to hold the column beside the views (E170)', () => {
  const tree = screen(read, 820);
  expect(has(tree, 'discovery-side')).toBe(false);
  press(tree, 'moment-cartas-nora-to');
  expect(has(tree, 'discovery-side')).toBe(true);
});

it('says where a moment was when its part is gone, under «Sin decidir dónde» (E173)', () => {
  expect(text(screen(read))).toContain('Estaba en 2');
});

it('shows under «Para mirar» who knows before suspecting, and takes her to choose (E174)', () => {
  const tree = screen(read);
  expect(has(tree, 'glances')).toBe(true);
  press(tree, 'glance-choose-cartas');
  expect(has(tree, 'choices')).toBe(true);
});

it('speaks of what is explained in a guide, with what is named before (E159, E160)', () => {
  const tree = screen(guide);
  expect(has(tree, 'whose')).toBe(false);
  expect(has(tree, 'glances')).toBe(true);
  press(tree, 'glance-go-marea');
  expect(mockPush).toHaveBeenCalledWith({ pathname: '/escribir', params: { work: 'mareas', part: 'uno.md' } });
  press(tree, 'glance-marea-namedFirst');
  expect(has(tree, 'guide')).toBe(true);
  press(tree, 'panel-fine');
  expect(JSON.parse(mockSpace!.setMetricsAside.mock.calls[0]![1])).toEqual({ kind: 'question', key: 'k2', fact: 'f2' });
});

it('says what is named before it is explained and sets it aside (E160)', () => {
  mockSpace = bridge(guide);
  const tree = draw(<NamedEarly work="mareas" />);
  expect(text(tree)).toContain('Marea viva');
  press(tree, 'named-fine-k2');
  expect(mockSpace.setMetricsAside).toHaveBeenCalledTimes(1);
  mockSpace = bridge(guide);
  expect(has(draw(<NamedEarly work="mareas" part="dos.md" />), 'named-early')).toBe(false);
});

it('says in «Preparar», open, what is found out here and leads to the view (E171)', () => {
  mockSpace = bridge(read);
  const tree = draw(<PrepareScene work="mareas" part="tres.md" names={[]} catalogue={undefined} />);
  expect(has(tree, 'prepare-scene')).toBe(true);
  expect(text(tree)).toContain('Nora se entera');
  press(tree, 'see-discoveries');
  expect(mockNavigate).toHaveBeenCalledWith({ pathname: '/quien-sabe', params: { work: 'mareas' } });
});

it('names everyone in the scene of «Preparar», also who no secret lists (E171)', () => {
  mockSpace = bridge(read);
  const people = [{ id: 'iris', name: 'Iris Calloway' }, { id: 'roots/characters/lena.md', name: 'Lena Marsh' }];
  const catalogue = {
    types: [{ id: 'person', relationMember: true }],
    roots: people.map((one) => ({ ...one, typeId: 'person', aliases: [] })),
  } as unknown as RootCatalogue;
  const names = people.map(({ name }) => ({ name, mentioned: true, planned: false })) as unknown as Parameters<typeof PrepareScene>[0]['names'];
  const said = text(draw(<PrepareScene work="mareas" part="dos.md" names={names} catalogue={catalogue} />));
  expect(said).toContain('Entre Iris y Lena');
  expect(said).toContain('Iris calla');
  expect(said).not.toContain('.md');
});

it('says on each part of the outline what is found out there (E173)', () => {
  mockSpace = bridge(read);
  const tree = draw(
    <FoundInParts work="mareas" after={null}>
      <FoundLines branch="tres.md" />
    </FoundInParts>,
  );
  expect(text(tree)).toContain('Nora se entera · Las cartas');
});

it('asks before taking an old note out, and takes its file out with the revision she saw (P22)', () => {
  mockWidth = 393;
  mockSpace = bridge(read);
  const note = { id: 'notebook/vieja.md', title: 'Lo de las cartas', who: 'Nora', until: null, phrases: [], legacy: false, revision: 'r1' };
  mockSpace.whoKnows.mockReturnValue(JSON.stringify({ people: read.people, secrets: [], notes: [note] }));
  const tree = draw(<DiscoveriesScreen />);
  press(tree, 'remove-notebook/vieja.md');
  expect(text(tree)).toContain('¿Quitar «Lo de las cartas»?');
  expect(mockSpace.removeNote).not.toHaveBeenCalled();
  press(tree, 'old-note-remove');
  expect(mockSpace.removeNote).toHaveBeenCalledWith('mareas', 'notebook/vieja.md', 'r1');
  expect(has(tree, 'old-note-question')).toBe(false);
});

it('names the person in the question of the panel, and keeps what can be done with the moment (E142)', () => {
  const tree = screen(read);
  press(tree, 'moment-cartas-theo-to');
  expect(text(tree)).toContain('¿Dónde se entera');
  expect(has(tree, 'turn')).toBe(true);
});

it('E175 · a guide’s line has a row for each place, with its name, and the first one marked as met too early', () => {
  const tree = screen(guide);
  press(tree, 'seg-path');
  expect(text(tree)).toContain('Se nombra');
  expect(text(tree)).toContain('Se explica');
  expect(has(tree, 'step-marea-0')).toBe(true);
  expect(has(tree, 'step-marea-1')).toBe(true);
  expect(has(tree, 'trace-early')).toBe(true);
  press(tree, 'step-marea-0');
  expect(has(tree, 'guide')).toBe(true);
  expect(has(tree, 'trail-1')).toBe(true);
});

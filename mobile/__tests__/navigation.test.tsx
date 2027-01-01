// Where everything is: the Árbol always at hand (first in the iPhone's Ramas, fixed over the tabs of the iPad's sidebar), which tab each
// place belongs to, the sidebar that folds beside the documents, and Mapa and Métricas always in the iPad's bar.
import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import { Text } from 'react-native';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import renderer, { act } from 'react-test-renderer';
import type { WorkView } from '@engine/bindings';

import { es } from '@ui/copy/es';

import { docTitle } from '../src/features/documents/docs';
import ShellLayout from '../src/app/(shell)/_layout';
import { barWords, panelPlacement, partBar } from '../src/platform/layout';
import { PartMenu } from '../src/features/writing/part-menu';
import { toolsFor } from '../src/platform/bar-fit';
import { WriteBar } from '../src/features/writing/write-parts';
import { chooseSidebar, modeAfter, phoneTab, showsTabs, sidebarShown } from '../src/shell/shell';
import { treePages } from '../src/features/tree/tree-pages';
import { Document } from '../src/features/documents/Document';
import { PhoneBranches } from '../src/features/tree/Branches';
import { Cuaderno } from '../src/features/notebook/Cuaderno';
import { PhoneRoots, SidebarRoots } from '../src/features/roots/Roots';
import { BarButton, WideBar } from '../src/shell/bar';
import { SideProvider } from '../src/ui/side';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';
import notebook from './payloads/notebook-tidewater.json';
import catalogue from './payloads/roots/roots.json';
import status from './payloads/space-status.json';
import treeJson from './payloads/work-docs.json';

const tree = JSON.parse(JSON.stringify(treeJson)) as WorkView;
const work = status.works.find((item) => item.id === 'tidewater')!;
const mockNavigate = jest.fn();
const mockPush = jest.fn();
const mockReplace = jest.fn();
let mockWidth = 1180;
let mockRoute = 'ramas';
let mockParams: Record<string, string> = {};
const mockSpaceValue = {
  space: { roots: () => JSON.stringify(catalogue), canonDocuments: () => '[]', notebook: () => JSON.stringify(notebook), documentView: () => { throw new Error('unread'); } },
  reading: { author: 'Autora', works: [work], views: { tidewater: tree }, resumes: {} },
  current: work,
};
jest.mock('../src/features/writing/arrivals', () => ({ ArrivalNotice: () => null }));
jest.mock('../src/features/writing/WaitingWords', () => ({ WaitingWords: () => null }));
jest.mock('../src/space/space-context', () => ({ useSpace: () => mockSpaceValue }));
jest.mock('../src/features/phone/use-sync', () => ({ useSync: () => ({ state: { conflicts: [] } }) }));
jest.mock('../src/features/phone/hub-context', () => ({ useHub: () => ({ mac: null, state: { kind: 'none' } }) }));
jest.mock('vivarium-bridge', () => ({ ViewChange_Tags: {} }));
jest.mock('react-native/Libraries/Utilities/useWindowDimensions', () => ({ __esModule: true, default: () => ({ width: mockWidth, height: 852, scale: 3, fontScale: 1 }) }));
jest.mock('expo-router', () => {
  function Tabs() {
    return null;
  }
  Tabs.Screen = () => null;
  return {
    Tabs,
    useFocusEffect: () => undefined,
    useSegments: () => ['(shell)', mockRoute],
    useGlobalSearchParams: () => mockParams,
    useLocalSearchParams: () => mockParams,
    router: {
      navigate: (...args: unknown[]) => mockNavigate(...args),
      push: (...args: unknown[]) => mockPush(...args),
      replace: (...args: unknown[]) => mockReplace(...args),
      canGoBack: () => false,
      back: jest.fn(),
    },
  };
});

const wrap = (child: React.ReactElement) => (
  <SafeAreaProvider initialMetrics={{ frame: { x: 0, y: 0, width: mockWidth, height: 852 }, insets: { top: 24, left: 0, right: 0, bottom: 20 } }}>
    <KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon].map(vivariumGroup)}>{child}</KimenThemeProvider>
  </SafeAreaProvider>
);
const make = (child: React.ReactElement) => {
  let drawn!: renderer.ReactTestRenderer;
  act(() => void (drawn = renderer.create(wrap(child))));
  return drawn;
};
const byId = (drawn: renderer.ReactTestRenderer, id: string) => drawn.root.findAll((node) => node.props.testID === id);
const has = (drawn: renderer.ReactTestRenderer, id: string) => byId(drawn, id).length > 0;
const press = (drawn: renderer.ReactTestRenderer, id: string) => {
  const found = byId(drawn, id).find((node) => typeof (node.props.onPress ?? node.props.onClick) === 'function' && !node.props.disabled);
  expect(found).toBeDefined();
  act(() => (found!.props.onPress ?? found!.props.onClick)());
};
/** The rows whose test id starts with `prefix`, in the order they are drawn. */
const rows = (drawn: renderer.ReactTestRenderer, prefix: string) => [
  ...new Set(drawn.root.findAll((node) => String(node.props.testID).startsWith(prefix)).map((node) => String(node.props.testID))),
];
const words = (drawn: renderer.ReactTestRenderer) => drawn.root.findAllByType(Text).map((node) => [node.props.children].flat().join(''));

beforeEach(() => {
  jest.useFakeTimers();
  mockWidth = 1180;
  mockRoute = 'ramas';
  mockParams = {};
  for (const mock of [mockNavigate, mockPush, mockReplace]) mock.mockClear();
});

describe('which tab a place belongs to', () => {
  it('keeps the map in Raíces, the metrics in the Cuaderno and the Árbol in Ramas on the iPhone', () => {
    expect(['ramas', 'escribir', 'documento'].map(phoneTab)).toEqual(['ramas', 'ramas', 'ramas']);
    expect(['raices', 'raiz', 'tipo', 'mapa'].map(phoneTab)).toEqual(Array(4).fill('raices'));
    expect(['cuaderno', 'decisiones', 'metricas'].map(phoneTab)).toEqual(Array(3).fill('cuaderno'));
    // E167: the views are pages of the Árbol, which heads Ramas.
    expect(['cronologia', 'quien-sabe', 'canon', 'entregas'].map(phoneTab)).toEqual(Array(4).fill('ramas'));
    expect(['tu', 'biblioteca', 'ajustes', 'voz'].map(phoneTab)).toEqual(Array(4).fill('tu'));
  });

  it('draws the iPhone’s tabs under the tabs themselves and the library, and over nothing she writes or opens from them', () => {
    for (const route of ['ramas', 'raices', 'cuaderno', 'tu', 'biblioteca']) expect(showsTabs(route)).toBe(true);
    for (const route of ['escribir', 'documento', 'mapa', 'metricas', 'raiz']) expect(showsTabs(route)).toBe(false);
  });

  it('leaves the sidebar’s tab as it is when a page of the Árbol opens', () => {
    expect(modeAfter('raices', 'documento')).toBe('raices');
    expect(modeAfter('cuaderno', 'documento')).toBe('cuaderno');
    expect(modeAfter('cuaderno', 'mapa')).toBe('raices');
    expect(modeAfter('raices', 'escribir')).toBe('ramas');
  });
});

describe('when the sidebar is in sight', () => {
  it('folds beside the documents, the deliveries and the metrics, and stands beside the rest', () => {
    for (const route of ['documento', 'entregas', 'metricas']) expect(sidebarShown(route, {})).toBe(false);
    for (const route of ['ramas', 'escribir', 'mapa', 'raiz', 'decisiones']) expect(sidebarShown(route, {})).toBe(true);
    for (const route of ['biblioteca', 'ajustes', 'voz', 'tu']) expect(sidebarShown(route, { beside: true, folding: true })).toBe(false);
  });

  it('E166 · stands beside the metrics of a tree that tells no story, as beside any page', () => {
    expect(sidebarShown('metricas', {}, false)).toBe(true);
    expect(sidebarShown('metricas', chooseSidebar({}, 'metricas', false, false), false)).toBe(false);
    expect(sidebarShown('escribir', chooseSidebar({}, 'metricas', false, false))).toBe(false);
  });

  it('remembers what she chose for the pages that fold it apart from the rest', () => {
    const kept = chooseSidebar({}, 'documento', true);
    expect(sidebarShown('metricas', kept)).toBe(true);
    expect(sidebarShown('escribir', kept)).toBe(true);
    const hidden = chooseSidebar(kept, 'escribir', false);
    expect(sidebarShown('mapa', hidden)).toBe(false);
    expect(sidebarShown('documento', hidden)).toBe(true);
  });

  it('gives its room to the detail when it folds', () => {
    expect(panelPlacement(820)).toBe('over');
    expect(panelPlacement(820, false)).toBe('beside');
  });

  it('says the bar’s actions in words while there is room, and by their icons with the column open', () => {
    expect(barWords(1180, true, false)).toBe(true);
    expect(barWords(1180, true, true)).toBe(false);
    expect(barWords(820, true, false)).toBe(false);
    expect(barWords(820, false, false)).toBe(true);
  });
});

describe('the Árbol', () => {
  it('lists its four pages in their order, with how far the Escaleta has come and «hoy»', () => {
    expect(treePages(tree, () => false).map((page) => [page.kind, page.name, page.meta])).toEqual([
      ['zeed', 'Semilla', null],
      ['tone', 'Tono', null],
      ['outline', 'Escaleta', '5 de 11'],
      ['whereWeAre', 'Dónde estamos', 'hoy'],
    ]);
  });

  it('leaves out a page the work has no text for, and never Dónde estamos', () => {
    expect(treePages({ ...tree, documents: [] }, () => false).map((page) => page.kind)).toEqual(['whereWeAre']);
  });

  it('says which page waits for her choice in place of what it says beside it', () => {
    const [, , outline] = treePages(tree, (id) => id === 'outline.md');
    expect(outline).toMatchObject({ waits: true, meta: 'Hay que elegir' });
  });

  it('heads Ramas on the iPhone, before the branches, and opens each page', () => {
    mockWidth = 393;
    const drawn = make(<PhoneBranches />);
    expect(rows(drawn, 'tree-')).toEqual(['tree-pages', 'tree-zeed', 'tree-tone', 'tree-outline', 'tree-whereWeAre']);
    const said = words(drawn);
    expect(said.indexOf('Árbol')).toBeLessThan(said.indexOf('Episodios y partes'));
    press(drawn, 'tree-whereWeAre');
    expect(mockPush).toHaveBeenCalledWith({ pathname: '/documento', params: { doc: 'whereWeAre', work: 'tidewater' } });
  });

  it('says where she is while a document is read on the iPhone: what is known of it, over the shape of the rest', () => {
    mockWidth = 393;
    mockParams = { doc: 'tone' };
    const tone = make(<Document />);
    expect(has(tone, 'gaps-document')).toBe(true);
    expect(words(tone)).toEqual(expect.arrayContaining([es.toneView.eyebrow, es.toneView.title]));
    mockParams = { doc: 'outline' };
    const outline = make(<Document />);
    expect(has(outline, 'gaps-outline')).toBe(true);
    expect(words(outline)).toContain(docTitle.outline);
  });

  it('is not said again in Raíces or in the Cuaderno', () => {
    mockWidth = 393;
    for (const Screen of [PhoneRoots, Cuaderno]) {
      const drawn = make(<Screen />);
      act(() => jest.runOnlyPendingTimers());
      for (const name of ['Semilla', 'Tono', 'Escaleta', 'Dónde estamos']) expect(words(drawn)).not.toContain(name);
    }
  });

  it.each(['zeed', 'tone', 'outline', 'whereWeAre'])('leads back to Ramas from %s on the iPhone', (doc) => {
    mockWidth = 393;
    mockParams = { doc, work: 'tidewater' };
    const back = byId(make(<Document />), 'nav-back')[0]!;
    expect(back.props.accessibilityLabel).toBe('Ramas');
    act(() => back.props.onPress());
    expect(mockReplace).toHaveBeenCalledWith('/ramas');
  });
});

describe('Mapa and Métricas', () => {
  it('opens the map from Raíces and the metrics from the Cuaderno on the iPhone', () => {
    mockWidth = 393;
    press(make(<PhoneRoots />), 'view-map');
    expect(mockPush).toHaveBeenLastCalledWith({ pathname: '/mapa', params: { work: 'tidewater' } });
    press(make(<Cuaderno />), 'open-metrics');
    expect(mockPush).toHaveBeenLastCalledWith('/metricas');
  });

  const bar = (here: string, shown = true, props: Partial<Parameters<typeof WideBar>[0]> = {}) =>
    make(
      <SideProvider value={{ here, shown, show: () => undefined }}>
        <WideBar title="Semilla" {...props} />
      </SideProvider>,
    );

  it('are in the iPad’s bar, and not in the sidebar’s list', () => {
    const drawn = bar('escribir');
    press(drawn, 'place-mapa');
    expect(mockPush).toHaveBeenLastCalledWith({ pathname: '/mapa', params: { work: 'tidewater' } });
    press(drawn, 'place-metricas');
    expect(mockNavigate).toHaveBeenLastCalledWith('/metricas');
    expect(rows(make(<SidebarRoots />), 'view-')).not.toContain('view-map');
  });

  it('opens the map around the root whose page is open', () => {
    press(bar('raiz', true, { centre: 'roots/characters/nora.md' }), 'place-mapa');
    expect(mockPush).toHaveBeenLastCalledWith({ pathname: '/mapa', params: expect.objectContaining({ work: 'tidewater', centre: 'roots/characters/nora.md' }) });
  });

  it('draws the one that is open as pressed', () => {
    const pressed = (here: string) => byId(bar(here), 'place-mapa').some((node) => node.props.accessibilityState?.selected === true);
    expect(pressed('mapa')).toBe(true);
    expect(pressed('metricas')).toBe(false);
  });

  it('keeps them apart from the actions of the page by a line, only when there are any', () => {
    const action = <BarButton label="Añadir" icon="plus" onPress={() => undefined} />;
    expect(has(bar('decisiones', true, { children: action }), 'bar-divider')).toBe(true);
    expect(has(bar('decisiones'), 'bar-divider')).toBe(false);
  });

  it('leaves them out of the pages of the author space', () => {
    expect(has(bar('documento', false, { places: false }), 'place-mapa')).toBe(false);
  });
});

describe('the iPad’s bar over a part (MovilModelo)', () => {
  const nothing = () => undefined;
  const draw = (column: boolean, onPublish: (() => void) | undefined = nothing) =>
    make(
      <SideProvider value={{ here: 'escribir', shown: true, show: nothing }}>
        <WriteBar crumb={null} title="Parte (III)" reviewReady room={partBar(mockWidth, true, column)} panelOpen={column} onReview={nothing} onMore={nothing} onPanel={nothing} onDraft={nothing} onPublish={onPublish} />
      </SideProvider>,
    );

  it('draws Mapa and Métricas as icons, and the actions of a draft with their words', () => {
    const drawn = draw(false);
    expect(words(drawn)).not.toContain('Mapa');
    expect(words(drawn)).not.toContain('Métricas');
    expect(words(drawn)).toEqual(expect.arrayContaining(['Revisar', 'Borrador', es.norm.mark.feminine]));
    for (const id of ['place-mapa', 'place-metricas', 'bar-publish', 'bar-more', 'bar-panel']) expect(has(drawn, id)).toBe(true);
  });

  it('E82 · keeps the name on one line: a name that does not fit asks the bar to give up an action, «Borrador» first', () => {
    const onTight = jest.fn();
    const drawn = make(
      <SideProvider value={{ here: 'escribir', shown: true, show: nothing }}>
        <WriteBar crumb={null} title="Parte (III)" reviewReady room={partBar(1180, true, true)} panelOpen onReview={nothing} onMore={nothing} onPanel={nothing} onDraft={nothing} onTight={onTight} />
      </SideProvider>,
    );
    const measure = (width: number) => (node: renderer.ReactTestInstance) => act(() => node.props.onLayout({ nativeEvent: { layout: { width } } }));
    const laid = () => drawn.root.findAll((node) => String(node.type) === 'Text' && typeof node.props.onLayout === 'function');
    measure(120)(byId(drawn, 'bar-trail').find((node) => typeof node.props.onLayout === 'function')!);
    measure(150)(laid().at(-1)!);
    expect(onTight).toHaveBeenCalledTimes(1);
    const name = drawn.root.findAll((node) => String(node.type) === 'Text' && node.props.accessibilityRole === 'header')[0]!;
    expect(name.props.numberOfLines).toBe(1);
  });

  it('E82 · sends to «⋯» what the name has taken from the bar, in its order', () => {
    const tools = [{ id: 'review' }, { id: 'draft' }];
    expect([0, 1, 2].map((dropped) => toolsFor(tools, dropped).map((tool) => tool.id))).toEqual([[], ['draft'], ['review', 'draft']]);
    const drawn = make(
      <SideProvider value={{ here: 'escribir', shown: true, show: nothing }}>
        <WriteBar crumb={null} title="Parte (III)" reviewReady room={partBar(1180, true, true)} panelOpen onReview={nothing} onMore={nothing} onPanel={nothing} onDraft={nothing} dropped={1} />
      </SideProvider>,
    );
    expect(has(drawn, 'bar-draft')).toBe(false);
    expect(has(drawn, 'bar-review')).toBe(true);
  });

  it('takes «Marcar como publicada» into «⋯» with the panel open, and keeps Revisar and Borrador in words', () => {
    const drawn = draw(true);
    expect(has(drawn, 'bar-publish')).toBe(false);
    expect(words(drawn)).toEqual(expect.arrayContaining(['Revisar', 'Borrador']));
  });

  it('keeps «Aprobar el …» in words with a column open in a work that comes out together, and leaves the other two to «⋯»', () => {
    expect(partBar(1180, true, true, 'Aprobar el tema')).toEqual({ words: false, publish: false, approve: true, tools: false });
    expect(partBar(1180, true, false, 'Aprobar el tema').tools).toBeUndefined();
  });

  it('has no such button where the part cannot be published', () => {
    mockWidth = 1180;
    expect(has(draw(false, undefined), 'bar-publish')).toBe(true);
    expect(has(make(<WriteBar crumb={null} title="Guía" reviewReady room={partBar(1180, true, false)} panelOpen={false} onReview={nothing} onMore={nothing} onPanel={nothing} onDraft={nothing} />), 'bar-publish')).toBe(false);
  });

  it('leaves «⋯» with it only when the bar does not have it, and never empty', () => {
    const menu = (inBar: boolean, onApprove?: () => void) => has(make(<PartMenu visible published={false} inBar={inBar} onClose={nothing} onPick={nothing} onApprove={onApprove} />), 'part-menu-publish');
    expect(menu(false, nothing)).toBe(true);
    expect(menu(true, nothing)).toBe(false);
    expect(menu(true)).toBe(true);
  });

  it('puts the actions where there is room for them in the other sizes of an iPad', () => {
    expect(partBar(834, true, false)).toEqual({ words: true, publish: false });
    // An iPad of 820 points upright beside the sidebar has no room left for the name once the actions are words.
    expect(partBar(820, true, false)).toEqual({ words: false, publish: false });
    expect(partBar(1180, false, false)).toEqual({ words: true, publish: true });
    expect(partBar(700, true, false)).toEqual({ words: false, publish: false });
  });
});

describe('the iPad’s sidebar', () => {
  const at = (route: string, drawn?: renderer.ReactTestRenderer) => {
    mockRoute = route;
    if (!drawn) return make(<ShellLayout />);
    act(() => drawn.update(wrap(<ShellLayout />)));
    return drawn;
  };
  const tab = (drawn: renderer.ReactTestRenderer) =>
    ['ramas', 'raices', 'cuaderno'].find((mode) => byId(drawn, `mode-${mode}`).some((node) => node.props.accessibilityState?.selected));

  it('keeps the Árbol over the tabs, out of the list that scrolls, whichever tab is in sight', () => {
    const drawn = at('escribir');
    for (const mode of ['ramas', 'raices', 'cuaderno']) {
      press(drawn, `mode-${mode}`);
      expect(rows(drawn, 'tree-')).toEqual(['tree-zeed', 'tree-tone', 'tree-outline', 'tree-whereWeAre']);
      const list = byId(drawn, 'sidebar-list')[0]!;
      expect(list.findAll((node) => String(node.props.testID).startsWith('tree-'))).toHaveLength(0);
    }
  });

  it('changes the list and nothing else when she turns to another tab', () => {
    const drawn = at('escribir');
    expect(tab(drawn)).toBe('ramas');
    press(drawn, 'mode-raices');
    expect(tab(drawn)).toBe('raices');
    expect(mockNavigate).not.toHaveBeenCalled();
    expect(mockPush).not.toHaveBeenCalled();
  });

  it('keeps the tab she was in when a page of the Árbol opens, and turns to the one of any other place', () => {
    const drawn = at('escribir');
    press(drawn, 'mode-cuaderno');
    at('documento', drawn);
    expect(has(drawn, 'sidebar')).toBe(false);
    at('decisiones', drawn);
    expect(tab(drawn)).toBe('cuaderno');
    at('mapa', drawn);
    expect(tab(drawn)).toBe('raices');
  });

  it('hides when she asks, and stays hidden from one place to the next', () => {
    const drawn = at('escribir');
    press(drawn, 'hide-sidebar');
    expect(has(drawn, 'sidebar')).toBe(false);
    at('mapa', drawn);
    expect(has(drawn, 'sidebar')).toBe(false);
  });

  it('comes back from the bar of the page that folded it', () => {
    const show = jest.fn();
    const drawn = make(
      <SideProvider value={{ here: 'documento', shown: false, show }}>
        <WideBar title="Semilla" />
      </SideProvider>,
    );
    press(drawn, 'show-sidebar');
    expect(show).toHaveBeenCalled();
    const beside = make(
      <SideProvider value={{ here: 'escribir', shown: true, show }}>
        <WideBar title="Semilla" />
      </SideProvider>,
    );
    expect(has(beside, 'show-sidebar')).toBe(false);
  });
});

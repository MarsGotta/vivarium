import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import renderer, { act } from 'react-test-renderer';
import type { NormReport } from '@engine/bindings';

import { ReviewBody } from '../src/features/review/check';
import { useNow, type NowController } from '../src/features/review/use-review';
import { type ReviewPorts } from '../src/editor/part-ports';
import type { ReadingController } from '../src/features/review/use-reading';
import { SpellingMenu } from '../src/features/writing/spelling-menu';
import type { SpellingState } from '../src/features/review/check-model';
import { nowSteps } from '../src/features/review/check-model';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';
import normJson from './payloads/review/norm.json';

jest.mock('expo-router', () => ({ useFocusEffect: () => undefined, router: { navigate: jest.fn(), push: jest.fn() } }));
jest.mock('react-native/Libraries/Utilities/useWindowDimensions', () => ({
  __esModule: true,
  default: () => ({ width: 393, height: 852, scale: 3, fontScale: 1 }),
}));

const norm = JSON.parse(JSON.stringify(normJson)) as NormReport;
const slips = norm.slips.slice(0, 3);
const passage = [{ kind: 'same' as const, text: 'Ahora no.' }];
const offered = [
  { id: 'story', label: 'Historia', about: 'Lo publicado, las raíces y quién sabe qué', chosen: true, lenses: ['a'], labels: ['continuidad' as const] },
  { id: 'proof', label: 'Corrección', about: 'Puntuación fina y estilo', chosen: false, lenses: ['b'], labels: ['norma' as const] },
];

function controller(over: object = {}): NowController {
  return {
    report: { ...norm, slips },
    names: [],
    warnings: [],
    steps: nowSteps({ spelled: [], slips: slips.map((slip) => ({ slip, passage })) }, new Set()),
    at: null,
    leftWords: 0,
    trouble: null,
    busy: false,
    run: jest.fn(),
    oneByOne: jest.fn(),
    leave: jest.fn(),
    fixAll: jest.fn(),
    fixCurrent: jest.fn(),
    alias: jest.fn(),
    ignore: jest.fn(),
    ...over,
  } as unknown as NowController;
}

function reader(over: object = {}): ReadingController {
  return { offered, chosen: ['story'], news: null, last: null, running: false, again: false, standing: 'ready', toggle: jest.fn(), start: jest.fn(), goOn: jest.fn(), stop: jest.fn(), readAgain: jest.fn(), dismiss: jest.fn(), ...over } as unknown as ReadingController;
}

function render(element: React.ReactElement): renderer.ReactTestRenderer {
  let tree!: renderer.ReactTestRenderer;
  act(() => {
    tree = renderer.create(
      <SafeAreaProvider initialMetrics={{ frame: { x: 0, y: 0, width: 393, height: 852 }, insets: { top: 59, left: 0, right: 0, bottom: 34 } }}>
        <KimenThemeProvider theme={selectVivariumTheme} groups={[icon].map(vivariumGroup)}>
          {element}
        </KimenThemeProvider>
      </SafeAreaProvider>,
    );
  });
  return tree;
}

const body = (now: NowController, reading: ReadingController, spelling: SpellingState = { count: 1, words: ['tristesa'] }, goTo = jest.fn()) => (
  <ReviewBody now={now} spelling={spelling} onGoToSpelling={goTo} onOpenRoot={jest.fn()} reading={reading} gender="feminine" noun="parte" selected={false} onComments={jest.fn()} published={false} readable />
);

const texts = (tree: renderer.ReactTestRenderer): string[] => tree.root.findAll((node) => String(node.type) === 'Text').map((node) => node.children.filter((child) => typeof child === 'string').join(''));
const press = (tree: renderer.ReactTestRenderer, id: string): void => {
  const target = tree.root.findAll((node) => node.props.testID === id && typeof node.props.onPress === 'function')[0];
  if (!target) throw new Error(`nothing to press: ${id}`);
  act(() => target.props.onPress());
};
const byId = (tree: renderer.ReactTestRenderer, id: string) => tree.root.findAll((node) => node.props.testID === id && typeof node.type === 'string');

describe('«Revisar» in one place', () => {
  it('E64: shows what there is at once, without the AI, and offers the three readings with the last choice marked', () => {
    const reading = reader();
    const tree = render(body(controller(), reading));
    const lines = texts(tree);
    expect(lines).toEqual(expect.arrayContaining(['Al momento, sin IA', 'Ortografía', '1 falta', 'Rayas y comillas', '3 avisos', 'Nombres y alias', 'en orden', 'Que la lea la IA', 'Historia', 'Corrección', 'Leer la parte']));
    expect(byId(tree, 'choice-story')[0]?.props.accessibilityState).toEqual({ checked: true });
    expect(byId(tree, 'choice-proof')[0]?.props.accessibilityState).toEqual({ checked: false });
    press(tree, 'choice-proof');
    expect(reading.toggle).toHaveBeenCalledWith('proof');
  });

  it('takes the row of the misspellings to the first marked word, where its menu is', () => {
    const goTo = jest.fn();
    press(render(body(controller(), reader(), { count: 1, words: ['tristesa'] }, goTo)), 'now-spelling');
    expect(goTo).toHaveBeenCalledWith(0);
  });

  it('E54: offers «Arreglar los 3», and goes through them one by one', () => {
    const now = controller();
    const tree = render(body(now, reader(), { count: 0, words: [] }));
    expect(texts(tree)).toContain('Arreglar los 3');
    press(tree, 'one-by-one');
    expect(now.oneByOne).toHaveBeenCalled();
    const stepping = controller({ at: 1 });
    const step = render(body(stepping, reader()));
    expect(texts(step)).toEqual(expect.arrayContaining(['Rayas y comillas · 2 de 3', 'Arreglar', 'Dejar así', 'Arreglar las que quedan']));
    press(step, 'leave');
    expect(stepping.leave).toHaveBeenCalled();
  });

  it('reads the sentence of a step aloud with what goes and what comes', () => {
    const changed = [{ kind: 'same' as const, text: 'Dijo ' }, { kind: 'del' as const, text: '-no' }, { kind: 'add' as const, text: '—no' }, { kind: 'same' as const, text: '.' }];
    const steps = nowSteps({ spelled: [], slips: slips.map((slip) => ({ slip, passage: changed })) }, new Set());
    const tree = render(body(controller({ steps, at: 0 }), reader()));
    expect(byId(tree, 'step-passage')[0]?.props.accessibilityLabel).toBe('Dijo Se quita: -no Se pone: —no .');
  });

  it('E35: says what is being read, that she can keep writing, and stops when she asks', () => {
    const news = { running: true, asked: ['story', 'proof'], progress: [], last: null, writers: [] };
    const tree = render(body(controller(), reader({ news, running: true })));
    expect(texts(tree)).toEqual(expect.arrayContaining(['leyendo…', 'después', 'Detener', 'Puedes seguir escribiendo mientras lee.']));
    expect(byId(tree, 'read-part')).toHaveLength(0);
  });

  it('E06: goes on with Codex from where Claude’s limit stopped it, and only when the Mac has it', () => {
    const news = { running: false, asked: ['story', 'proof'], progress: [{ reading: 'proof', stage: 'usageLimit', provider: 'claude', commentsByLens: [], resetAt: null }], last: null, writers: [] };
    const reading = reader({ news, codex: true });
    const tree = render(body(controller(), reading));
    expect(texts(tree)).toEqual(expect.arrayContaining(['La lectura se detuvo en Corrección', 'Seguir con Codex', 'Más tarde']));
    press(tree, 'reading-go-on');
    expect(reading.goOn).toHaveBeenCalledWith(1, 'codex');
    const alone = render(body(controller(), reader({ news, codex: false })));
    expect(texts(alone)).toContain('Más tarde');
    expect(byId(alone, 'reading-go-on')).toHaveLength(0);
  });

  it('E60: with no AI says so and how to connect one, and what needs none keeps working', () => {
    const tree = render(body(controller(), reader({ standing: 'none' })));
    expect(texts(tree)).toEqual(expect.arrayContaining(['Para que la lea la IA, conecta Claude o Codex. Lo de arriba funciona siempre.', 'Conectar', 'Arreglar los 3']));
    expect(byId(tree, 'choice-story')).toHaveLength(0);
  });
});

/** «Al momento» over a space and an editor page that note what is asked of them. */
function withNow(revisionAtFix: string) {
  const fixNorm = jest.fn(() => ({ tag: 'Done', inner: { json: JSON.stringify({ revision: 'r2', readingMinutes: 1 }) } }));
  const done = (value: unknown) => () => ({ tag: 'Done', inner: { json: JSON.stringify(value) } });
  const sent: { type: string }[] = [];
  const saver = { revision: norm.revision, state: 'saved', changedOutside: false, reading: null, flush: jest.fn(async () => undefined), written: jest.fn() };
  const ports = {
    space: { checkNorm: done({ ...norm, slips }), unknownNames: done([]), storyWarnings: done([]), spellingSuggestions: done([]), fixNorm },
    work: 'mareas',
    part: 'p',
    saver: { current: saver },
    editor: {
      current: {
        send: (message: { type: string }) => sent.push(message),
        ask: async (question: { kind: string }) =>
          question.kind === 'normSteps' ? { spelled: [], slips: slips.map((slip) => ({ slip, passage })) } : question.kind === 'normPlacements' ? { placements: [] } : { ranges: null },
      },
    },
    reread: jest.fn(),
  } as unknown as ReviewPorts;
  let now!: NowController;
  function Probe() {
    now = useNow(ports);
    return null;
  }
  render(<Probe />);
  return { now: () => now, fixNorm, sent, edit: () => (saver.revision = revisionAtFix) };
}

describe('correcting without the AI', () => {
  it('E54: writes all the slips through the engine once, over the revision it read, and the page makes the same one change', async () => {
    const held = withNow(norm.revision);
    await act(async () => void (await held.now().run()));
    await act(async () => void (await held.now().fixAll()));
    expect(held.fixNorm).toHaveBeenCalledTimes(1);
    expect(held.fixNorm).toHaveBeenCalledWith('mareas', 'p', norm.revision, '[]', undefined);
    expect(held.sent.filter((message) => message.type === 'applyNorm')).toEqual([{ type: 'applyNorm', slips, words: [] }]);
  });

  it('writes nothing when the text is no longer the one she was shown', async () => {
    const held = withNow('another');
    await act(async () => void (await held.now().run()));
    held.edit();
    await act(async () => void (await held.now().fixAll()));
    expect(held.fixNorm).not.toHaveBeenCalled();
    expect(held.sent.filter((message) => message.type === 'applyNorm')).toHaveLength(0);
  });
});

describe('the menu of a marked word', () => {
  const target = { word: 'tristesa', left: 10, top: 20, from: 5, to: 13 };

  it('offers the guesses first, then «Añadir al diccionario propio» and «Ignorar en este árbol», and each does its own thing', () => {
    const use = jest.fn();
    const keep = jest.fn();
    const ignore = jest.fn();
    const tree = render(<SpellingMenu menu={{ target, suggestions: ['tristeza', 'tristes'] }} onUse={use} onKeep={keep} onIgnore={ignore} onDismiss={jest.fn()} />);
    const lines = texts(tree);
    expect(lines).toEqual(['«tristesa»', 'tristeza', 'tristes', 'Añadir al diccionario propio', 'Ignorar en este árbol']);
    press(tree, 'spelling-use-tristeza');
    expect(use).toHaveBeenCalledWith('tristeza');
    press(tree, 'spelling-keep');
    expect(keep).toHaveBeenCalledWith('tristesa');
    press(tree, 'spelling-ignore');
    expect(ignore).toHaveBeenCalledWith('tristesa');
  });

  it('offers only the two choices when the checker has no guess, and draws nothing with no word', () => {
    const tree = render(<SpellingMenu menu={{ target, suggestions: [] }} onUse={jest.fn()} onKeep={jest.fn()} onIgnore={jest.fn()} onDismiss={jest.fn()} />);
    expect(texts(tree)).toEqual(['«tristesa»', 'Añadir al diccionario propio', 'Ignorar en este árbol']);
    const none = render(<SpellingMenu menu={null} onUse={jest.fn()} onKeep={jest.fn()} onIgnore={jest.fn()} onDismiss={jest.fn()} />);
    expect(byId(none, 'spelling-menu')).toHaveLength(0);
  });
});

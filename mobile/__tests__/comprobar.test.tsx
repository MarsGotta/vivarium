import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import renderer, { act } from 'react-test-renderer';
import type { NormReport } from '@engine/bindings';

import { CheckBody } from '../src/review/check';
import type { CheckController } from '../src/review/use-review';
import { SpellingMenu } from '../src/review/spelling-menu';
import type { SpellingState } from '../src/model/spelling';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';
import normJson from './payloads/review/norm.json';
import namesJson from './payloads/review/unknown-names.json';

jest.mock('expo-router', () => ({ useFocusEffect: () => undefined, router: { navigate: jest.fn(), push: jest.fn() } }));
jest.mock('react-native/Libraries/Utilities/useWindowDimensions', () => ({
  __esModule: true,
  default: () => ({ width: 393, height: 852, scale: 3, fontScale: 1 }),
}));

const norm = JSON.parse(JSON.stringify(normJson)) as NormReport;

function controller(): CheckController {
  return {
    report: norm,
    names: JSON.parse(JSON.stringify(namesJson)),
    warnings: [],
    stale: false,
    step: null,
    change: null,
    trouble: null,
    busy: false,
    paragraphs: 6,
    run: jest.fn(),
    clear: jest.fn(),
    markStale: jest.fn(),
    go: jest.fn(),
    fix: jest.fn(),
    alias: jest.fn(),
    ignore: jest.fn(),
  } as unknown as CheckController;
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

const texts = (tree: renderer.ReactTestRenderer): string[] => tree.root.findAll((node) => String(node.type) === 'Text').map((node) => node.children.join(''));
const press = (tree: renderer.ReactTestRenderer, id: string): void => {
  const target = tree.root.findAll((node) => node.props.testID === id && typeof node.props.onPress === 'function')[0];
  act(() => target?.props.onPress());
};
const byId = (tree: renderer.ReactTestRenderer, id: string) => tree.root.findAll((node) => node.props.testID === id && typeof node.type === 'string');

describe('the spelling step of Comprobar', () => {
  const spelling: SpellingState = { count: 3, words: ['tristesa', 'queria', 'tristesa'] };

  it('opens the first step with the faltas, as the board writes it', () => {
    const tree = render(<CheckBody ctl={controller()} spelling={spelling} onGoToSpelling={jest.fn()} published={false} onMark={jest.fn()} onOpenRoot={jest.fn()} onAsk={jest.fn()} />);
    const first = texts(tree).find((line) => line.includes('faltas'));
    expect(first).toMatch(/^3 faltas, \d+ avisos? de norma/);
    expect(first).toContain('un nombre que parece de raíz');
  });

  it('lists each misspelt word once, with how many times, and «Ir a la falta» goes to its first mark', () => {
    const goTo = jest.fn();
    const tree = render(<CheckBody ctl={controller()} spelling={spelling} onGoToSpelling={goTo} published={false} onMark={jest.fn()} onOpenRoot={jest.fn()} onAsk={jest.fn()} />);
    expect(byId(tree, 'misspelt-tristesa')).toHaveLength(1);
    expect(byId(tree, 'misspelt-queria')).toHaveLength(1);
    expect(texts(tree)).toContain(' ×2');
    press(tree, 'go-misspelt-queria');
    expect(goTo).toHaveBeenCalledWith(1);
    press(tree, 'go-misspelt-tristesa');
    expect(goTo).toHaveBeenLastCalledWith(0);
  });

  it('shows no list and no faltas when the check found nothing, was off or could not run', () => {
    for (const state of [{ count: 0, words: [] }, { count: 'off', words: [] }, { count: 'unavailable', words: [] }, { count: null, words: [] }] as SpellingState[]) {
      const tree = render(<CheckBody ctl={controller()} spelling={state} onGoToSpelling={jest.fn()} published={false} onMark={jest.fn()} onOpenRoot={jest.fn()} onAsk={jest.fn()} />);
      expect(byId(tree, 'misspelt')).toHaveLength(0);
      expect(texts(tree).some((line) => /\bfaltas?\b/.test(line))).toBe(false);
    }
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

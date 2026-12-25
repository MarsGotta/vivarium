// What a touch on a visual view opens: the sheet of the iPhone or the panel of the iPad, with what was touched said in words. A touch
// never goes anywhere by itself: only «Abrir» does.
import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import renderer, { act } from 'react-test-renderer';

import { TouchDetail, type Touched } from '../src/shell/touch-detail';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';

let mockWidth = 393;
jest.mock('vivarium-bridge', () => ({}));
jest.mock('../src/lib/space-context', () => ({ useSpace: () => ({ current: null }) }));
jest.mock('expo-router', () => ({ useSegments: () => [], useFocusEffect: () => undefined, router: { navigate: jest.fn(), push: jest.fn() } }));
jest.mock('react-native/Libraries/Utilities/useWindowDimensions', () => ({ __esModule: true, default: () => ({ width: mockWidth, height: 852, scale: 3, fontScale: 1 }) }));

type Tree = renderer.ReactTestRenderer;
const onOpen = jest.fn();
const onClose = jest.fn();
const iris: Touched = { title: 'Iris', summary: 'Guarda las cartas de Lena.', datum: 'Sale en 6 de 10 partes', onOpen };

function draw(touched: Touched | null, width = 393): Tree {
  mockWidth = width;
  let tree!: Tree;
  act(() => {
    tree = renderer.create(
      <SafeAreaProvider initialMetrics={{ frame: { x: 0, y: 0, width, height: 852 }, insets: { top: 59, left: 0, right: 0, bottom: 34 } }}>
        <KimenThemeProvider theme={selectVivariumTheme} groups={[icon].map(vivariumGroup)}>
          <TouchDetail touched={touched} onClose={onClose} />
        </KimenThemeProvider>
      </SafeAreaProvider>,
    );
  });
  return tree;
}
const has = (tree: Tree, id: string) => tree.root.findAll((node) => node.props.testID === id && typeof node.type === 'string').length > 0;
const press = (tree: Tree, id: string) => act(() => tree.root.findAll((node) => node.props.testID === id && typeof node.props.onPress === 'function')[0]!.props.onPress());
const texts = (tree: Tree) => tree.root.findAll((node) => String(node.type) === 'Text').map((node) => node.children.join(''));

beforeEach(() => jest.clearAllMocks());

test('rises in a sheet on the iPhone, with the name, the datum in words, the summary and «Abrir»', () => {
  const tree = draw(iris);
  expect([has(tree, 'touched-sheet'), has(tree, 'touched-panel')]).toEqual([true, false]);
  expect(texts(tree)).toEqual(['Iris', 'Sale en 6 de 10 partes', 'Guarda las cartas de Lena.', 'Abrir']);
});

test('sits in the panel at the right on an iPad with room for it, and in the sheet where there is none', () => {
  expect(has(draw(iris, 1180), 'touched-panel')).toBe(true);
  expect(has(draw(iris, 820), 'touched-sheet')).toBe(true);
});

test('goes nowhere until «Abrir» is pressed', () => {
  const tree = draw(iris);
  expect(onOpen).not.toHaveBeenCalled();
  press(tree, 'touched-open');
  expect(onOpen).toHaveBeenCalledTimes(1);
});

test('closes from its grabber or its cross, and offers nothing to open where there is nothing', () => {
  const sheet = draw({ title: 'Un día sin partes' });
  expect(has(sheet, 'touched-open')).toBe(false);
  press(sheet, 'touched-sheet-close');
  press(draw(iris, 1180), 'touched-panel-close');
  expect(onClose).toHaveBeenCalledTimes(2);
  expect(texts(draw(null))).toEqual([]);
});

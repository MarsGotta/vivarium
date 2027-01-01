// «Poner una fecha» on the phone (MovilLibre): what is written is read by the engine and said before anything is kept.
import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import renderer, { act } from 'react-test-renderer';

import { MomentEditor } from '../src/features/roots/page/moment';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';

const date = (month: number | null, year: number | null = null) => ({ year, beforeEra: false, month, day: null });

/** The engine's readings of the two writings of the test. */
const mockSpace = {
  understandMoment: (_: string, text: string) =>
    JSON.stringify(
      text === 'de febrero a abril'
        ? { kind: 'date', from: date(2), to: date(4), approximate: false, era: 'a. C.', epoch: false }
        : { kind: 'date', from: date(null, 1920), to: date(null, 1920), approximate: true, era: 'a. C.', epoch: false },
    ),
};
jest.mock('../src/features/roots/page/use-root', () => ({ usePagesSpace: () => mockSpace }));

const open = { work: 'guide', root: 'roots/tomate.md', nodes: [] } as never;

function draw(say: jest.Mock): renderer.ReactTestRenderer {
  let tree!: renderer.ReactTestRenderer;
  act(() => {
    tree = renderer.create(
      <KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon].map(vivariumGroup)}>
        <MomentEditor open={open} value={{ words: [] } as never} say={say} label="Siembra" />
      </KimenThemeProvider>,
    );
  });
  return tree;
}

const press = (tree: renderer.ReactTestRenderer, id: string) =>
  act(() => tree.root.findAll((one) => one.props.testID === id && typeof one.props.onPress === 'function')[0]!.props.onPress());
const write = (tree: renderer.ReactTestRenderer, id: string, words: string) =>
  act(() => tree.root.findAll((one) => one.props.testID === id && typeof one.props.onChangeText === 'function')[0]!.props.onChangeText(words));
const words = (tree: renderer.ReactTestRenderer) => tree.root.findAll((one) => String(one.type) === 'Text').map((one) => one.children.join('')).join('\n');

test('E162 · a span of months is said before it is kept, and kept only on «Guardar»', () => {
  const say = jest.fn();
  const tree = draw(say);
  press(tree, 'way-span');
  write(tree, 'moment-from', 'febrero');
  write(tree, 'moment-to', 'abril');
  expect(words(tree)).toContain('Siembra: de febrero a abril, cada año.');
  expect(say).not.toHaveBeenCalled();
  press(tree, 'moment-save');
  expect(say).toHaveBeenCalledWith(['de febrero a abril']);
  act(() => tree.unmount());
});

test('E162 · «hacia 1920» is said back as understood', () => {
  const tree = draw(jest.fn());
  press(tree, 'way-year');
  write(tree, 'moment-text', 'hacia 1920');
  expect(words(tree)).toContain('Se entiende: hacia 1920');
  act(() => tree.unmount());
});

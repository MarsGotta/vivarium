// The iPhone's bar: a long title gives way to what stands at its ends, and is never drawn over them.
import { StyleSheet, Text } from 'react-native';
import renderer, { act, type ReactTestInstance } from 'react-test-renderer';

import { NavBar } from '../src/shell/phone';

jest.mock('../src/ui/Icon', () => ({ Icon: () => null }));

const styleOf = (node: ReactTestInstance) => StyleSheet.flatten(node.props.style as object) as Record<string, unknown>;

it('keeps the width of what each end holds, so that the title is what shrinks', () => {
  let tree!: renderer.ReactTestRenderer;
  act(() => {
    tree = renderer.create(<NavBar back={{ label: 'Búsqueda', onPress: () => undefined }} title={<Text>Una charla con un nombre muy largo</Text>} actions={<Text>Más</Text>} />);
  });
  const views = () => tree.root.findAll((node) => (node.type as unknown) === 'View');
  const held = () => views().filter((node) => typeof node.props.onLayout === 'function');
  expect(held()).toHaveLength(2);
  [98.4, 90].forEach((width, at) => act(() => (held()[at]!.props.onLayout as (event: unknown) => void)({ nativeEvent: { layout: { x: 0, y: 0, width, height: 44 } } })));
  const ends = views().map(styleOf).filter((style) => style.minWidth !== undefined);
  expect(ends).toMatchObject([{ minWidth: 99, flexShrink: 0 }, { minWidth: 90, flexShrink: 0 }]);
  expect(views().map(styleOf).filter((style) => style.flexShrink === 1)).toHaveLength(1);
  act(() => tree.unmount());
});

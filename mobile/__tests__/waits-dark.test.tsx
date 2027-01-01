// The gaps of what has not come yet, in the dark: a line-2 grey on the paper, as the boards' `.vv-dark .vv-sk` has it.
import { KimenThemeProvider } from '@kimen/react-native/theme';
import { StyleSheet, useColorScheme, View } from 'react-native';
import renderer, { act } from 'react-test-renderer';

import tokens from '../src/theme/vivarium-tokens.json';
import { selectVivariumTheme } from '../src/theme/vivarium-theme';
import { Gap, Skeleton } from '../src/ui/waits';

/** The colours behind what a gap draws. */
function grounds(scheme: 'light' | 'dark', sidebar: boolean): unknown[] {
  jest.mocked(useColorScheme).mockReturnValue(scheme);
  let tree!: renderer.ReactTestRenderer;
  act(
    () =>
      void (tree = renderer.create(
        <KimenThemeProvider theme={selectVivariumTheme}>
          <Skeleton sidebar={sidebar}>
            <Gap />
          </Skeleton>
        </KimenThemeProvider>,
      )),
  );
  const drawn = tree.root.findAll((node) => node.type === View || String(node.type) === 'View');
  return drawn.map((node) => StyleSheet.flatten(node.props.style)?.backgroundColor).filter(Boolean);
}

it('are sunk on the paper and a line in the sidebar by day, and the lighter line in both by night (EstadosCarga)', () => {
  expect(grounds('light', false)).toContain(tokens.light['--vv-sunk']);
  expect(grounds('light', true)).toContain(tokens.light['--vv-line']);
  expect(grounds('dark', false)).toContain(tokens.dark['--vv-line-2']);
  expect(grounds('dark', true)).toContain(tokens.dark['--vv-line-2']);
});

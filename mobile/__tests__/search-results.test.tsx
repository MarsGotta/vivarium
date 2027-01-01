// E89: the rows of a list of results. Inside a group, which is named over them, a row does not say again where its branch is.
import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import renderer, { act } from 'react-test-renderer';
import type { SearchReport, SearchResult } from '@engine/bindings';
import type { FaceWork } from '@ui/rules/search/search-faces';

import { SearchChips } from '../src/features/search/field';
import { ResultList } from '../src/features/search/results';
import type { SearchSession, SearchState } from '../src/features/search/search-model';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';

jest.mock('../src/space/use-work-views', () => ({ useWorkViews: () => ({ views: null, work: null }) }));

const result = {
  ordinal: 1,
  text: 'La casa olía a cera.',
  matches: [{ start: 3, end: 7 }],
  before: null,
  after: null,
  at: { kind: 'block', index: 0, offset: 0 },
  place: { area: 'branches', branchId: 'a.md', label: 'Parte (I)', short: '7 (I)', parentLabel: 'Capítulo 7', groupId: 'e4', groupLabel: '4 · La carta perdida' },
} as unknown as SearchResult;

const work = {
  rootIcons: new Map(),
  branchNames: new Map([['a.md', '7 (I) · Iris']]),
  statuses: new Map([['a.md', 'publicada']]),
  documentNames: new Map(),
  materialName: 'Material',
} as unknown as FaceWork;

function words(group: string | null): string {
  const session = { resultsOf: () => [result], restOf: () => 0 } as unknown as SearchSession;
  let tree!: renderer.ReactTestRenderer;
  act(
    () =>
      void (tree = renderer.create(
        <KimenThemeProvider theme={selectVivariumTheme} groups={[icon].map(vivariumGroup)}>
          <ResultList session={session} work={work} chosen={null} onPress={() => undefined} area="branches" group={group} count={1} />
        </KimenThemeProvider>,
      )),
  );
  return tree.root
    .findAll((node) => String(node.type) === 'Text')
    .map((node) => node.children.filter((child) => typeof child === 'string').join(''))
    .join('\n');
}

it('says only where its branch stands in a row of an open group, and both in the list that is not folded (E89)', () => {
  expect(words('e4')).toContain('publicada');
  expect(words('e4')).not.toContain('4 · La carta perdida');
  expect(words(null)).toContain('4 · La carta perdida · publicada');
});

it('tells the places to search in as tabs, with the chosen one selected', () => {
  const report = { counts: { total: 2, branches: 2, roots: 0, tree: 0, notebook: 0, material: 0, conversations: 0 } } as unknown as SearchReport;
  let tree!: renderer.ReactTestRenderer;
  act(() => void (tree = renderer.create(<SearchChips session={{} as SearchSession} state={{ filter: null } as SearchState} report={report} />)));
  const told = (role: string) => tree.root.findAll((node) => typeof node.type === 'string' && node.props.accessibilityRole === role);
  expect(told('tablist')).toHaveLength(1);
  expect(told('tab').map((node) => [node.props.testID, node.props.accessibilityState.selected])).toEqual([['search-chip-all', true], ['search-chip-branches', false]]);
});

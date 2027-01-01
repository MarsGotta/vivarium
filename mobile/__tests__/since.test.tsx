// «Desde cuándo»: what holds is always seen marked, wherever in the tree it is.
import renderer, { act } from 'react-test-renderer';
import { referenceTo } from '@ui/rules/roots/properties';

import mockView from './payloads/work-tidewater.json';

jest.mock('../src/theme/palette', () => ({ usePalette: () => new Proxy({}, { get: () => '#000' }), useScheme: () => 'light', withAlpha: () => '#000' }));
jest.mock('../src/ui/Icon', () => ({ Icon: () => null }));
jest.mock('../src/platform/launch-step', () => ({ useLaunchStep: () => undefined }));
jest.mock('../src/space/space-context', () => ({ useSpace: () => ({ reading: { resumes: {} }, current: { id: 'tidewater' } }) }));

// eslint-disable-next-line @typescript-eslint/no-require-imports
const { SinceChoices } = require('../src/features/roots/page/since') as typeof import('../src/features/roots/page/since');
// eslint-disable-next-line @typescript-eslint/no-require-imports
const { branchChoices } = require('@ui/rules/roots/properties') as typeof import('@ui/rules/roots/properties');

const ROOT = 'roots/characters/nora.md';

// The first chapter's part is among those listed; the last one of the tree is not.
const nodes = mockView.nodes.map((node) => ({ ...node, code: node.label })) as never[];
const listed = branchChoices(nodes, null)[0]!;
const elsewhere = branchChoices(nodes, null).find((node) => node.parentId !== listed.parentId)!;

it.each([listed, elsewhere])('«Desde cuándo»: what holds keeps its row, marked, in whatever part of the tree it is: %#', (picked) => {
  let tree!: renderer.ReactTestRenderer;
  act(() => {
    tree = renderer.create(<SinceChoices open={{ root: ROOT, nodes } as never} asked={{ value: { since: referenceTo(ROOT, picked.id) } as never, choose: () => undefined }} done={() => undefined} />);
  });
  const row = tree.root.findAll((node) => node.props.testID === `since-to-${picked.id}` && typeof node.type !== 'string')[0]!;
  expect(row.findAll((node) => node.props.testID === 'radio-on').length).toBeGreaterThan(0);
  act(() => tree.unmount());
});

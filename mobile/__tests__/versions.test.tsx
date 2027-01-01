// «Ver versiones» on the phone: the Mac's list and words, one version read, and recovered only after what she typed is in the file.
import renderer, { act } from 'react-test-renderer';

const mockEditor = jest.fn();
jest.mock('../src/editor/EditorView', () => ({ EditorView: (props: { blocks: unknown }) => (mockEditor(props), null) }));
jest.mock('../src/theme/palette', () => ({ usePalette: () => new Proxy({}, { get: () => '#000' }), useScheme: () => 'light', withAlpha: () => '#000' }));
jest.mock('../src/ui/Icon', () => ({ Icon: () => null }));

// eslint-disable-next-line @typescript-eslint/no-require-imports
const { useVersions } = require('../src/features/review/use-versions') as typeof import('../src/features/review/use-versions');
// eslint-disable-next-line @typescript-eslint/no-require-imports
const { VersionsBody } = require('../src/features/review/versions') as typeof import('../src/features/review/versions');

const calls: string[] = [];
const NOW = Math.floor(Date.now() / 1000);
const space = {
  partVersions: () => [{ id: 'v1', at: NOW - 3600, name: 'Versión con nombre: Antes del faro', automatic: false }],
  partStamp: () => ({ revision: 'r', modifiedAt: NOW }),
  versionBlocks: () => JSON.stringify([{ kind: 'paragraph', id: 'a', runs: [] }]),
  restoreVersion: jest.fn(() => void calls.push('restore')),
};
const saver = { current: { state: 'saved', changedOutside: false, flush: async () => void calls.push('flush') } };
const ports = { space, work: 'tidewater', part: 'a.md', saver, reread: async () => void calls.push('reread') } as never;
const close = jest.fn();

function Probe({ verse = false }: { verse?: boolean }) {
  return <VersionsBody ctl={useVersions(ports, true, close)} verse={verse} />;
}

const flushed = async () => {
  for (let i = 0; i < 4; i += 1) await act(async () => undefined);
};
const byId = (tree: renderer.ReactTestRenderer, id: string) => tree.root.findAll((node) => node.props.testID === id && typeof node.type !== 'string');
const press = async (tree: renderer.ReactTestRenderer, id: string) => {
  await act(async () => byId(tree, id).find((node) => typeof node.props.onPress === 'function')!.props.onPress());
  await flushed();
};
async function open(verse = false) {
  let tree!: renderer.ReactTestRenderer;
  act(() => void (tree = renderer.create(<Probe verse={verse} />)));
  await flushed();
  return tree;
}

beforeEach(() => {
  calls.length = 0;
  jest.clearAllMocks();
  saver.current.state = 'saved';
});

it('E126 · the versions of a text are listed with the words of the Mac, and «Ahora» goes back to writing', async () => {
  const tree = await open();
  const said = JSON.stringify(tree.toJSON());
  expect(said).toContain('Ahora');
  expect(said).toContain('Antes del faro');
  await press(tree, 'version-0');
  expect(close).toHaveBeenCalled();
});

it('E126 · a version is read without editing, and recovered after what she typed is saved', async () => {
  const tree = await open();
  await press(tree, 'version-1');
  expect(mockEditor.mock.calls.at(-1)![0]).toMatchObject({ editable: false });
  calls.length = 0;
  await press(tree, 'version-restore');
  expect(calls).toEqual(['flush', 'restore', 'reread']);
  expect(close).toHaveBeenCalled();
});

it('E126 · a version of a poem is read with its lines, as the part it is of', async () => {
  for (const verse of [true, false]) {
    await press(await open(verse), 'version-1');
    expect(mockEditor.mock.calls.at(-1)![0]).toMatchObject({ shown: { verse } });
  }
});

it('E126 · nothing is put over words that are not in the file yet', async () => {
  const tree = await open();
  await press(tree, 'version-1');
  saver.current.state = 'unsaved';
  await press(tree, 'version-restore');
  expect(space.restoreVersion).not.toHaveBeenCalled();
  expect(JSON.stringify(tree.toJSON())).toContain('No se pudo recuperar esta versión.');
});

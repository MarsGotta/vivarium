// E113 on the phone and the tablet (the boards of the header image and «EstadosCabecera»): put, touched, changed, taken away and
// given back, refused, missing, published, and what publishing lets her take with her.
import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import { AccessibilityInfo, Text } from 'react-native';
import renderer, { act } from 'react-test-renderer';
import { es } from '@ui/copy/es';
import type { BranchView } from '@engine/bindings';

import { headerImage } from '../src/copy/copy';
import { actionsFor, drawnSize, pickedName, problemWords, refusalOf } from '../src/features/writing/cover-model';
import { Takeaway } from '../src/features/writing/takeaway';
import { useCover, type CoverController } from '../src/features/writing/use-cover';
import { useOutputs, type OutputsController } from '../src/features/publishing/use-outputs';
import type { ReviewPorts } from '../src/editor/part-ports';
import { HeaderImage } from '../src/features/writing/cover';
import { CoverPopup } from '../src/features/writing/cover-popup';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';

const mockPick = jest.fn();
const mockKeep = jest.fn();
const mockFolder = jest.fn();
jest.mock('../src/features/writing/cover-sources', () => ({ pickPicture: (source: string) => mockPick(source), keepInPhotos: (path: string) => mockKeep(path) }));
jest.mock('../src/features/publishing/outputs-folder', () => ({ pickOutputsFolder: (last: string | null) => mockFolder(last) }));
jest.mock('../src/ui/insets', () => ({ useInsets: () => ({ top: 0, bottom: 0 }) }));

type Tree = renderer.ReactTestRenderer;

const FARO = { path: 'part-1.assets/faro.png', alt: 'Un faro' };
const done = (payload: unknown) => ({ tag: 'Done', inner: { json: JSON.stringify(payload) } });
const failed = (detail: string) => ({ tag: 'Failed', inner: { detail } });
const branch = { label: 'Parte (I)', level: { noun: 'parte', gender: 'feminine' } } as BranchView;

let held: { cover: typeof FARO | null; file: string | null };
const space = {
  partCover: jest.fn(() => JSON.stringify(held)),
  putPartCover: jest.fn(),
  removePartCover: jest.fn(),
  restorePartCover: jest.fn(),
  describePartCover: jest.fn(),
  outputsFolder: jest.fn((): string | undefined => undefined),
  saveOutputs: jest.fn(),
};

const saver = { current: { state: 'saved', revision: 'r1', flush: async () => undefined, written: jest.fn(), changedOutside: false } };
const portsOf = (part: string) => ({ space, work: 'mareas', part, saver }) as unknown as ReviewPorts;
const PORTS = [portsOf('branches/part-1.md'), portsOf('branches/part-2.md')] as const;

let cover!: CoverController;
let outputs!: OutputsController;
function Screen({ frozen, opened, wide, at }: { frozen: boolean; opened: object; wide: boolean; at: 0 | 1 }) {
  const ports = PORTS[at];
  cover = useCover(ports, opened, null, wide ? 'iPad' : 'iPhone');
  outputs = useOutputs(ports);
  return (
    <>
      <HeaderImage cover={cover} frozen={frozen} />
      <CoverPopup cover={cover} wide={wide} frozen={frozen} />
      <Takeaway branch={branch} outputs={outputs} cover={cover} />
      {cover.notice ? <Text testID="said">{cover.notice.text}</Text> : null}
    </>
  );
}

const PART = {};
const screen = (props: { frozen?: boolean; opened?: object; wide?: boolean; at?: 0 | 1 }) => (
  <KimenThemeProvider theme={selectVivariumTheme} groups={[icon].map(vivariumGroup)}>
    <Screen frozen={props.frozen ?? false} opened={props.opened ?? PART} wide={props.wide ?? false} at={props.at ?? 0} />
  </KimenThemeProvider>
);

let tree: Tree;
function draw(props: Parameters<typeof screen>[0] = {}) {
  act(() => void (tree = renderer.create(screen(props))));
}
const wait = (time = 0) => act(async () => void (await jest.advanceTimersByTimeAsync(time)));
const all = (id: string) => tree.root.findAll((node) => node.props.testID === id && typeof node.type === 'string');
const has = (id: string) => all(id).length > 0;
const press = async (id: string) => {
  await act(async () => void tree.root.findAll((node) => node.props.testID === id && typeof node.props.onPress === 'function')[0]!.props.onPress());
  await wait();
};
const words = () => tree.root.findAll((node) => String(node.type) === 'Text').map((node) => node.children.join(''));
const run = async (work: () => unknown) => {
  await act(async () => void (await work()));
  await wait();
};

beforeEach(() => {
  jest.useFakeTimers();
  jest.clearAllMocks();
  jest.spyOn(AccessibilityInfo, 'announceForAccessibility').mockImplementation(() => undefined);
  held = { cover: FARO, file: '/space/faro.png' };
  mockPick.mockResolvedValue({ kind: 'picked', path: '/tmp/muelle.png', name: 'muelle.png' });
  mockKeep.mockResolvedValue('done');
  space.putPartCover.mockReturnValue(done({ revision: 'r2', cover: null }));
  space.removePartCover.mockImplementation(() => {
    held = { cover: null, file: null };
    return done({ revision: 'r2', cover: null });
  });
  space.restorePartCover.mockReturnValue(done({ revision: 'r3', cover: null }));
});
afterEach(() => {
  act(() => tree?.unmount());
  jest.useRealTimers();
});

describe('the rules of the header image', () => {
  it('draws it whole, never wider than the column nor taller than 320', () => {
    expect(drawnSize(640, 260, 320)).toEqual({ width: 320, height: 130 });
    expect(drawnSize(300, 600, 360)).toEqual({ width: 160, height: 320 });
  });

  it('offers a published part only the way to Fotos', () => {
    expect(actionsFor(true).map((action) => action.label)).toEqual([headerImage.keep]);
    expect(actionsFor(false).map((action) => action.label)).toEqual(['Cambiar', 'Describir', 'Guardar en Fotos', 'Quitar']);
  });

  it('names the copy with the ending of the file the picker left', () => {
    expect(pickedName('file:///t/A1.heic', 'IMG_2.HEIC')).toBe('IMG_2.HEIC');
    expect(pickedName('file:///t/A1.jpeg', 'IMG_2.HEIC')).toBe('IMG_2.jpeg');
    expect(pickedName('file:///t/mi%20foto.png', null)).toBe('mi foto.png');
  });

  it('says why in the words of the boards', () => {
    expect(problemWords(refusalOf('notImage'), 'iPhone')).toBe(es.cover.notImage);
    expect(problemWords(refusalOf('other'), 'iPhone')).toBe(es.cover.saveFailed);
    expect(problemWords('photosDenied', 'iPad')).toContain('Ajustes del iPad');
  });
});

describe('the image above the title', () => {
  it('is put from any of the three sources, and the first one says nothing', async () => {
    held = { cover: null, file: null };
    draw();
    expect(has('cover-image')).toBe(false);
    await run(() => cover.show('sources', { x: 0, y: 0, width: 0, height: 0 }));
    for (const label of [headerImage.photos, headerImage.camera, headerImage.files]) expect(words()).toContain(label);
    await run(() => cover.choose('photos'));
    expect(space.putPartCover).toHaveBeenCalledWith('mareas', 'branches/part-1.md', '/tmp/muelle.png', 'muelle.png', 'r1');
    expect(cover.notice).toBeNull();
  });

  it('is changed with a notice whose «Deshacer» gives back the one before', async () => {
    draw();
    await run(() => cover.choose('files'));
    expect(cover.notice?.text).toBe(es.cover.changed);
    await run(() => cover.notice!.act!());
    expect(space.restorePartCover).toHaveBeenCalledWith('mareas', 'branches/part-1.md', JSON.stringify(FARO), 'r1');
  });

  it('is taken away without asking, and is not given back over a part read again', async () => {
    draw();
    await run(() => cover.remove());
    expect(cover.notice?.text).toBe(es.cover.removed);
    const undo = cover.notice!.act!;
    act(() => tree.update(screen({ opened: {} })));
    await run(undo);
    expect(space.restorePartCover).not.toHaveBeenCalled();
    expect(cover.notice?.text).toBe(es.calendar.changedSince);
  });

  it('stays when what she chooses is no image, and lets her choose another', async () => {
    space.putPartCover.mockReturnValue(failed('notImage'));
    draw();
    await run(() => cover.choose('files'));
    expect(words()).toContain(es.cover.notImage);
    expect(has('cover-image')).toBe(true);
    await press('cover-other');
    expect(has('cover-popup-sources')).toBe(true);
  });

  it('tries the same picture again when it could not be saved', async () => {
    space.putPartCover.mockReturnValueOnce(failed('save'));
    draw();
    await run(() => cover.choose('files'));
    expect(words()).toContain(es.cover.saveFailed);
    await press('cover-retry');
    expect(space.putPartCover).toHaveBeenCalledTimes(2);
    expect(has('cover-failure')).toBe(false);
  });

  it('is not touched by the picture she chose for the part before, which came once she had left it', async () => {
    let bring!: (picked: object) => void;
    mockPick.mockReturnValue(new Promise((resolve) => (bring = resolve)));
    draw();
    act(() => void cover.choose('photos'));
    held = { cover: null, file: null };
    act(() => tree.update(screen({ opened: {}, at: 1 })));
    held = { cover: FARO, file: '/space/faro.png' };
    await run(() => bring({ kind: 'picked', path: '/tmp/muelle.png', name: 'muelle.png' }));
    expect(space.putPartCover).not.toHaveBeenCalled();
    expect(has('cover-image')).toBe(false);
    expect(has('cover-failure')).toBe(false);
    expect(cover.notice).toBeNull();
  });

  it('says nothing of a change of the part before that could not be made once she had left it', async () => {
    let settle!: () => void;
    const flush = jest.spyOn(saver.current, 'flush').mockReturnValueOnce(new Promise<undefined>((resolve) => (settle = () => resolve(undefined))));
    space.removePartCover.mockReturnValueOnce(failed('save'));
    draw();
    act(() => void cover.remove());
    held = { cover: null, file: null };
    act(() => tree.update(screen({ opened: {}, at: 1 })));
    held = { cover: FARO, file: '/space/faro.png' };
    await run(settle);
    flush.mockRestore();
    expect(has('cover-image')).toBe(false);
    expect(has('cover-failure')).toBe(false);
  });

  it('says it is not found, with «Buscarla» and «Quitar», and neither on a published part', async () => {
    held = { cover: FARO, file: null };
    draw();
    expect(words()).toContain(es.cover.missing);
    await press('cover-missing-remove');
    expect(space.removePartCover).toHaveBeenCalled();
    act(() => tree.unmount());
    held = { cover: FARO, file: null };
    draw({ frozen: true });
    expect(has('cover-missing')).toBe(true);
    expect(has('cover-find')).toBe(false);
  });

  it('is described, and saved by itself after a pause', async () => {
    draw();
    await run(() => cover.show('describe', { x: 0, y: 0, width: 300, height: 100 }));
    space.describePartCover.mockReturnValue(done({ revision: 'r2', cover: null }));
    const input = tree.root.findAll((node) => node.props.testID === 'cover-words' && typeof node.props.onChangeText === 'function')[0]!;
    act(() => input.props.onChangeText('Un muelle\nde noche'));
    await wait(600);
    expect(space.describePartCover).toHaveBeenLastCalledWith('mareas', 'branches/part-1.md', 'Un muelle de noche', 'r1');
  });

  it('writes her description in no other part when the one it was asked over has gone from under it', async () => {
    draw();
    await run(() => cover.show('describe', { x: 0, y: 0, width: 300, height: 100 }));
    const input = tree.root.findAll((node) => node.props.testID === 'cover-words' && typeof node.props.onChangeText === 'function')[0]!;
    act(() => input.props.onChangeText('Un muelle de noche'));
    held = { cover: { ...FARO, alt: 'Una barca' }, file: '/space/barca.png' };
    await run(() => tree.update(screen({ opened: {}, at: 1 })));
    await wait(600);
    act(() => tree.unmount());
    expect(space.describePartCover).not.toHaveBeenCalled();
  });

  it('asks Fotos for the file, and says so when she does not let it', async () => {
    mockKeep.mockResolvedValue('denied');
    draw();
    await run(() => cover.keep());
    expect(mockKeep).toHaveBeenCalledWith('/space/faro.png');
    expect(words()).toContain(problemWords('photosDenied', 'iPhone'));
  });
});

describe('what she takes with her when publishing', () => {
  it('shows the image line only when there is an image', () => {
    draw();
    expect(has('publish-image')).toBe(true);
    // Both `Publicar` boards fill the thumbnail with the picture.
    expect(tree.root.findAll((node) => node.props.testID === 'publish-thumbnail')[0]!.props.resizeMode).toBe('cover');
    act(() => tree.unmount());
    held = { cover: null, file: null };
    draw();
    expect(has('publish-image')).toBe(false);
    expect(words()).toContain(es.outputs.hint);
  });

  it('saves both files into the folder she chooses', async () => {
    mockFolder.mockResolvedValue('/elegida');
    space.outputsFolder.mockReturnValue('/antes');
    space.saveOutputs.mockReturnValue(done({ failed: [] }));
    draw();
    await run(() => outputs.save());
    expect(mockFolder).toHaveBeenCalledWith('/antes');
    expect(space.saveOutputs.mock.calls[0]!.slice(0, 4)).toEqual(['mareas', 'branches/part-1.md', 'r1', '/elegida']);
    expect(words()).toContain(es.outputs.done);
  });

  it('says which one failed and tries again into the same folder', async () => {
    mockFolder.mockResolvedValue('/elegida');
    space.saveOutputs.mockReturnValue(done({ failed: ['pdf'] }));
    draw();
    await run(() => outputs.save());
    expect(words()).toContain(es.outputs.failedPdf);
    await press('outputs-retry');
    expect(mockFolder).toHaveBeenCalledTimes(1);
    expect(space.saveOutputs.mock.calls[1]![3]).toBeUndefined();
  });

  it('writes nothing when she chooses no folder, and says so', async () => {
    mockFolder.mockResolvedValue(null);
    draw();
    await run(() => outputs.save());
    expect(space.saveOutputs).not.toHaveBeenCalled();
    expect(words()).toContain(es.outputs.cancelled);
  });
});

describe('a description written while another is still being saved', () => {
  it('ends on disk as the last one she wrote (E113)', async () => {
    space.describePartCover.mockImplementation((_work: string, _part: string, alt: string) => {
      held = { ...held, cover: { ...FARO, alt } };
      return done({ revision: 'r2', cover: null });
    });
    let release!: () => void;
    const slow = new Promise<undefined>((resolve) => (release = () => resolve(undefined)));
    const flush = jest.spyOn(saver.current, 'flush').mockImplementationOnce(() => slow);
    draw();
    await run(() => cover.describe('Un faro de'));
    await run(() => cover.describe('Un faro de noche'));
    await run(() => cover.describe('Un faro de noche, apagado'));
    await run(release);
    expect(held.cover?.alt).toBe('Un faro de noche, apagado');
    expect(space.describePartCover).toHaveBeenCalledTimes(2);
    flush.mockRestore();
  });
});

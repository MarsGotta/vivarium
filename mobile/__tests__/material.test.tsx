// The material on the phone and the tablet: the list under its kinds, a thing read, quoted into the part and taken away, and «Añadir
// material». The space is a made-up one.
import { KimenThemeProvider } from '@kimen/react-native/theme';
import { tokens as button } from '@kimen/react-native/theme/onmars/ki-button';
import { tokens as icon } from '@kimen/react-native/theme/onmars/ki-icon';
import type { ReactElement } from 'react';
import { Linking } from 'react-native';
import { SafeAreaProvider } from 'react-native-safe-area-context';
import renderer, { act } from 'react-test-renderer';

import { openMaterial } from '../src/space/routes';
import { selectVivariumTheme, vivariumGroup } from '../src/theme/vivarium-theme';

const PART = 'branches/ep1-first-tide/ch-01-nora/part-1.md';
const INTERVIEW = 'material/2026-12-04-1.md';
const PAGE = 'material/2026-12-05-1.md';

const thing = (id: string, title: string, kind: string | null, more: Record<string, unknown> = {}) => ({ id, title, source: null, lines: 2, attributed: 2, scenes: 0, proposed: 0, kind, added: '2026-12-04', origin: null, media: null, pictures: [], minutes: null, pages: null, underlined: [], ...more });
const DOCUMENTS = [thing(INTERVIEW, 'Lena, la farera', 'interview', { minutes: 12 }), thing(PAGE, 'Las mareas vivas', 'web', { origin: 'https://example.test/mareas' }), thing('t1e1.md', 'Temporada 1 · Episodio 1', null)];
const line = (id: string, text: string, speaker: string | null, time: string | null) => ({ id, scene: null, speaker, addressee: null, text, time, proposal: null, attributed: true });

let mockWidth = 393;
let mockParams: Record<string, string> = {};
let mockDocuments: unknown[] = DOCUMENTS;
const mockPick = jest.fn();
const mockPhotos = jest.fn();
const mockSpace = {
  canonDocuments: () => JSON.stringify(mockDocuments),
  canonDocument: (_: string, id: string) => JSON.stringify({ document: (mockDocuments as { id: string }[]).find((one) => one.id === id), scenes: [], lines: [line('l1', 'La marea subía antes de cenar.', 'Lena', '03:21'), line('l2', 'Nadie miraba el faro.', 'Lena', '03:40')] }),
  canonSearch: () => JSON.stringify({ hits: [], total: 0 }),
  materialUsage: jest.fn(() => JSON.stringify([])),
  materialFile: jest.fn(() => undefined),
  materialAddress: jest.fn(() => 'https://example.test/mareas'),
  removeMaterial: jest.fn(),
  restoreMaterial: jest.fn(),
  keepMaterialAgain: jest.fn(async () => false),
  addMaterialFile: jest.fn(() => INTERVIEW),
  addMaterialPictures: jest.fn(() => INTERVIEW),
  addMaterialLink: jest.fn(async () => PAGE),
  addMaterialRecording: jest.fn(() => INTERVIEW),
  missingBeside: jest.fn((): string[] => []),
};
const mockDevice = {
  pdfPages: jest.fn(async (): Promise<string[] | null> => ['La marea.', '']),
  askMicrophone: jest.fn(async () => true),
  askSpeech: jest.fn(async () => true),
  start: jest.fn(async () => undefined),
  pause: jest.fn(),
  resume: jest.fn(() => true),
  status: jest.fn(() => ({ seconds: 372, level: 0.2, recording: true })),
  stop: jest.fn(),
  pack: jest.fn(async () => undefined),
  transcribe: jest.fn(async (): Promise<{ second: number; text: string }[] | null> => [{ second: 2.4, text: 'La marea subía.' }]),
};
const mockKept = { list: [] as { sound: string; packed: string }[], drop: jest.fn() };
const mockCamera = { permission: jest.fn(async () => ({ granted: true })), launch: jest.fn() };
const mockContext = { space: mockSpace, reading: { works: [], views: {} }, current: { id: 'tidewater', title: 'Tidewater' }, reload: jest.fn() };

jest.mock('expo-router', () => ({ useFocusEffect: () => undefined, router: { push: jest.fn(), back: jest.fn(), navigate: jest.fn() }, useLocalSearchParams: () => mockParams }));
jest.mock('../src/space/space-context', () => ({ useSpace: () => mockContext }));
jest.mock('../src/space/use-fresh', () => ({ useEngine: (read: () => unknown) => read(), useFresh: () => [null, 0] }));
jest.mock('../src/space/use-work-views', () => ({ useWorkViews: () => ({ views: { materialName: 'Canon' } }) }));
jest.mock('../src/features/material/Canon', () => ({ CanonScreen: (props: Record<string, unknown>) => require('react').createElement('CanonShown', props) }));
jest.mock('../src/features/roots/addition', () => ({ Addition: () => null, AdditionLine: () => null }));
jest.mock('../src/features/roots/use-addition', () => ({ useAddition: () => ({ open: mockAdd }) }));
jest.mock('react-native-webview', () => ({ WebView: (props: Record<string, unknown>) => require('react').createElement('WebViewShown', props) }));
jest.mock('expo-secure-store', () => ({}));
jest.mock('expo-file-system', () => ({ File: { pickFileAsync: () => mockPick() } }));
jest.mock('../src/platform/device', () => ({ deviceModule: () => mockDevice }));
jest.mock('../src/features/material/recordings', () => ({ newRecording: () => ({ sound: '/r/new.caf', packed: '/r/new.m4a' }), keptRecordings: () => mockKept.list, dropRecording: (kept: unknown) => mockKept.drop(kept) }));
jest.mock('expo-image-picker', () => ({ requestCameraPermissionsAsync: () => mockCamera.permission(), launchCameraAsync: (options: unknown) => mockCamera.launch(options), launchImageLibraryAsync: () => mockPhotos(), UIImagePickerPreferredAssetRepresentationMode: { Compatible: 'compatible' } }));
jest.mock('react-native/Libraries/Utilities/useWindowDimensions', () => ({
  __esModule: true,
  default: () => ({ width: mockWidth, height: 852, scale: 2, fontScale: 1 }),
}));
const mockAdd = jest.fn(async () => undefined);

const { router } = require('expo-router') as { router: { push: jest.Mock } };
const { holdPart, takeQuote } = require('../src/space/quote') as typeof import('../src/space/quote');
const { materialList, listFoot } = require('../src/features/material/material-model') as typeof import('../src/features/material/material-model');
const { MaterialScreen, MaterialView } = require('../src/features/material/Material') as typeof import('../src/features/material/Material');
const { MaterialAdd } = require('../src/features/material/material-add') as typeof import('../src/features/material/material-add');

const trees: renderer.ReactTestRenderer[] = [];
const wrap = (screen: ReactElement) => (
  <SafeAreaProvider initialMetrics={{ frame: { x: 0, y: 0, width: mockWidth, height: 852 }, insets: { top: 59, left: 0, right: 0, bottom: 34 } }}>
    <KimenThemeProvider theme={selectVivariumTheme} groups={[button, icon].map(vivariumGroup)}>
      {screen}
    </KimenThemeProvider>
  </SafeAreaProvider>
);
function draw(screen: ReactElement): renderer.ReactTestRenderer {
  let tree!: renderer.ReactTestRenderer;
  act(() => void (tree = renderer.create(wrap(screen))));
  trees.push(tree);
  return tree;
}
const byId = (tree: renderer.ReactTestRenderer, id: string) => tree.root.findAll((node) => node.props.testID === id && typeof node.type !== 'string');
const said = (tree: renderer.ReactTestRenderer) => tree.root.findAll((node) => String(node.type) === 'Text').map((node) => node.children.filter((child) => typeof child === 'string').join('')).join('\n');
async function press(tree: renderer.ReactTestRenderer, id: string) {
  const target = byId(tree, id).find((node) => typeof node.props.onPress === 'function');
  if (!target) throw new Error(`nothing to press at ${id}`);
  await act(async () => target.props.onPress({ nativeEvent: { pageX: 100, pageY: 200 } }));
  await act(async () => undefined);
}

beforeEach(() => {
  mockWidth = 393;
  mockParams = {};
  mockDocuments = DOCUMENTS;
  holdPart(null);
  jest.clearAllMocks();
});
afterEach(() => act(() => trees.splice(0).forEach((tree) => tree.unmount())));

describe('the view of the material', () => {
  it('opens the thing a result of the search is in each time, also the one she has just left for the list', async () => {
    const tree = draw(<MaterialScreen />);
    const ask = (line: string) => {
      openMaterial('tidewater', INTERVIEW, line);
      mockParams = (router.push.mock.lastCall as [{ params: Record<string, string> }])[0].params;
      act(() => tree.update(wrap(<MaterialScreen />)));
    };
    for (const line of ['l1', 'l2', 'l2']) {
      ask(line);
      expect(byId(tree, 'material-list')).toHaveLength(0);
      await press(tree, 'nav-back');
      expect(byId(tree, 'material-list').length).toBeGreaterThan(0);
    }
  });

  it('E166 · is named as the tree names it, under its kinds, with the transcripts apart', () => {
    const tree = draw(<MaterialScreen />);
    expect(said(tree)).toContain('Canon');
    expect(materialList(DOCUMENTS as never, 'Canon').map((group) => group.rows.length)).toEqual([1, 1, 1]);
    expect(listFoot('Canon')).toContain('aquí se llama Canon');
  });

  it('E163 · a row says what the thing is and what of it is used, and a line’s sheet says who and when', async () => {
    mockSpace.materialUsage.mockReturnValue(JSON.stringify([{ id: PART, root: false, title: '3.2 · Nora', quotes: 1, facts: 1 }]));
    const listed = draw(<MaterialScreen />);
    expect(said(listed)).toContain('12 min · 1 cita y 1 dato');
    expect(said(listed)).toContain('Página web, guardada el 4 dic');
    mockSpace.materialUsage.mockReturnValue(JSON.stringify([]));
    mockParams = { doc: INTERVIEW };
    const read = draw(<MaterialScreen />);
    expect(said(read)).toContain('Entrevista · 12 min · 2 líneas');
    expect(said(read)).not.toContain('añadida el');
    await press(read, 'line-l1');
    expect(said(read)).toContain('Lena · 03:21');
  });

  it('E163 · with nothing yet it says what goes there, and a work with only transcripts keeps the canon’s page', () => {
    mockDocuments = [];
    expect(byId(draw(<MaterialView />), 'material-empty').length).toBeGreaterThan(0);
    mockDocuments = [DOCUMENTS[2]];
    expect(draw(<MaterialView />).root.findAll((node) => String(node.type) === 'CanonShown')).toHaveLength(1);
  });

  it.each([393, 1180])('E163 · a thing is read where she is, at %i points', async (width) => {
    mockWidth = width;
    const tree = draw(<MaterialScreen />);
    await press(tree, `thing-${INTERVIEW}`);
    expect(said(tree)).toContain('La marea subía antes de cenar.');
    expect(said(tree)).toContain('Entrevista · 12 min');
    expect(byId(tree, 'material-list').length > 0).toBe(width > 700);
    expect(router.push).not.toHaveBeenCalled();
  });

  it('a transcript of the canon opens from the list in its own reader, and goes back to the list', async () => {
    const tree = draw(<MaterialScreen />);
    await press(tree, 'thing-t1e1.md');
    const shown = tree.root.findAll((node) => String(node.type) === 'CanonShown');
    expect(shown).toHaveLength(1);
    act(() => shown[0]!.props.onBack());
    expect(byId(tree, 'material-list').length).toBeGreaterThan(0);
  });

  it('an iPad held upright shows the thing alone, with the way back to the list', async () => {
    mockWidth = 820;
    const tree = draw(<MaterialScreen />);
    await press(tree, `thing-${INTERVIEW}`);
    expect(said(tree)).toContain('La marea subía antes de cenar.');
    expect(byId(tree, 'material-list')).toHaveLength(0);
    expect(byId(tree, 'material-search')).toHaveLength(0);
    await press(tree, 'material-to-list');
    expect(byId(tree, 'material-list').length).toBeGreaterThan(0);
  });

  it('a result of the search opens the thing with its line marked', () => {
    mockParams = { doc: INTERVIEW, line: 'l2' };
    const tree = draw(<MaterialScreen />);
    const chosen = (id: string) => byId(tree, id).find((node) => node.props.accessibilityState)?.props.accessibilityState.selected;
    expect([chosen('line-l1'), chosen('line-l2')]).toEqual([false, true]);
  });

  it('E163 · a line is quoted into the part she writes in, with its source under it', async () => {
    holdPart({ work: 'tidewater', id: PART, name: '3.2', label: '3.2 · Nora' });
    mockParams = { doc: INTERVIEW };
    const tree = draw(<MaterialScreen />);
    await press(tree, 'line-l1');
    expect(said(tree)).toContain('Citar en 3.2');
    await press(tree, 'line-cite');
    expect(takeQuote(PART)).toEqual({ words: 'La marea subía antes de cenar.', source: 'Lena, la farera · 03:21', href: `../../../${INTERVIEW}#l1` });
    expect(router.push).toHaveBeenCalledWith({ pathname: '/escribir', params: { work: 'tidewater', part: PART, title: '3.2 · Nora' } });
  });

  it('E163 · with no part open there is nothing to quote into, and a line is still added to a root', async () => {
    mockParams = { doc: INTERVIEW };
    const tree = draw(<MaterialScreen />);
    await press(tree, 'line-l1');
    expect(byId(tree, 'line-cite')).toHaveLength(0);
    await press(tree, 'line-add');
    expect(mockAdd).toHaveBeenCalledWith('La marea subía antes de cenar.', null, 'Lena, la farera');
  });

  it('E163 · says where it is used, and asks before taking away what is used', async () => {
    mockSpace.materialUsage.mockReturnValue(JSON.stringify([{ id: PART, root: false, title: '3.2 · Nora', quotes: 1, facts: 0 }]));
    mockParams = { doc: INTERVIEW };
    const tree = draw(<MaterialScreen />);
    expect(said(tree)).toContain('Dónde la usas');
    await press(tree, 'material-more');
    await press(tree, 'material-remove');
    expect(mockSpace.removeMaterial).not.toHaveBeenCalled();
    await press(tree, 'material-remove-confirm');
    expect(mockSpace.removeMaterial).toHaveBeenCalledWith('tidewater', INTERVIEW);
    await press(tree, 'material-undo');
    expect(mockSpace.restoreMaterial).toHaveBeenCalledWith('tidewater', INTERVIEW);
  });

  it('E163 · a kept page says when it could not be kept again', async () => {
    mockParams = { doc: PAGE };
    const tree = draw(<MaterialScreen />);
    await press(tree, 'material-keep-again');
    expect(mockSpace.keepMaterialAgain).toHaveBeenCalledWith('tidewater', PAGE);
    expect(said(tree)).toContain('Si no hay conexión');
  });
});

describe('«Añadir material»', () => {
  it('E166 · a link is pasted and added', async () => {
    const tree = draw(<MaterialAdd onClose={() => undefined} />);
    await press(tree, 'material-link-way');
    await act(async () => byId(tree, 'material-link').find((node) => node.props.onChangeText)?.props.onChangeText('https://example.test/mareas'));
    await press(tree, 'material-confirm');
    expect(mockSpace.addMaterialLink).toHaveBeenCalledWith('tidewater', 'https://example.test/mareas');
    expect(router.push).toHaveBeenCalledWith({ pathname: '/canon', params: expect.objectContaining({ work: 'tidewater', doc: PAGE }) });
  });

  it('E166 · several photos the device already has go in as one thing', async () => {
    mockPhotos.mockResolvedValue({ canceled: false, assets: [{ uri: 'file:///tmp/a.jpg', fileName: 'a.jpg' }, { uri: 'file:///tmp/b.jpg', fileName: 'b.jpg' }] });
    const tree = draw(<MaterialAdd onClose={() => undefined} />);
    await press(tree, 'material-photo-way');
    await press(tree, 'material-photos');
    await act(async () => byId(tree, 'material-name').find((node) => node.props.onChangeText)?.props.onChangeText('El faro'));
    await press(tree, 'material-confirm');
    expect(mockSpace.addMaterialPictures).toHaveBeenCalledWith('tidewater', 'El faro', ['a.jpg', 'b.jpg'], ['/tmp/a.jpg', '/tmp/b.jpg']);
  });

  it('E163 · a file that cannot be read is said, and nothing is added', async () => {
    mockPick.mockResolvedValue({ canceled: false, result: { uri: 'file:///tmp/plano.pdf', name: 'plano.pdf' } });
    mockSpace.addMaterialFile.mockImplementationOnce(() => {
      throw new Error('unreadable');
    });
    const tree = draw(<MaterialAdd onClose={() => undefined} />);
    await press(tree, 'material-file');
    await press(tree, 'material-confirm');
    expect(byId(tree, 'material-unreadable').length).toBeGreaterThan(0);
    expect(router.push).not.toHaveBeenCalled();
  });
});

describe('a file over the limit of the Mac', () => {
  const huge = 500 * 1024 * 1024 + 1;

  it('is said as the Mac says it, and is not read nor added', async () => {
    mockSpace.addMaterialFile.mockClear();
    mockPick.mockResolvedValue({ canceled: false, result: { uri: 'file:///tmp/marea.mov', name: 'marea.mov', size: huge } });
    const tree = draw(<MaterialAdd onClose={() => undefined} />);
    await press(tree, 'material-file');
    expect(said(tree)).toContain('«marea.mov» pesa demasiado');
    expect(said(tree)).toContain('El máximo es 500 MB. Añade una versión que pese menos.');
    expect(byId(tree, 'material-chosen')).toHaveLength(0);
    expect(byId(tree, 'material-confirm')).toHaveLength(0);
  });

  it('leaves out of the photos she chose the one that is over it, and adds the others', async () => {
    mockSpace.addMaterialFile.mockClear();
    mockPhotos.mockResolvedValue({ canceled: false, assets: [{ uri: 'file:///tmp/a.jpg', fileName: 'a.jpg', fileSize: 20 }, { uri: 'file:///tmp/b.jpg', fileName: 'b.jpg', fileSize: huge }] });
    const tree = draw(<MaterialAdd onClose={() => undefined} />);
    await press(tree, 'material-photo-way');
    await press(tree, 'material-photos');
    expect(said(tree)).toContain('«b.jpg» pesa demasiado');
    await press(tree, 'material-confirm');
    expect(mockSpace.addMaterialFile).toHaveBeenCalledWith('tidewater', 'a.jpg', '/tmp/a.jpg', undefined);
  });
});

describe('a file that came from outside', () => {
  const PDF = 'material/2026-12-06-1.md';
  const media = { [PDF]: 'material/2026-12-06-1.pdf' };
  const withPdf = () => {
    mockDocuments = [thing(PDF, 'El plano del faro', 'document', { pages: 3, media: media[PDF] })];
    mockParams = { doc: PDF };
  };

  it('E163 · a PDF is shown with no script, that file alone, and nowhere else to go', async () => {
    withPdf();
    mockSpace.materialFile.mockReturnValue('/space/tidewater/material/2026-12-06-1.pdf' as never);
    const tree = draw(<MaterialScreen />);
    await press(tree, 'material-open-pdf');
    const view = tree.root.findAll((node) => node.props.testID === 'material-pdf-view')[0]!;
    const address = 'file:///space/tidewater/material/2026-12-06-1.pdf';
    expect(view.props).toMatchObject({ javaScriptEnabled: false, domStorageEnabled: false, allowingReadAccessToURL: address, allowFileAccessFromFileURLs: false, allowUniversalAccessFromFileURLs: false, setSupportMultipleWindows: false });
    expect(view.props.onShouldStartLoadWithRequest({ url: address })).toBe(true);
    for (const url of ['https://example.test/', 'javascript:alert(1)', 'file:///space/tidewater/index.md', 'mailto:nora@example.test']) {
      expect(view.props.onShouldStartLoadWithRequest({ url })).toBe(false);
    }
  });

  it('E163 · a file the engine does not take for one has nothing to open it with', () => {
    withPdf();
    mockSpace.materialFile.mockReturnValue(undefined as never);
    expect(byId(draw(<MaterialScreen />), 'material-open-pdf')).toHaveLength(0);
  });

  it('E163 · an address that is not of the public web is not handed to the system', async () => {
    const opened = jest.spyOn(Linking, 'openURL');
    mockParams = { doc: PAGE };
    mockSpace.materialAddress.mockImplementationOnce(() => {
      throw new Error('not a page of the web');
    });
    const tree = draw(<MaterialScreen />);
    await press(tree, 'material-open-page');
    expect(opened).not.toHaveBeenCalled();
    opened.mockRestore();
  });
});

describe('a photo taken now', () => {
  it('E166 · goes in as a picture of its own, written again so that where it was taken stays out', async () => {
    mockCamera.launch.mockResolvedValue({ canceled: false, assets: [{ uri: 'file:///tmp/foto.jpg', fileName: 'foto.jpg' }] });
    const tree = draw(<MaterialAdd onClose={() => undefined} />);
    await press(tree, 'material-photo-way');
    await press(tree, 'material-camera');
    expect(mockCamera.launch).toHaveBeenCalledWith({ mediaTypes: ['images'], exif: false, quality: 0.9 });
    await press(tree, 'material-confirm');
    expect(mockSpace.addMaterialFile).toHaveBeenCalledWith('tidewater', 'foto.jpg', '/tmp/foto.jpg', undefined);
  });

  it('E166 · a refused camera is said with the way to Settings, and a camera that fails is said too', async () => {
    mockCamera.permission.mockResolvedValueOnce({ granted: false });
    const tree = draw(<MaterialAdd onClose={() => undefined} />);
    await press(tree, 'material-photo-way');
    await press(tree, 'material-camera');
    expect(said(tree)).toContain('Ajustes del iPhone');
    mockCamera.launch.mockRejectedValueOnce(new Error('no camera'));
    await press(tree, 'material-camera');
    expect(said(tree)).toContain('No se ha podido hacer la foto.');
    expect(byId(tree, 'material-chosen')).toHaveLength(0);
  });
});

describe('a PDF on this device', () => {
  it('E166 · goes in with the text of its pages', async () => {
    mockPick.mockResolvedValue({ canceled: false, result: { uri: 'file:///tmp/plano.pdf', name: 'plano.pdf' } });
    const tree = draw(<MaterialAdd onClose={() => undefined} />);
    await press(tree, 'material-file');
    await press(tree, 'material-confirm');
    expect(mockDevice.pdfPages).toHaveBeenCalledWith('/tmp/plano.pdf');
    expect(mockSpace.addMaterialFile).toHaveBeenCalledWith('tidewater', 'plano.pdf', '/tmp/plano.pdf', ['La marea.', '']);
  });
});

describe('a file that stayed on the Mac', () => {
  const PICTURE = 'material/2026-12-07-1.md';

  it('E129 · says where it is, and a file that is here says nothing of the kind', () => {
    mockDocuments = [thing(PICTURE, 'El faro', 'image', { media: 'material/2026-12-07-1.assets/faro.png' })];
    mockParams = { doc: PICTURE };
    expect(byId(draw(<MaterialScreen />), 'material-elsewhere')).toHaveLength(0);
    mockSpace.missingBeside.mockReturnValue(['2026-12-07-1.assets/faro.png']);
    const tree = draw(<MaterialScreen />);
    expect(said(tree)).toContain('«El faro» está en tu Mac');
    expect(mockSpace.missingBeside).toHaveBeenCalledWith('tidewater', PICTURE, ['2026-12-07-1.assets/faro.png']);
    mockSpace.missingBeside.mockReturnValue([]);
  });
});

describe('recording an interview', () => {
  const typed = async (tree: renderer.ReactTestRenderer, id: string, text: string) => act(async () => byId(tree, id).find((node) => node.props.onChangeText)?.props.onChangeText(text));
  const start = async () => {
    const tree = draw(<MaterialAdd onClose={() => undefined} />);
    await press(tree, 'material-record-start');
    return tree;
  };

  beforeEach(() => jest.useFakeTimers());
  afterEach(() => {
    act(() => trees.splice(0).forEach((tree) => tree.unmount()));
    jest.useRealTimers();
  });

  it('E166 · asks for the microphone, records with its clock, pauses, finishes, asks who speaks and keeps it', async () => {
    const tree = await start();
    expect(mockDevice.askMicrophone).toHaveBeenCalledTimes(1);
    expect(mockDevice.start).toHaveBeenCalledWith('/r/new.caf');
    await act(async () => jest.advanceTimersByTime(200));
    expect(said(tree)).toContain('06:12');
    expect(said(tree)).toContain('Se escribe sola, en este dispositivo');
    await press(tree, 'record-pause');
    expect(mockDevice.pause).toHaveBeenCalled();
    expect(said(tree)).toContain('En pausa');
    await press(tree, 'record-pause');
    expect(mockDevice.resume).toHaveBeenCalled();
    await press(tree, 'record-finish');
    expect(mockDevice.pack).toHaveBeenCalledWith('/r/new.caf', '/r/new.m4a');
    expect(mockDevice.transcribe).toHaveBeenCalledWith('/r/new.caf', 'es-ES');
    expect(mockKept.drop).not.toHaveBeenCalled();
    await typed(tree, 'record-speaker', 'Lena');
    await press(tree, 'record-keep');
    expect(mockSpace.addMaterialRecording).toHaveBeenCalledWith('tidewater', 'Lena', JSON.stringify([{ time: '0:02', text: 'La marea subía.' }]), '/r/new.m4a');
    expect(mockKept.drop).toHaveBeenCalledWith({ sound: '/r/new.caf', packed: '/r/new.m4a' });
    expect(router.push).toHaveBeenCalledWith({ pathname: '/canon', params: expect.objectContaining({ work: 'tidewater', doc: INTERVIEW }) });
  });

  it('E166 · a device that cannot write it says so, keeps the sound and takes what she types', async () => {
    mockDevice.transcribe.mockResolvedValueOnce(null);
    const tree = await start();
    await press(tree, 'record-finish');
    expect(said(tree)).toContain('No se ha podido escribir en este iPhone.');
    await typed(tree, 'record-typed', 'La marea subía.\n\nNadie la miraba.');
    await press(tree, 'record-keep');
    expect(mockSpace.addMaterialRecording).toHaveBeenCalledWith('tidewater', '', JSON.stringify([{ time: null, text: 'La marea subía.' }, { time: null, text: 'Nadie la miraba.' }]), '/r/new.m4a');
  });

  it('E166 · what cannot be put in the work stays on the device, and is said', async () => {
    mockSpace.addMaterialRecording.mockImplementationOnce(() => {
      throw new Error('full');
    });
    const tree = await start();
    await press(tree, 'record-finish');
    await press(tree, 'record-keep');
    expect(said(tree)).toContain('La grabación sigue en este iPhone.');
    expect(mockKept.drop).not.toHaveBeenCalled();
  });

  it('E166 · a sound that cannot be made ready stays on the device, and is said', async () => {
    mockDevice.pack.mockRejectedValueOnce(new Error('full'));
    const tree = await start();
    await press(tree, 'record-finish');
    expect(said(tree)).toContain('La grabación sigue en este iPhone.');
    expect(mockKept.drop).not.toHaveBeenCalled();
  });

  it('E166 · a refused microphone records nothing', async () => {
    mockDevice.askMicrophone.mockResolvedValueOnce(false);
    const tree = await start();
    expect(said(tree)).toContain('Ajustes del iPhone');
    expect(mockDevice.start).not.toHaveBeenCalled();
  });

  it('E166 · closing while the device asks for the microphone records nothing', async () => {
    let allow: (given: boolean) => void = () => undefined;
    mockDevice.askMicrophone.mockImplementationOnce(() => new Promise<boolean>((given) => (allow = given)));
    const tree = await start();
    act(() => tree.unmount());
    trees.pop();
    await act(async () => allow(true));
    expect(mockDevice.start).not.toHaveBeenCalled();
  });

  it('E166 · closing while the microphone is being opened closes it, and leaves nothing to offer', async () => {
    let opened: () => void = () => undefined;
    mockDevice.start.mockImplementationOnce(() => new Promise<undefined>((done) => (opened = () => done(undefined))));
    const tree = await start();
    act(() => tree.unmount());
    trees.pop();
    mockDevice.stop.mockClear();
    await act(async () => opened());
    expect(mockDevice.stop).toHaveBeenCalledTimes(1);
    expect(mockKept.drop).toHaveBeenCalledWith({ sound: '/r/new.caf', packed: '/r/new.m4a' });
  });

  it('E166 · what is already in the work is not put in twice because its first copy could not be deleted', async () => {
    mockKept.drop.mockImplementationOnce(() => {
      throw new Error('busy');
    });
    const tree = await start();
    await press(tree, 'record-finish');
    await press(tree, 'record-keep');
    expect(mockSpace.addMaterialRecording).toHaveBeenCalledTimes(1);
    expect(router.push).toHaveBeenCalledWith({ pathname: '/canon', params: expect.objectContaining({ work: 'tidewater', doc: INTERVIEW }) });
  });

  it('E166 · what interrupts it leaves what there is, and closing keeps it', async () => {
    mockDevice.status.mockReturnValueOnce({ seconds: 9, level: 0, recording: false });
    const tree = await start();
    await act(async () => jest.advanceTimersByTime(200));
    expect(said(tree)).toContain('Lo grabado está guardado.');
    act(() => tree.unmount());
    trees.pop();
    expect(mockDevice.stop).toHaveBeenCalled();
    expect(mockKept.drop).not.toHaveBeenCalled();
  });

  it('E166 · a recording left from before is offered, and only goes once she says so twice', async () => {
    mockKept.list = [{ sound: '/r/old.caf', packed: '/r/old.m4a' }];
    mockDocuments = DOCUMENTS;
    mockParams = {};
    const tree = draw(<MaterialScreen />);
    expect(said(tree)).toContain('Hay una grabación sin guardar');
    await press(tree, 'record-kept-discard');
    expect(mockKept.drop).not.toHaveBeenCalled();
    await press(tree, 'record-discard-cancel');
    await press(tree, 'record-kept-keep');
    expect(mockDevice.pack).toHaveBeenCalledWith('/r/old.caf', '/r/old.m4a');
    expect(mockDevice.askMicrophone).not.toHaveBeenCalled();
    expect(byId(tree, 'record-who').length).toBeGreaterThan(0);
    mockKept.list = [];
  });
});

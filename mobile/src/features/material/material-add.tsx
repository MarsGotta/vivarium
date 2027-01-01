// «Añadir material» (P18): a file, a link, photos the device has or one it takes now, and an interview recorded here. The file a
// picker left is read by the engine; the text of a PDF is read by the device.
import { es, fill } from '@ui/copy/es';
import { MAX_MATERIAL_BYTES } from '@ui/engine/media-bytes';
import { useState } from 'react';
import { Text, TextInput, View } from 'react-native';

import { deviceKind } from '../cloud/cloud-context';
import { deviceModule } from '../../platform/device';
import { useLaunchStep } from '../../platform/launch-step';
import { type Kept } from './recordings';
import { openMaterial } from '../../space/routes';
import { useSpace } from '../../space/space-context';
import { pathOfUri } from '../../platform/file-names';
import { headerImage } from '../../copy/copy';
import { pickedName } from '../writing/cover-model';
import { materialRows, recordCopy } from '../../copy/record-copy';
import { usePalette } from '../../theme/palette';
import { Btn, Group, IconButton, Row } from '../../ui/kit';
import { Sheet, SheetHead } from '../../ui/sheet';
import { MaterialRecord } from './material-record';

const words = es.material;

interface Chosen {
  readonly path: string;
  readonly name: string;
  readonly picture: boolean;
  /** As the picker says it; the engine asks the file again before reading it. */
  readonly size: number;
}

const PICTURE = /\.(jpe?g|png|gif|webp|heic)$/i;

// The pickers are loaded when she asks for one: Ramas holds the way here, and draws without them.
const fileSystem = () => require('expo-file-system') as typeof import('expo-file-system');
const imagePicker = () => require('expo-image-picker') as typeof import('expo-image-picker');

const chosen = (uri: string, name?: string | null, size = 0): Chosen => {
  const file = pickedName(uri, name);
  return { path: pathOfUri(uri), name: file, picture: PICTURE.test(file), size };
};

const tooBig = (file: Chosen): boolean => file.size > MAX_MATERIAL_BYTES;

async function fromFiles(): Promise<Chosen[]> {
  const out = await fileSystem().File.pickFileAsync();
  return out.canceled ? [] : [chosen(out.result.uri, out.result.name, out.result.size)];
}

// A picture is written again as it is taken in, so that nothing of where it was taken goes with it into the work.
const REWRITTEN = 0.9;

async function fromPhotos(): Promise<Chosen[]> {
  const ImagePicker = imagePicker();
  const out = await ImagePicker.launchImageLibraryAsync({ mediaTypes: ['images'], allowsMultipleSelection: true, exif: false, quality: REWRITTEN, preferredAssetRepresentationMode: ImagePicker.UIImagePickerPreferredAssetRepresentationMode.Compatible });
  return out.canceled ? [] : out.assets.map((asset) => chosen(asset.uri, asset.fileName, asset.fileSize));
}

/** A photo taken now, or null when she has not given the camera. */
async function fromCamera(): Promise<Chosen[] | null> {
  const ImagePicker = imagePicker();
  if (!(await ImagePicker.requestCameraPermissionsAsync()).granted) return null;
  const out = await ImagePicker.launchCameraAsync({ mediaTypes: ['images'], exif: false, quality: REWRITTEN });
  return out.canceled ? [] : out.assets.map((asset) => chosen(asset.uri, asset.fileName, asset.fileSize));
}

/** Writes what she chose or pasted into the material of a work, and answers its id. */
async function write(space: NonNullable<ReturnType<typeof useSpace>['space']>, work: string, { link, title, files }: { link: string; title: string; files: readonly Chosen[] }): Promise<string> {
  if (link.trim()) return space.addMaterialLink(work, link.trim());
  const [first] = files;
  if (files.length > 1 && files.every((file) => file.picture)) return space.addMaterialPictures(work, title.trim() || first!.name, files.map((file) => file.name), files.map((file) => file.path));
  const ending = /\.[^.]+$/.exec(first!.name)?.[0] ?? '';
  // A PDF that cannot be read, or asks for a password, goes without its text and the engine says so.
  const pages = ending.toLowerCase() === '.pdf' ? ((await deviceModule()?.pdfPages(first!.path)) ?? undefined) : undefined;
  return space.addMaterialFile(work, title.trim() ? `${title.trim()}${ending}` : first!.name, first!.path, pages);
}

/** What she has chosen or pasted, and adding it to the material of the open work. */
function useAdding(onClose: () => void) {
  const { space, current } = useSpace();
  const [files, setFiles] = useState<readonly Chosen[]>([]);
  const [link, setLink] = useState('');
  const [title, setTitle] = useState('');
  const [busy, setBusy] = useState(false);
  const [unreadable, setUnreadable] = useState<string | null>(null);
  const [refused, setRefused] = useState<readonly string[]>([]);
  const work = current?.id;

  const [problem, setProblem] = useState<string | null>(null);

  const pick = async (from: () => Promise<Chosen[] | null>, failed: string | null = null) => {
    setUnreadable(null);
    setProblem(null);
    const picked = await from().catch(() => {
      setProblem(failed);
      return [];
    });
    if (picked === null) return setProblem(fill(headerImage.cameraDenied, { device: deviceKind() }));
    if (picked.length === 0) return;
    const fit = picked.filter((file) => !tooBig(file));
    setRefused(picked.filter(tooBig).map((file) => file.name));
    setFiles(fit);
    setTitle(fit.length === 1 ? fit[0]!.name.replace(/\.[^.]+$/, '') : '');
    setLink('');
  };

  const add = async () => {
    if (!work || !space) return;
    setBusy(true);
    try {
      const id = await write(space, work, { link, title, files });
      onClose();
      openMaterial(work, id);
    } catch {
      setUnreadable(link.trim() || (files[0]?.name ?? ''));
      setBusy(false);
    }
  };

  return {
    files, link, title, busy, unreadable, problem, refused,
    ready: !busy && (link.trim() !== '' || files.length > 0),
    pickFiles: () => void pick(fromFiles),
    pickPhotos: () => void pick(fromPhotos),
    takePhoto: () => void pick(fromCamera, recordCopy.noPhoto),
    setLink,
    setTitle,
    takeOut: (name: string) => setFiles((was) => was.filter((file) => file.name !== name)),
    clear: () => {
      setFiles([]);
      setLink('');
      setTitle('');
      setUnreadable(null);
      setRefused([]);
      setProblem(null);
    },
    add: () => void add(),
  };
}

function Field({ value, onChange, label, testID, url }: { value: string; onChange: (text: string) => void; label: string; testID: string; url?: boolean }) {
  const p = usePalette();
  return (
    <TextInput
      testID={testID}
      accessibilityLabel={label}
      placeholder={url ? 'https://' : label}
      placeholderTextColor={p.ink3}
      value={value}
      onChangeText={onChange}
      autoCapitalize={url ? 'none' : 'sentences'}
      autoCorrect={!url}
      keyboardType={url ? 'url' : 'default'}
      style={{ minHeight: 44, marginTop: 10, paddingHorizontal: 16, borderRadius: 12, backgroundColor: p.raised, fontSize: 17, color: p.ink }}
    />
  );
}

type Way = 'menu' | 'link' | 'photo';

/** The four ways in, each with its line. A photo asks next whether it is taken now or already there. */
function Ways({ form, onWay, onRecord }: { form: ReturnType<typeof useAdding>; onWay: (way: Way) => void; onRecord: () => void }) {
  return (
    <Group>
      <Row icon="folder" title={materialRows.file} detail={materialRows.fileWhat} onPress={form.pickFiles} testID="material-file" />
      <Row icon="link-2" title={materialRows.link} detail={materialRows.linkWhat} onPress={() => onWay('link')} testID="material-link-way" />
      <Row icon="camera" title={materialRows.photo} onPress={() => onWay('photo')} testID="material-photo-way" />
      <Row icon="mic" title={recordCopy.record} detail={recordCopy.onDevice} onPress={onRecord} testID="material-record-start" />
    </Group>
  );
}

/** What she chose or pastes, asked only once there is something to add. */
function Asked({ form, way }: { form: ReturnType<typeof useAdding>; way: Way }) {
  const p = usePalette();
  if (form.files.length) {
    return (
      <>
        <Group testID="material-chosen">
          {form.files.map((file) => (
            <Row key={file.name} title={file.name} trailing={<IconButton name="x" label={fill(words.takeOut, { name: file.name })} color={p.ink2} onPress={() => form.takeOut(file.name)} />} />
          ))}
        </Group>
        <Field testID="material-name" label={words.name} value={form.title} onChange={form.setTitle} />
      </>
    );
  }
  if (way === 'photo') {
    return (
      <Group>
        <Row icon="camera" title={headerImage.camera} onPress={form.takePhoto} testID="material-camera" />
        <Row icon="image" title={headerImage.photos} onPress={form.pickPhotos} testID="material-photos" />
      </Group>
    );
  }
  return (
    <>
      <Field testID="material-link" url label={words.kinds.web} value={form.link} onChange={form.setLink} />
      <Text style={{ marginTop: 6, marginHorizontal: 16, fontSize: 13, lineHeight: 18, color: p.ink3 }}>{words.offline}</Text>
    </>
  );
}

/** A thing that is not added, and why. */
function Unadded({ heading, detail, testID }: { heading: string; detail: string; testID: string }) {
  const p = usePalette();
  return (
    <View testID={testID} style={{ marginTop: 10, marginHorizontal: 4 }}>
      <Text style={{ fontSize: 15, fontWeight: '600', color: p.ink }}>{heading}</Text>
      <Text style={{ fontSize: 13, lineHeight: 18, color: p.ink2 }}>{detail}</Text>
    </View>
  );
}

/** What could not be done, said under what she was asking. */
function Problems({ form }: { form: ReturnType<typeof useAdding> }) {
  const p = usePalette();
  return (
    <>
      {form.problem !== null ? <Text testID="material-problem" style={{ marginTop: 10, marginHorizontal: 4, fontSize: 13, lineHeight: 18, color: p.ink2 }}>{form.problem}</Text> : null}
      {form.refused.map((name) => (
        <Unadded key={name} testID="material-too-big" heading={fill(words.tooBigTitle, { name })} detail={words.tooBig} />
      ))}
      {form.unreadable !== null ? <Unadded testID="material-unreadable" heading={fill(words.unreadableTitle, { name: form.unreadable })} detail={words.unreadable} /> : null}
    </>
  );
}

/** `before` is a recording left from another time, to keep from here. */
export function MaterialAdd({ onClose, before = null }: { onClose: () => void; before?: Kept | null }) {
  const { current } = useSpace();
  const form = useAdding(onClose);
  const [recording, setRecording] = useState(before !== null);
  const [way, setWay] = useState<Way>('menu');
  useLaunchStep('record', () => setRecording(true));
  if (recording && current) return <MaterialRecord work={current.id} before={before} onClose={onClose} />;
  const asking = form.files.length > 0 || way !== 'menu';
  const back = () => {
    form.clear();
    setWay('menu');
  };
  return (
    <Sheet window onClose={onClose} testID="material-add">
      <SheetHead title={words.add} onClose={onClose} back={asking ? back : undefined} testID="material-add" />
      {asking ? <Asked form={form} way={way} /> : <Ways form={form} onWay={setWay} onRecord={() => setRecording(true)} />}
      <Problems form={form} />
      {form.files.length || way === 'link' ? <Btn wide label={words.confirm} disabled={!form.ready} onPress={form.add} testID="material-confirm" style={{ marginTop: 14 }} /> : null}
    </Sheet>
  );
}

// Where a header image comes from on the phone and the tablet, and where a copy of it goes: the system's photo picker, camera and
// Files, and Fotos. Every picker leaves a file in the app's own folder, asked for as it is: not edited, not re-encoded, its
// metadata not read and never as text. A build made for screenshots takes an invented picture left in the app's documents instead.
import { File } from 'expo-file-system';
import * as ImagePicker from 'expo-image-picker';
import * as MediaLibrary from 'expo-media-library';

import { pathOfUri } from '../../platform/file-names';
import { pickedName, type SourceId } from './cover-model';
import { fileUri } from '../../platform/file-names';

export type Picked =
  | { readonly kind: 'picked'; readonly path: string; readonly name: string }
  | { readonly kind: 'cancelled' | 'denied' | 'failed' };

const AS_IT_IS: ImagePicker.ImagePickerOptions = {
  mediaTypes: ['images'],
  allowsEditing: false,
  quality: 1,
  exif: false,
  base64: false,
  preferredAssetRepresentationMode: ImagePicker.UIImagePickerPreferredAssetRepresentationMode.Current,
};

const planted: () => Picked | null =
  process.env.EXPO_PUBLIC_E2E === '1' ? () => (require('../../e2e/cover') as typeof import('../../e2e/cover')).plantedPicture() : () => null;

const picked = (uri: string, name?: string | null): Picked => ({ kind: 'picked', path: pathOfUri(uri), name: pickedName(uri, name) });

function fromPicker(result: ImagePicker.ImagePickerResult): Picked {
  const asset = result.canceled ? undefined : result.assets[0];
  return asset ? picked(asset.uri, asset.fileName) : { kind: 'cancelled' };
}

async function takePhoto(): Promise<Picked> {
  const permission = await ImagePicker.requestCameraPermissionsAsync();
  if (!permission.granted) return { kind: 'denied' };
  return fromPicker(await ImagePicker.launchCameraAsync(AS_IT_IS));
}

/** Files takes anything, so that what is no image is said, and hands over a copy of it. */
async function fromFiles(): Promise<Picked> {
  const out = await File.pickFileAsync();
  return out.canceled ? { kind: 'cancelled' } : picked(out.result.uri, out.result.name);
}

async function fromSource(source: SourceId): Promise<Picked> {
  if (source === 'camera') return takePhoto();
  if (source === 'files') return fromFiles();
  return fromPicker(await ImagePicker.launchImageLibraryAsync(AS_IT_IS));
}

export async function pickPicture(source: SourceId): Promise<Picked> {
  try {
    return planted() ?? (await fromSource(source));
  } catch {
    return { kind: 'failed' };
  }
}

/** «Guardar en Fotos»: asks only for permission to add, and gives Fotos the file as it is. */
export async function keepInPhotos(path: string): Promise<'done' | 'denied' | 'failed'> {
  try {
    const permission = await MediaLibrary.requestPermissionsAsync(true);
    if (!permission.granted) return 'denied';
    await MediaLibrary.Asset.create(fileUri(path));
    return 'done';
  } catch {
    return 'failed';
  }
}

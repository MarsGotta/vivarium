// The header image of a part, a chapter or an episode on the phone and the tablet: what can be done with it and what is said when
// it cannot. The words and the refusals are the desktop's; only what a finger and a camera add is the phone's.
import type { PartCoverView } from '@engine/bindings';
import { es, fill } from '@ui/copy/es';
import type { CoverRefusal } from '@ui/rules/cover';

import { headerImage, type Device } from './copy';

/** The header image as the bridge tells it: what the part names, and where the file is when it is there. */
export interface HeldCover {
  readonly cover: PartCoverView | null;
  readonly file: string | null;
}

export const NO_COVER: HeldCover = { cover: null, file: null };

export type SourceId = 'photos' | 'camera' | 'files';
export type ActionId = 'change' | 'describe' | 'keep' | 'remove';

export interface Choice<T extends string> {
  readonly id: T;
  readonly label: string;
  readonly icon: string;
}

export const SOURCES: readonly Choice<SourceId>[] = [
  { id: 'photos', label: headerImage.photos, icon: 'images' },
  { id: 'camera', label: headerImage.camera, icon: 'camera' },
  { id: 'files', label: headerImage.files, icon: 'folder' },
];

const ACTIONS: readonly Choice<ActionId>[] = [
  { id: 'change', label: es.cover.change, icon: 'replace' },
  { id: 'describe', label: es.cover.describe, icon: 'text' },
  { id: 'keep', label: headerImage.keep, icon: 'download' },
  { id: 'remove', label: es.cover.remove, icon: 'trash-2' },
];

/** What touching the image offers: a published part keeps it as it is, and only lets her take a copy to Fotos. */
export function actionsFor(frozen: boolean): readonly Choice<ActionId>[] {
  return frozen ? ACTIONS.filter((action) => action.id === 'keep') : ACTIONS;
}

export type CoverProblem = CoverRefusal | 'cameraDenied' | 'photosDenied';

export function problemWords(problem: CoverProblem, device: Device): string {
  switch (problem) {
    case 'notImage':
      return es.cover.notImage;
    case 'tooBig':
      return es.media.tooBig;
    case 'save':
      return es.cover.saveFailed;
    case 'cameraDenied':
      return fill(headerImage.cameraDenied, { device });
    case 'photosDenied':
      return fill(headerImage.photosDenied, { device });
  }
}

/** The word the bridge refuses with, as the app's own kind of problem. */
export function refusalOf(detail: string): CoverRefusal {
  return detail === 'notImage' || detail === 'tooBig' ? detail : 'save';
}

const extensionOf = (name: string): string => /\.([A-Za-z0-9]+)$/.exec(name)?.[1] ?? '';

/** What the copy is named after: the name the picker gives, with the ending of the file it left, which is what the bytes are. */
export function pickedName(uri: string, given: string | null | undefined): string {
  const file = decodeURIComponent(uri.split('/').pop() ?? '');
  const ending = extensionOf(file);
  if (!given) return file;
  if (!ending || extensionOf(given).toLowerCase() === ending.toLowerCase()) return given;
  return `${given.replace(/\.[A-Za-z0-9]+$/, '')}.${ending}`;
}

/** A path on the device as an address the image and Photos take. */
export function fileUri(path: string): string {
  return `file://${path.split('/').map(encodeURIComponent).join('/')}`;
}

/** The size the image is drawn at: whole, never cropped, as wide as the column at most and 320 points high at most. */
export const TALLEST = 320;
export function drawnSize(width: number, height: number, column: number, tallest = TALLEST): { width: number; height: number } {
  if (width <= 0 || height <= 0 || column <= 0) return { width: column, height: 0 };
  const scale = Math.min(column / width, tallest / height);
  return { width: width * scale, height: height * scale };
}

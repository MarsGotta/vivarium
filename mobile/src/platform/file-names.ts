// A file or a folder of the device, as the engine takes its path, as the app's views take its address and as Files names it.
import { fill } from '@ui/copy/es';

import { bringIn as copy } from '../copy/bring-in-copy';
import type { Device } from '../copy/copy';

/** Where the picked folder lives, as Files names it: «iCloud Drive › tidewater», «En mi iPhone › tidewater». */
export function shownAs(path: string, device: Device): string {
  const parts = path.split('/').filter(Boolean);
  const name = parts[parts.length - 1] ?? '';
  if (path.includes('/Mobile Documents/')) return `${copy.iCloud} › ${name}`;
  if (path.includes('/File Provider Storage/') || path.includes('/Containers/Shared/AppGroup/')) return `${fill(copy.onMy, { device })} › ${name}`;
  return name;
}

/** The path the picker's URI names. */
export function pathOfUri(uri: string): string {
  return decodeURIComponent(uri.replace(/^file:\/\//, '').replace(/\/$/, ''));
}

/** A path on the device as an address the image and Photos take. */
export function fileUri(path: string): string {
  return `file://${path.split('/').map(encodeURIComponent).join('/')}`;
}

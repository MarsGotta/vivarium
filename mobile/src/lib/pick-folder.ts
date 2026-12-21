// The system's folder picker (Files: iCloud Drive, On My iPhone or another provider), as expo-file-system's
// `Directory.pickDirectoryAsync` opens it on iOS: the folder is opened in place, not copied, and the app holds its security-scoped
// access while it runs. The engine then copies the folder in, only reading it. A build made for screenshots gets an invented folder
// instead, put in the app's documents by whoever takes them; a normal build holds none of that.
import { Directory } from 'expo-file-system';

import { pathOfUri, shownAs } from '../model/bring-in';
import type { Device } from '../model/copy';

export interface Picked {
  /** The folder's path, as the engine reads it. */
  readonly path: string;
  /** Where it lives, as Files names it. */
  readonly shownAs: string;
}

const injected: () => Picked | null =
  process.env.EXPO_PUBLIC_E2E === '1' ? () => (require('../e2e/pick') as typeof import('../e2e/pick')).pickedForScreenshots() : () => null;

/** Opens the picker; null when she cancels or the folder cannot be opened. */
export async function pickFolder(device: Device): Promise<Picked | null> {
  const planted = injected();
  if (planted) return planted;
  try {
    const directory = await Directory.pickDirectoryAsync();
    const path = pathOfUri(directory.uri);
    return { path, shownAs: shownAs(path, device) };
  } catch {
    return null;
  }
}

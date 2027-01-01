import { Directory, File, Paths } from 'expo-file-system';

import { deviceFolder } from '../platform/device-folder';

/** The folder of the author space inside the app's documents. It is named for the app and never for a person. */
const SPACE_FOLDER = 'Espacio de autoría';

/** The marker that makes a folder an author space: the bytes the engine's store writes when the desktop creates one. */
export const SPACE_MARKER = 'vivarium: 1\nkind: author-space\n';

/** The invented fixture, only in a build made with `EXPO_PUBLIC_E2E=1`; a normal build holds none of it and starts empty. */
const fixtureFiles: () => Readonly<Record<string, string>> =
  process.env.EXPO_PUBLIC_E2E === '1' ? () => (require('../e2e/fixture') as typeof import('../e2e/fixture')).files : () => ({});

function write(space: Directory, relative: string, text: string): void {
  const file = new File(space, ...relative.split('/'));
  file.parentDirectory.create({ intermediates: true, idempotent: true });
  file.create();
  // On the disk before the engine opens the folder: `write` would only be under way.
  file.writeSync(text);
}

/**
 * The folder of the author space inside the app's documents. On first launch it holds the space's marker and nothing else
 * (her works come from her Mac, or later from a folder she brings); a build made for screenshots copies the invented fixture.
 * A folder a development build left under another name is not touched.
 */
export function prepareSpace(): string {
  const space = new Directory(Paths.document, SPACE_FOLDER);
  if (!space.exists) {
    space.create({ intermediates: true });
    const files = fixtureFiles();
    if (Object.keys(files).length === 0) write(space, 'vivarium.yml', SPACE_MARKER);
    for (const [relative, text] of Object.entries(files)) write(space, relative, text);
  }
  return pathOf(space);
}

const pathOf = (folder: Directory): string => decodeURIComponent(folder.uri.replace(/^file:\/\//, '').replace(/\/$/, ''));

/** The folder for what is this device's own, outside the space and the documents, so none of it travels or shows in Files. */
export function prepareDeviceFolder(): string {
  const folder = deviceFolder();
  folder.create({ intermediates: true, idempotent: true });
  return pathOf(folder);
}

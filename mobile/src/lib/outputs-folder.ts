// Where the HTML and the PDF go: a folder she chooses in Files, which the app may write in while it runs. A build made for
// screenshots takes a folder of the app's documents instead.
import { Directory } from 'expo-file-system';

import { pathOfUri } from '../model/bring-in';
import { fileUri } from '../model/cover';

const planted: () => string | null =
  process.env.EXPO_PUBLIC_E2E === '1' ? () => (require('../e2e/cover') as typeof import('../e2e/cover')).plantedFolder() : () => null;

/** The path of the folder, or null when she chooses none. */
export async function pickOutputsFolder(last: string | null): Promise<string | null> {
  const given = planted();
  if (given !== null) return given;
  try {
    return pathOfUri((await Directory.pickDirectoryAsync(last === null ? undefined : fileUri(last))).uri);
  } catch {
    return null;
  }
}

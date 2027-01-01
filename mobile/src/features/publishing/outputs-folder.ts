// Where the HTML and the PDF go. Those of a text go to a folder she chooses in Files, which the app may write in while it runs (a
// build made for screenshots takes a folder of the app's documents instead). Those of the whole work go to a folder named as the
// tree in the app's own, which Files shows as «Vivarium» (MovilLibre «Guardado»).
import { pathOfUri } from '../../platform/file-names';
import { fileUri } from '../../platform/file-names';

const planted: () => string | null =
  process.env.EXPO_PUBLIC_E2E === '1' ? () => (require('../../e2e/cover') as typeof import('../../e2e/cover')).plantedFolder() : () => null;

/** The path of the folder, or null when she chooses none. */
export async function pickOutputsFolder(last: string | null): Promise<string | null> {
  const given = planted();
  if (given !== null) return given;
  // Asked for when she picks, so that the screens that only may publish do not load the native module.
  const { Directory } = require('expo-file-system') as typeof import('expo-file-system');
  try {
    return pathOfUri((await Directory.pickDirectoryAsync(last === null ? undefined : fileUri(last))).uri);
  } catch {
    return null;
  }
}

/** Folders of the app's documents that are not for what she saves. */
const OURS = ['Espacio de autoría', 'device'];

/** The name of the folder of a tree: its title as a plain folder name, never one of the app's own. */
export function treeFolderName(title: string): string {
  const plain = title.replace(/[/\\:]/g, '-').replace(/^[.\s]+/, '').trim() || 'Vivarium';
  return OURS.includes(plain) ? `${plain} (HTML y PDF)` : plain;
}

/** The path of that folder, made when it is not there, or null when it cannot be made. */
export function treeFolder(title: string): string | null {
  // Asked for when she saves, so that the screens that only may publish do not load the native module.
  const { Directory, Paths } = require('expo-file-system') as typeof import('expo-file-system');
  try {
    const folder = new Directory(Paths.document, treeFolderName(title));
    folder.create({ idempotent: true, intermediates: true });
    return pathOfUri(folder.uri);
  } catch {
    return null;
  }
}

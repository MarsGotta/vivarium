// The folder the screenshots «pick». This module is reached only through `process.env.EXPO_PUBLIC_E2E === '1'` in `platform/pick-folder.ts`,
// so a normal build neither contains it nor looks for the folder. Whoever takes the screenshots puts an invented folder (the repo's
// `fixtures/legacy-tidewater-space/tidewater`) under `e2e-pick/` in the app's documents, outside the author space; it stands for one
// picked in iCloud Drive.
import { Directory, Paths } from 'expo-file-system';

import { pathOfUri } from '../platform/file-names';
import { bringIn } from '../copy/bring-in-copy';

export function pickedForScreenshots(): { path: string; shownAs: string } | null {
  const holder = new Directory(Paths.document, 'e2e-pick');
  if (!holder.exists) return null;
  const folder = holder.list().find((entry) => entry instanceof Directory);
  if (!folder) return null;
  return { path: pathOfUri(folder.uri), shownAs: `${bringIn.iCloud} › ${folder.name}` };
}

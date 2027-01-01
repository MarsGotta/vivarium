// The header image in a screenshot launch, where nothing can be tapped: `?cover=` on the writing route names the steps, taken one
// after another, and a picture left in the app's documents stands for what a picker would give. Reached only through
// `process.env.EXPO_PUBLIC_E2E === '1'`.
import { Directory, File, Paths } from 'expo-file-system';
import { useEffect, useRef } from 'react';

import { pathOfUri } from '../platform/file-names';
import type { Picked } from '../features/writing/cover-sources';
import type { CoverController } from '../features/writing/use-cover';

/** How long a step is given to be seen and saved before the next. */
const BETWEEN_MS = 2500;

let planted: string | null = null;

export function plantedPicture(): Picked | null {
  const name = planted;
  planted = null;
  return name ? { kind: 'picked', path: pathOfUri(new File(Paths.document, name).uri), name } : null;
}

let folderName: string | null = null;

/** The folder of the app's documents that stands for the one she would choose in Files. */
export function plantedFolder(): string | null {
  if (folderName === null) return null;
  const folder = new Directory(Paths.document, folderName);
  folder.create({ idempotent: true, intermediates: true });
  return pathOfUri(folder.uri);
}

/** What the screen itself does in a step: its «⋯», what «⋯» offers for the image, and the button of the HTML and PDF. */
export interface ScreenSteps {
  readonly menu: () => void;
  readonly add: () => void;
  readonly save: () => void;
}

function take(step: string, cover: CoverController, screen: ScreenSteps): void {
  const [name, value] = step.split(':');
  const spot = { x: 16, y: 100, width: 0, height: 0 };
  if (name === 'put') {
    planted = value ?? null;
    void cover.choose('files');
  } else if (name === 'photos') void cover.choose('photos');
  else if (name === 'sources') cover.show('sources', spot);
  else if (name === 'pick') cover.close(() => void cover.choose('photos'));
  else if (name === 'menu') screen.menu();
  else if (name === 'add') screen.add();
  else if (name === 'save') screen.save();
  else if (name === 'remove') void cover.remove();
  else if (name === 'keep') void cover.keep();
  else if (name === 'folder') folderName = value ?? null;
}

export function useCoverLaunch(script: string | undefined, cover: CoverController, ready: boolean, screen: ScreenSteps): void {
  const held = useRef({ cover, screen });
  useEffect(() => {
    held.current = { cover, screen };
  });
  const taken = useRef(false);
  useEffect(() => {
    if (!script || !ready || taken.current) return;
    taken.current = true;
    script.split(',').forEach((step, index) => setTimeout(() => take(step, held.current.cover, held.current.screen), 1500 + index * BETWEEN_MS));
  }, [script, ready]);
}

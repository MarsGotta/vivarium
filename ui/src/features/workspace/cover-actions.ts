import { es } from '../../copy/es';
import { choosePicture, refusalLine, sayQuietly } from '../../editor/media-files';
import type { WorkStore } from '../../state/work.store';

/** Puts the picture above the open part's text, or says calmly why it cannot. */
export async function applyCover(store: WorkStore, file: File): Promise<void> {
  const refused = await store.setCover(file);
  if (refused === 'nothing') sayQuietly(es.media.coverNotSaved);
  else if (refused) sayQuietly(refusalLine(refused));
}

/** The system's picker for the header image of the open part: the one picture chosen goes above its text. */
export function chooseCover(store: WorkStore): void {
  choosePicture((file) => void applyCover(store, file));
}

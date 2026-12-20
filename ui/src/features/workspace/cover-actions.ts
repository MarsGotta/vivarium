import { es } from '../../copy/es';
import { choosePicture, refusalLine, sayQuietly } from '../../editor/media-files';
import type { BranchView } from '../../engine/bindings';
import type { WorkStore } from '../../state/work.store';

/** Whether a branch carries a header image: a part of the novel, or a chapter or episode (a branch that holds other branches). */
export function carriesCover(view: Pick<BranchView, 'publishable'> & { readonly level: Pick<BranchView['level'], 'children'> } | null | undefined): boolean {
  return view !== null && view !== undefined && (view.publishable || view.level.children.length > 0);
}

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

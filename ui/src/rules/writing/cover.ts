// Plain TypeScript, no framework: which branches carry a header image, and why one could not be put.
import type { BranchView } from '../../engine/bindings';

/** Whether a branch carries a header image: a part of the novel, or a chapter or episode (a branch that holds other branches). */
export function carriesCover(view: Pick<BranchView, 'publishable'> & { readonly level: Pick<BranchView['level'], 'children'> } | null | undefined): boolean {
  return view !== null && view !== undefined && (view.publishable || view.level.children.length > 0);
}

/** Why a header image was not put: the file is no picture it takes, it weighs too much, or the write did not happen. */
export type CoverRefusal = 'notImage' | 'tooBig' | 'save';

export function coverRefusal(code: string | null): CoverRefusal {
  if (code === 'mediaUnsupported' || code === 'mediaHeic') return 'notImage';
  return code === 'mediaTooBig' ? 'tooBig' : 'save';
}

// What the page decides about a root's pictures, sounds and films before the engine does: what a file is, where a
// file lands in the gallery when it is dragged, and how a root's media link is addressed.
import type { RootMediaKind } from '../../engine/bindings';

const IMAGES = ['png', 'jpg', 'jpeg', 'gif', 'webp', 'avif', 'svg'];
const AUDIO = ['m4a', 'mp3', 'wav', 'aac', 'ogg'];
const VIDEO = ['mp4', 'm4v', 'mov', 'webm'];

/** What a file is by its extension, or null when Vivarium does not show it. The engine says the last word. */
export function kindOfName(name: string): RootMediaKind | null {
  const dot = name.lastIndexOf('.');
  const extension = dot > 0 ? name.slice(dot + 1).toLowerCase() : '';
  if (IMAGES.includes(extension)) return 'image';
  if (AUDIO.includes(extension)) return 'audio';
  return VIDEO.includes(extension) ? 'video' : null;
}

/** The name of a file in a link, as the author reads it: the part after the last slash, without the folder. */
export function fileName(link: string): string {
  return link.slice(link.lastIndexOf('/') + 1);
}

/** Where a tile dragged from `from` lands when it is dropped on the tile at `over`: `before` or `after` it. */
export function landing(from: number, over: number, after: boolean): number {
  if (from === over) return from;
  const slot = after ? over + 1 : over;
  return from < slot ? slot - 1 : slot;
}

/** The files of a drop or a pick that carry files at all, in the order they were chosen. */
export function filesOf(source: { readonly files: FileList | null } | null): File[] {
  return source?.files ? [...source.files] : [];
}

/** Whether a drag carries files from outside the window. */
export function dragsFiles(transfer: DataTransfer | null): boolean {
  return Boolean(transfer && [...transfer.types].includes('Files'));
}

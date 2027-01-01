// The recordings not yet in a work: in the phone's own folder, out of the space, one file for each, named after its work. A file
// goes only once it is in the work or she discards it.
import { pathOfUri } from '../../platform/file-names';

export interface Kept {
  /** Where its sound is, and where it is packed for the work. */
  readonly sound: string;
  readonly packed: string;
}

// Loaded when it is asked for: Ramas holds the way here, and draws without it.
const files = () => require('expo-file-system') as typeof import('expo-file-system');
const device = () => require('../../platform/device-folder') as typeof import('../../platform/device-folder');
const folder = () => new (files().Directory)(device().deviceFolder(), 'recordings');
const prefix = (work: string) => `${encodeURIComponent(work)}--`;
const keptAt = (sound: string): Kept => ({ sound, packed: sound.replace(/\.caf$/, '.m4a') });

/** A file of its own for a new recording: one kept from before is never written over. */
export function newRecording(work: string, now: number): Kept {
  folder().create({ intermediates: true, idempotent: true });
  return keptAt(pathOfUri(new (files().File)(folder(), `${prefix(work)}${now}.caf`).uri));
}

export function keptRecordings(work: string): Kept[] {
  if (!folder().exists) return [];
  const mine = folder().list().filter((entry) => entry.name.startsWith(prefix(work)) && entry.name.endsWith('.caf'));
  return mine.map((entry) => keptAt(pathOfUri(entry.uri)));
}

export function dropRecording(kept: Kept): void {
  for (const path of [kept.packed, kept.sound]) {
    const file = new (files().File)(`file://${path.split('/').map(encodeURIComponent).join('/')}`);
    if (file.exists) file.delete();
  }
}

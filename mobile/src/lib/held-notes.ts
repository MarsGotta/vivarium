// The notes she has written in that are not in their files yet, kept on the device beside the space and never in it, so that
// closing the app loses nothing of them and none of it travels. Each says which space it was written in: it is written in no other.
import { File } from 'expo-file-system';
import type { OpenNote } from '@ui/state/note-writing';

import { deviceFolder } from './device-folder';
import { gaveUp } from './record';

/** A note held for the space it was written in: the Mac's id of it, none while the device holds no Mac's space. */
export type HeldNote = OpenNote & { readonly space: string | null };

const file = (): File => new File(deviceFolder(), 'held-notes.json');

export function readHeldNotes(): HeldNote[] {
  try {
    const held = file();
    return held.exists ? (JSON.parse(held.textSync()) as HeldNote[]) : [];
  } catch {
    return [];
  }
}

export function writeHeldNotes(notes: readonly HeldNote[]): void {
  try {
    const held = file();
    if (!held.exists) {
      if (notes.length === 0) return;
      held.create({ intermediates: true });
    }
    held.write(JSON.stringify(notes));
  } catch {
    // The note is still in the app's memory and is tried again; only closing the app now could lose it.
    gaveUp('held-note-write');
  }
}

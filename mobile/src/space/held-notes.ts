// The notes she has written in that are not in their files yet, held on the device (`held-file.ts`). Each says which space it was
// written in: it is written in no other. The other screens say which wait for her to choose (`features/writing/WaitingWords.tsx`).
import { useSyncExternalStore } from 'react';

import type { OpenNote } from '@ui/rules/notebook/note-writing';

import { HeldFile } from '../platform/held-file';

/** A note held for the space it was written in: the Mac's id of it, none while the device holds no Mac's space. */
export type HeldNote = OpenNote & { readonly space: string | null };

const file = new HeldFile<HeldNote>('held-notes');

export const useHeldNotes = (): readonly HeldNote[] => useSyncExternalStore(file.subscribe, file.shown);

export const readHeldNotes = (): HeldNote[] => file.read();

export const writeHeldNotes = (notes: readonly HeldNote[]): boolean => file.write(notes);

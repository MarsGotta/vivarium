// What she wrote in a text of her voice and its file does not have yet, held on the device (`held-file.ts`). Each says which space it
// was written in and which field it is. The other screens say that it waits (`features/writing/WaitingWords.tsx`).
import { useSyncExternalStore } from 'react';

import { isOf } from '../platform/held';
import { HeldFile } from '../platform/held-file';

export interface HeldField {
  readonly space: string | null;
  readonly field: string;
  readonly text: string;
  /** What the file said under her words; null once she was told that it says something else. */
  readonly over: string | null;
}

export type FieldPlace = Pick<HeldField, 'space' | 'field'>;

const file = new HeldFile<HeldField>('held-voice');

const isAt = (one: HeldField, place: FieldPlace): boolean => isOf(one, place.space) && one.field === place.field;

export const useHeldFields = (): readonly HeldField[] => useSyncExternalStore(file.subscribe, file.shown);

export const heldField = (place: FieldPlace): HeldField | null => file.read().find((one) => isAt(one, place)) ?? null;

export const holdField = (field: HeldField): void => void file.write([...file.read().filter((one) => !isAt(one, field)), field]);

export function dropField(place: FieldPlace): void {
  if (heldField(place)) file.write(file.read().filter((one) => !isAt(one, place)));
}

export const fieldsOf = (space: string | null): readonly HeldField[] => file.read().filter((one) => isOf(one, space));

export const forgetFields = (space: string | null): void => void file.write(file.read().filter((one) => !isOf(one, space)));

// The free text of a root she has written and its file does not hold yet, held on the device (`held-file.ts`). Each says which space
// it was written in. The other screens say that it waits (`features/writing/WaitingWords.tsx`).
import { useSyncExternalStore } from 'react';

import type { Block, BlockEdit } from '../platform/blocks';
import { HeldTexts } from '../platform/held-file';

export interface HeldText {
  readonly space: string | null;
  readonly work: string;
  readonly root: string;
  /** The revision the blocks were read at, and the blocks of the file then: what the edits are numbered against. */
  readonly revision: string;
  readonly base: readonly Block[];
  /** The blocks as she has them, and what changed of the base. */
  readonly blocks: readonly Block[];
  readonly edits: readonly BlockEdit[];
}

export type TextPlace = Pick<HeldText, 'space' | 'work' | 'root'>;

const texts = new HeldTexts<HeldText, 'root'>('held-root-texts', 'root');

export const useHeldTexts = (): readonly HeldText[] => useSyncExternalStore(texts.subscribe, texts.shown);

export const heldText = (place: TextPlace): HeldText | null => texts.find(place);

export const holdText = (text: HeldText): boolean => texts.hold(text);

export const dropText = (place: TextPlace): void => void texts.drop(place);

/** The root of `from` is at `to` by now, and what waits for it goes with it. */
export const followText = (from: TextPlace, to: TextPlace): void => void texts.follow(from, to);

export const textsOf = (space: string | null): readonly HeldText[] => texts.of(space);

export const forgetTexts = (space: string | null): void => texts.forget(space);

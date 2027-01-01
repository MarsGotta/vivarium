// What she wrote in a part and its file does not have yet, held on the device (`held-file.ts`) with what the part was: enough to show
// it again when the file is gone. The other screens say that it waits (`features/writing/WaitingWords.tsx`).
import { useSyncExternalStore } from 'react';

import type { Part } from './part';
import { HeldTexts } from '../platform/held-file';

export interface HeldWords {
  readonly space: string | null;
  readonly work: string;
  readonly part: string;
  /** The part as she has it: the blocks are hers, over the revision they were written on. */
  readonly as: Part;
  /** Whether a version has them. */
  readonly kept: boolean;
}

export type WordsPlace = Pick<HeldWords, 'space' | 'work' | 'part'>;

const texts = new HeldTexts<HeldWords, 'part'>('held-parts', 'part');

export const useHeldWords = (): readonly HeldWords[] => useSyncExternalStore(texts.subscribe, texts.shown);

export const heldWords = (place: WordsPlace): HeldWords | null => texts.find(place);

/** Whether they are on the device. */
export const holdWords = (words: HeldWords): boolean => texts.hold(words);

/** The part of `from` is at `to` by now, and one that was there may be at `from`: what waits for each goes with it. */
export const moveWords = (from: WordsPlace, to: WordsPlace): void => texts.swap(from, to);

/** The part of `from` is at `to` by now, and what waits for it goes with it. */
export const followWords = (from: WordsPlace, to: WordsPlace): void => void texts.follow(from, to);

export const dropWords = (place: WordsPlace): void => void texts.drop(place);

export const wordsOf = (space: string | null): readonly HeldWords[] => texts.of(space);

export const forgetWords = (space: string | null): void => texts.forget(space);

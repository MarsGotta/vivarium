// The free text of a root she has written and its file does not hold yet, kept on the device beside the space and never in it,
// as the notes are (`held-notes.ts`), so that closing the app loses nothing. Each says which space it was written in.
import { File } from 'expo-file-system';

import type { Block, BlockEdit } from '../model/blocks';
import { deviceFolder } from './device-folder';
import { gaveUp } from './record';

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

const file = (): File => new File(deviceFolder(), 'held-root-texts.json');

const same = (one: TextPlace, other: TextPlace): boolean => one.space === other.space && one.work === other.work && one.root === other.root;

function all(): HeldText[] {
  try {
    const held = file();
    return held.exists ? (JSON.parse(held.textSync()) as HeldText[]) : [];
  } catch {
    return [];
  }
}

function write(texts: readonly HeldText[]): void {
  try {
    const held = file();
    if (!held.exists) {
      if (texts.length === 0) return;
      held.create({ intermediates: true });
    }
    held.write(JSON.stringify(texts));
  } catch {
    // Her words are still on the screen and are tried again; only closing the app now could lose them.
    gaveUp('held-text-write');
  }
}

export const heldText = (place: TextPlace): HeldText | null => all().find((one) => same(one, place)) ?? null;

export function holdText(text: HeldText): void {
  write([...all().filter((one) => !same(one, text)), text]);
}

export function dropText(place: TextPlace): void {
  const texts = all();
  if (texts.some((one) => same(one, place))) write(texts.filter((one) => !same(one, place)));
}

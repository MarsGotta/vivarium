// A part as the device holds it: opened to be written in, and kept here when its file does not have her words yet.
import type { Preparation, RootCatalogue } from '@engine/bindings';

import type { Block } from '../platform/blocks';

export type PartStatus = 'draft' | 'approved' | 'scheduled' | 'published' | 'none';

/** A part opened to be written in, as the bridge returns it (`PartView`), with its JSON read. */
export interface Part {
  readonly id: string;
  readonly label: string;
  /** How a sentence names it: its type's noun, its number and its title. */
  readonly reference: string;
  /** The gender of its type's noun. */
  readonly gender: 'masculine' | 'feminine';
  /** The branch it sits in as a line names it («8 · Nora»), for the way back. */
  readonly parent: string | null;
  readonly status: PartStatus;
  readonly locked: boolean;
  /** Changed after it was approved: a draft again until she says. */
  readonly reopened: boolean;
  /** Who tells it, as the work's data says: her own choice or the one of the branch it sits in. Null when nobody is named. */
  readonly narrator: string | null;
  /** The day it came out, as `YYYY-MM-DD`, when its file holds one. */
  readonly publishedOn: string | null;
  readonly blocks: Block[];
  /** Its blocks were read as verse: a line break is a line of the poem. */
  readonly verse: boolean;
  readonly words: number;
  readonly readingMinutes: number;
  /** A token for the bytes read: the next save is made over it. */
  readonly revision: string;
  readonly modifiedAt: number;
  readonly preparation: Preparation | null;
  readonly catalogue: RootCatalogue | null;
}

/** The state of the text on screen: saved, or waiting to be (the desktop's two). */
export type SaveState = 'saved' | 'unsaved';

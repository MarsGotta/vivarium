// «Insertar» (P20) on the phone: the desktop's own menu (`ui/src/rules/writing/insert.ts`), with the same groups and words, without the
// blocks this app has nothing to insert with. A file needs a picker and a date or a saved link a field of the desktop's; a chart,
// a figure, a form and a view are filled in where they are drawn, and here they are only read, if drawn at all.
import { DOCUMENT, insertMenu, type InsertId, type InsertMenu } from '@ui/rules/writing/insert';
import type { TypeInfo } from '@engine/bindings';

/** The blocks the phone cannot put in. */
export const PHONE_WITHOUT: readonly InsertId[] = ['image', 'gallery', 'video', 'audio', 'file', 'link', 'date', 'view', 'bars', 'hbars', 'lines', 'ring', 'figure', 'diagram', 'form'];

/** The blocks the screen does itself; the page puts in all the others. */
export const SCREEN_BLOCKS = ['mention', 'root', 'part', 'comment', 'draft', 'ask', 'dictate'] as const;
export type ScreenBlock = (typeof SCREEN_BLOCKS)[number];
export const isScreenBlock = (id: InsertId): id is ScreenBlock => (SCREEN_BLOCKS as readonly InsertId[]).includes(id);

export interface PhoneInsert {
  /** The kit's title for the first group. */
  readonly group: string | null;
  /** What the kit calls what is written. */
  readonly leaf: Pick<TypeInfo, 'noun' | 'gender'> | null;
  /** Whether the part holds scenes: then its break is the scene's, and there is no other separator. */
  readonly scenes: boolean;
  /** Whether a draft can be asked for. */
  readonly draft: boolean;
  readonly connected: boolean;
  /** A note of the notebook: it is no part, and there is no text to link, mention or comment from. */
  readonly note?: boolean;
}

const NOT_IN_A_NOTE: readonly InsertId[] = ['scene', 'mention', 'part', 'comment', 'draft', 'ask'];

export function phoneMenu(query: string, at: PhoneInsert): InsertMenu {
  const out: readonly InsertId[] = at.note ? NOT_IN_A_NOTE : [at.scenes ? 'rule' : 'scene', ...(at.draft || !at.connected ? [] : (['draft'] as const))];
  const without = new Set<InsertId>([...PHONE_WITHOUT, ...out]);
  const menu = insertMenu(query, { ...DOCUMENT, part: !at.note, group: at.group, leaf: at.leaf, without, connected: at.connected });
  return menu ?? { sections: [], none: null, needsAi: null };
}

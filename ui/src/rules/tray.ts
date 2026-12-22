import { es, fill } from '../copy/es';
import type { Conversation, TrayItem } from '../engine/bindings';
import { dayOf as localDay } from './calendar';

/** «una», «dos»… for a small count; a bigger one is written in digits. */
export function countWord(count: number): string {
  return es.trayWords[count] ?? String(count);
}

/** «Tienes dos cosas por revisar cuando quieras.»: the number is only ever in the sentence. */
export function offerText(count: number): string {
  return count === 1 ? es.trayOffer.one : fill(es.trayOffer.many, { count: countWord(count) });
}

/** The same sentence in the memory panel's entry. */
export function entryText(count: number): string {
  return count === 1 ? es.tray.entryOne : fill(es.tray.entryMany, { count: countWord(count) });
}

/** What kind of entry the proposal is about, for the chip: a document, a memory, a skill or a rule of her preferences. */
export function chipOf(item: TrayItem): 'identity' | 'author' | 'work' | 'memory' | 'skill' | 'preference' {
  if (item.target === 'identity' || item.target === 'author' || item.target === 'work') return item.target;
  return item.kind;
}

/** The entry's name: the document's own, a rule's, or the title the engine gave the memory or the skill. */
export function titleOf(item: TrayItem): string {
  const kind = chipOf(item);
  return kind === 'identity' || kind === 'author' || kind === 'work' || kind === 'preference' ? es.tray.titles[kind] : item.title;
}

/** A change to a memory or a skill that is there, which the tray draws line by line beside its new text. */
export function drawnLineByLine(item: TrayItem): boolean {
  return item.operation === 'update' && item.current !== null && (item.kind === 'memory' || item.kind === 'skill');
}

/** «12 dic» from the moment a proposal was made: her day, also when the moment is written in UTC. */
export function dayOf(created: string): string {
  const [, month, day] = /^\d{4}-(\d{2})-(\d{2})/.exec(created.endsWith('Z') ? localDay(new Date(created)) : created) ?? [];
  const name = es.tray.months[Number(month) - 1];
  return name && day ? `${Number(day)} ${name}` : '';
}

/** «De la conversación del 12 dic · turno 14»: the turn is told when the conversation is still on the screen. */
export function sourceText(item: TrayItem, conversations: readonly Conversation[]): string {
  const [, id, turn] = /\/([^/]+)\.json#(.+)$/.exec(item.source) ?? [];
  const day = dayOf(item.created);
  if (item.kind === 'preference') return day ? fill(es.tray.sourcePreference, { day }) : es.tray.sourceUnknown;
  if (!id || !day) return es.tray.sourceUnknown;
  const number = conversations.find((one) => one.id === id)?.turns.findIndex((one) => one.id === turn) ?? -1;
  return number < 0 ? fill(es.tray.sourceDay, { day }) : fill(es.tray.source, { day, turn: String(number + 1) });
}

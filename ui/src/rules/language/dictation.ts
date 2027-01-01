// Plain TypeScript, no framework: how a dictation is worded and joined to the text around it.
import { es, fill } from '../../copy/es';
import type { DictationModel } from '../../engine/bindings';

/** A size as the cards word it: megabytes, as the design draws them. */
export function megabytes(bytes: number): string {
  return String(Math.max(1, Math.round(bytes / 1_000_000)));
}

/** "671 MB". */
export function sizeOf(bytes: number): string {
  return `${megabytes(bytes)} MB`;
}

/** "380 de 610 MB": what has arrived of the whole. */
export function progressOf(received: number, total: number): string {
  return fill(es.dictation.progress, { received: megabytes(received), total: sizeOf(total) });
}

/** What has arrived, from 0 to 100. */
export function percentOf(received: number, total: number): number {
  return total > 0 ? Math.min(100, Math.floor((received / total) * 100)) : 0;
}

/** The size of the whole model, in whatever state it is. */
export function totalOf(model: DictationModel): number {
  return model.total;
}

/** The dictated text as it joins what precedes the caret: a space unless something already separates them. */
export function joinDictation(before: string, text: string): string {
  const spoken = text.trim();
  if (!spoken) return '';
  return before === '' || /[\s(«“¿¡—-]$/u.test(before) ? spoken : ` ${spoken}`;
}

/** The shortcut dictation has until the author changes it. The engine keeps the same text. */
export const DEFAULT_SHORTCUT = 'Alt+Space';

/** How long a dictation has been listening, as `0:07`. */
export function elapsed(milliseconds: number): string {
  const seconds = Math.max(0, Math.floor(milliseconds / 1000));
  return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, '0')}`;
}

/** The height in pixels of each level bar, from the last levels heard (0 to 1). */
export function barHeights(levels: readonly number[]): number[] {
  return levels.map((level) => Math.round(4 + Math.min(1, Math.max(0, level)) * 14));
}

type KeyEvent = Pick<KeyboardEvent, 'code' | 'ctrlKey' | 'altKey' | 'shiftKey' | 'metaKey'>;

const MODIFIER_KEYS = new Set(['ControlLeft', 'ControlRight', 'AltLeft', 'AltRight', 'ShiftLeft', 'ShiftRight', 'MetaLeft', 'MetaRight']);
const SYMBOLS: Record<string, string> = { Ctrl: '⌃', Alt: '⌥', Shift: '⇧', Meta: '⌘' };
const KEY_NAMES: Record<string, string> = {
  Space: 'Espacio', Enter: 'Intro', Escape: 'Esc', Tab: 'Tab', Backspace: '⌫', Backquote: '`', Minus: '-',
  Equal: '=', Comma: ',', Period: '.', Slash: '/', ArrowUp: '↑', ArrowDown: '↓', ArrowLeft: '←', ArrowRight: '→',
};

/** The keys of a shortcut as the app shows them: `['⌥', 'Espacio']`. */
export function shortcutKeys(shortcut: string): string[] {
  return shortcut.split('+').map((part) => SYMBOLS[part] ?? KEY_NAMES[part] ?? part.replace(/^(Key|Digit)/, ''));
}

/** The shortcut on one line, as the status bar and the notice show it: `⌥ Espacio`. */
export function shortcutLabel(shortcut: string): string {
  return shortcutKeys(shortcut).join(' ');
}

/** The shortcut an event spells, with modifiers in the order the engine keeps them: `Ctrl+Alt+Shift+Meta+Key`. */
export function shortcutOf(event: KeyEvent): string | null {
  if (!event.code || MODIFIER_KEYS.has(event.code)) return null;
  const modifiers = [event.ctrlKey && 'Ctrl', event.altKey && 'Alt', event.shiftKey && 'Shift', event.metaKey && 'Meta'];
  return [...modifiers.filter((name): name is string => typeof name === 'string'), event.code].join('+');
}

/** Whether the keys pressed are exactly the shortcut. */
export function matchesShortcut(event: KeyEvent, shortcut: string): boolean {
  return shortcutOf(event) === shortcut;
}

// What macOS keeps for itself.
const SYSTEM = new Set([
  'Meta+Space', 'Ctrl+Space', 'Ctrl+Meta+Space', 'Meta+Tab', 'Ctrl+Alt+Meta+Space', 'Alt+Meta+Escape',
  'Ctrl+ArrowLeft', 'Ctrl+ArrowRight', 'Ctrl+ArrowUp', 'Ctrl+ArrowDown', 'Ctrl+Meta+KeyQ', 'Ctrl+Meta+KeyF',
]);
// What the app's own keys already use: moving a branch, and what the text field does with the arrows.
const APP = new Set(['Alt+ArrowUp', 'Alt+ArrowDown', 'Alt+ArrowLeft', 'Alt+ArrowRight', 'Alt+Enter', 'Alt+Backspace', 'Alt+Tab']);

/** Why a shortcut cannot be dictation's. */
export type ShortcutProblem = 'needsModifier' | 'app' | 'system';

/** Whether `shortcut` may be dictation's: a modifier besides ⇧, nothing macOS keeps, nothing the app uses. ⌘ with a key is a menu command. */
export function problemOfShortcut(shortcut: string): ShortcutProblem | null {
  const modifiers = shortcut.split('+').slice(0, -1);
  if (!modifiers.some((part) => part !== 'Shift')) return 'needsModifier';
  if (SYSTEM.has(shortcut)) return 'system';
  if (APP.has(shortcut) || modifiers.includes('Meta')) return 'app';
  return null;
}

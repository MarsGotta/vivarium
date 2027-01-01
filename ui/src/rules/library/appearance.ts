// Plain TypeScript, no framework: the appearance of the window root. Dark is three marks on <html>.
import type { Appearance } from '../../engine/bindings';

const DARK_MARKS: Readonly<Record<string, string>> = {
  'data-ki-theme': 'vivarium',
  'data-ki-color-scheme': 'dark',
};
const DARK_CLASS = 'vv-dark';

export function applyAppearance(root: HTMLElement, dark: boolean): void {
  root.classList.toggle(DARK_CLASS, dark);
  for (const [name, value] of Object.entries(DARK_MARKS)) {
    if (dark) root.setAttribute(name, value);
    else root.removeAttribute(name);
  }
}

/** Whether an appearance shows the dark side: the one chosen, or the system's while it is followed. */
export function isDark(choice: Appearance, systemIsDark: boolean): boolean {
  return choice === 'dark' || (choice === 'system' && systemIsDark);
}

/** What the window shows: a choice is applied at once, and the system's is followed as it changes. */
export interface AppearanceControl {
  choose(choice: Appearance): void;
  stop(): void;
}

/** Applies `system` now, follows the query while it is chosen, and applies every later choice at once. */
export function watchAppearance(root: HTMLElement, query: MediaQueryList): AppearanceControl {
  let choice: Appearance = 'system';
  const apply = (): void => applyAppearance(root, isDark(choice, query.matches));
  query.addEventListener('change', apply);
  apply();
  return {
    choose(next: Appearance): void {
      choice = next;
      apply();
    },
    stop(): void {
      query.removeEventListener('change', apply);
    },
  };
}

let windowControl: AppearanceControl | null = null;

/** The one control of this window's root, for every screen and for the Settings window. */
export function windowAppearance(): AppearanceControl {
  windowControl ??= watchAppearance(document.documentElement, window.matchMedia('(prefers-color-scheme: dark)'));
  return windowControl;
}

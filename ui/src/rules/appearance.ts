// Plain TypeScript, no framework: the appearance follows the system, live. Dark is three marks on <html>.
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

/** Applies the system's appearance now and each time it changes. Returns how to stop following it. */
export function followSystemAppearance(root: HTMLElement, query: MediaQueryList): () => void {
  const apply = (): void => applyAppearance(root, query.matches);
  apply();
  query.addEventListener('change', apply);
  return () => query.removeEventListener('change', apply);
}

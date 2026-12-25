// Vivarium's own tokens (`--vv-*`) for the screens, light and dark, read from the same file the Kimen theme derives from.
import { useColorScheme } from 'react-native';

import tokenFile from './vivarium-tokens.json';

export type Scheme = 'light' | 'dark';

type Tokens = Readonly<Record<string, string>>;

const FILES: Readonly<Record<Scheme, Tokens>> = { light: tokenFile.light, dark: tokenFile.dark };

function pick(scheme: Scheme) {
  const t = FILES[scheme];
  const get = (name: string): string => {
    const value = t[`--vv-${name}`];
    if (value === undefined) throw new Error(`missing token --vv-${name}`);
    return value;
  };
  return {
    scheme,
    window: get('window'),
    paper: get('paper'),
    raised: get('raised'),
    sunk: get('sunk'),
    panel: get('panel'),
    line: get('line'),
    line2: get('line-2'),
    ink: get('ink'),
    ink2: get('ink-2'),
    ink3: get('ink-3'),
    ink4: get('ink-4'),
    onAccent: get('on-accent'),
    moss: get('moss'),
    moss3: get('moss-3'),
    moss4: get('moss-4'),
    inkSoft: get('ink-soft'),
    scrimRgb: get('scrim-rgb'),
    mossInk: get('moss-ink'),
    mossTint: get('moss-tint'),
    mossWash: get('moss-wash'),
    mossRgb: get('moss-rgb'),
    mossLine: get('moss-line'),
    moss2: get('moss-2'),
    leaf: get('leaf'),
    paperRgb: get('paper-rgb'),
    shadowRgb: get('shadow-rgb'),
    warn: get('warn'),
    del: get('del'),
    delBg: get('del-bg'),
    add: get('add'),
    addBg: get('add-bg'),
    hilo: [get('hilo-1'), get('hilo-2'), get('hilo-3'), get('hilo-4')] as const,
    hiloBg: [get('hilo-1-bg'), get('hilo-2-bg'), get('hilo-3-bg'), get('hilo-4-bg')] as const,
  };
}

export type Palette = ReturnType<typeof pick>;

const cache = new Map<Scheme, Palette>();

/** The tokens of a scheme. */
export function paletteFor(scheme: Scheme): Palette {
  const known = cache.get(scheme);
  if (known) return known;
  const made = pick(scheme);
  cache.set(scheme, made);
  return made;
}

/** The scheme the system asks for; the app has no setting of its own yet. */
export function useScheme(): Scheme {
  return useColorScheme() === 'dark' ? 'dark' : 'light';
}

/** The tokens of the scheme in use. */
export function usePalette(): Palette {
  return paletteFor(useScheme());
}

/** `rgba(var(--vv-x-rgb), alpha)` as a colour string. */
export function withAlpha(rgb: string, alpha: number): string {
  return `rgba(${rgb}, ${alpha})`;
}

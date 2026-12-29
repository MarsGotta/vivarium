// Vivarium's native Kimen theme. Kimen's `onmars` reference theme is the base; every colour it holds is moved into
// Vivarium's palette, derived from the tokens of `design/canvas/vivarium.css` (read into `vivarium-tokens.json` by
// `pnpm tokens`), light and dark:
//   1. A token the CSS re-maps (`--ki-surface-s1`, `--ki-text-high-em`, `--ki-focus-ring-color`...) takes the CSS value.
//   2. Any other colour equal to a value the CSS re-maps follows that value everywhere it appears (component groups
//      hold resolved colours, not references).
//   3. The reference theme's orange brand family becomes the moss ramp of the same lightness, and its warm greys become
//      Vivarium's greys of the same lightness. Success, danger, warning and info colours are Kimen's own, as on the Mac.
// Fonts: the interface uses the system font, as the boards do (`-apple-system`), and prose uses Literata.
import type {
  NativeComponentTokens,
  NativeScheme,
  NativeTheme,
  NativeThemeOptions,
  NativeThemeSource,
  NativeTokenGroup,
} from '@kimen/react-native/theme';
import { selectNativeTheme as reference } from '@kimen/react-native/theme/onmars';

import { formatColor, hsl, isColor, luma, onRamp, parseColor, ramp, type Rgba, type Stop } from './color';
import tokenFile from './vivarium-tokens.json';

/** The identity Kimen uses to match a theme with its token groups: «consumer:<app>:<content>». */
export const VIVARIUM_THEME = 'consumer:vivarium:1';

type Css = Readonly<Record<string, string>>;
const css: Readonly<Record<NativeScheme, Css>> = { light: tokenFile.light, dark: tokenFile.dark };

/**
 * The Literata faces the app registers for prose, cut from the letter the Mac draws with (`scripts/literata.py`): 18 is the size of
 * what is read, and 30 that of the titles, whose strokes are finer. One name for each weight the boards use.
 */
export const PROSE_FONT = 'Literata18_400Regular';
export const PROSE_FONT_MEDIUM = 'Literata18_500Medium';
export const PROSE_FONT_TITLE = 'Literata30_500Medium';
export const PROSE_FONT_SEMIBOLD = 'Literata18_600SemiBold';
/** The italic faces: iOS draws no slanted Literata from the upright ones, so the boards' italics name their own face. */
export const PROSE_FONT_ITALIC = 'Literata18_400Regular_Italic';
export const PROSE_FONT_MEDIUM_ITALIC = 'Literata18_500Medium_Italic';

const FONTS: Readonly<Record<string, string>> = {
  'Instrument Sans': 'System',
  Newsreader: PROSE_FONT,
  'JetBrains Mono': 'Menlo',
};

interface Palette {
  /** Reference colour (normalised) to the Vivarium colour the CSS gives it. */
  readonly exact: ReadonlyMap<string, string>;
  readonly neutral: readonly Stop[];
  readonly brand: readonly Stop[];
}

const normal = (value: string): string | null => {
  const parsed = parseColor(value);
  return parsed ? formatColor(parsed) : null;
};

const chroma = ({ r, g, b }: Rgba) => Math.max(r, g, b) - Math.min(r, g, b);

type Family = 'brand' | 'neutral' | 'other';
function familyOf(color: Rgba): Family {
  const { h } = hsl(color);
  const spread = chroma(color);
  if (spread >= 12 && h >= 8 && h <= 26) return 'brand';
  if (spread < 4 || (spread < 20 && h >= 20 && h <= 75)) return 'neutral';
  return 'other';
}

const palettes = new Map<NativeScheme, Palette>();

function paletteOf(scheme: NativeScheme): Palette {
  const known = palettes.get(scheme);
  if (known) return known;
  const base = reference({ scheme }).tokens as unknown as Readonly<Record<string, unknown>>;
  const own = css[scheme];
  const exact = new Map<string, string>();
  const neutral: Stop[] = [
    { at: 0, to: { r: 0, g: 0, b: 0, a: 1 } },
    { at: 1, to: { r: 255, g: 255, b: 255, a: 1 } },
  ];
  // The surfaces and the text come first, so a value two tokens share follows the surface or the text.
  const names = Object.keys(own)
    .filter((name) => name.startsWith('--ki-'))
    .sort((a, b) => rank(a) - rank(b) || a.localeCompare(b));
  for (const name of names) {
    const from = base[name.slice(2)];
    const to = own[name];
    if (!isColor(from) || to === undefined || !isColor(to)) continue;
    const key = normal(from);
    if (key !== null && !exact.has(key)) exact.set(key, to);
    const source = parseColor(from);
    const target = parseColor(to);
    if (source && target && source.a === 1 && target.a === 1 && familyOf(source) === 'neutral' && familyOf(target) !== 'brand') {
      neutral.push({ at: luma(source), to: target });
    }
  }
  const brand: Stop[] = [];
  for (const [name, value] of Object.entries(own)) {
    const match = /^--ki-color-brand-(\d+)$/.exec(name);
    const color = match ? parseColor(value) : null;
    if (color) brand.push({ at: luma(color), to: color });
  }
  const built: Palette = { exact, neutral: ramp(neutral), brand: ramp(brand) };
  palettes.set(scheme, built);
  return built;
}

function rank(name: string): number {
  if (name.startsWith('--ki-surface-s')) return 0;
  if (name.startsWith('--ki-text-')) return 1;
  if (name.startsWith('--ki-outline-')) return 2;
  return 3;
}

/** Moves one colour of the reference theme into Vivarium's palette. */
export function toVivarium(value: string, scheme: NativeScheme): string {
  const parsed = parseColor(value);
  if (!parsed) return value;
  const palette = paletteOf(scheme);
  const key = formatColor(parsed);
  const direct = palette.exact.get(key);
  if (direct !== undefined) return direct;
  const family = familyOf(parsed);
  if (family === 'other') return value;
  const target = onRamp(family === 'brand' ? palette.brand : palette.neutral, luma(parsed));
  return formatColor({ ...target, a: parsed.a });
}

function convert(value: unknown, scheme: NativeScheme): unknown {
  if (typeof value === 'string') {
    if (isColor(value)) return toVivarium(value, scheme);
    return FONTS[value] ?? value;
  }
  if (Array.isArray(value)) return value.map((item) => convert(item, scheme));
  if (value !== null && typeof value === 'object') {
    return Object.fromEntries(Object.entries(value).map(([key, item]) => [key, convert(item, scheme)]));
  }
  return value;
}

function convertTokens<T extends object>(tokens: T, scheme: NativeScheme): T {
  const out: Record<string, unknown> = {};
  for (const [name, value] of Object.entries(tokens)) out[name] = convert(value, scheme);
  return out as T;
}

const themes = new Map<string, NativeTheme>();

/** The theme source for `KimenThemeProvider`: Kimen's reference theme in Vivarium's colours and fonts. */
export const selectVivariumTheme: NativeThemeSource = (options?: NativeThemeOptions): NativeTheme => {
  const key = JSON.stringify(options ?? {});
  const known = themes.get(key);
  if (known) return known;
  const made = build(options);
  themes.set(key, made);
  return made;
};

function build(options?: NativeThemeOptions): NativeTheme {
  const theme = reference(options);
  const tokens = convertTokens(theme.tokens, theme.scheme) as unknown as Record<string, unknown>;
  // Step 1: the tokens the CSS re-maps take its values.
  for (const [name, value] of Object.entries(css[theme.scheme])) {
    const key = name.slice(2);
    if (name.startsWith('--ki-') && key in tokens && isColor(value)) tokens[key] = value;
  }
  const themed = {
    ...theme,
    identity: VIVARIUM_THEME,
    tokens,
    typography: convert(theme.typography, theme.scheme),
  };
  return themed as unknown as NativeTheme;
}

/** A token group of the reference theme, in Vivarium's colours. Pass every group a screen uses to the provider. */
export function vivariumGroup(group: NativeTokenGroup): NativeTokenGroup {
  const cache = new Map<string, Partial<NativeComponentTokens>>();
  const converted = {
    ...group,
    identity: VIVARIUM_THEME,
    select: (options: NativeThemeOptions) => {
      const scheme = options.scheme ?? 'light';
      const key = `${scheme}/${options.density ?? 'default'}/${options.increasedContrast ? 1 : 0}/${options.reducedTransparency ? 1 : 0}`;
      const kept = cache.get(key);
      if (kept) return kept;
      const made = convertTokens(group.select(options), scheme);
      cache.set(key, made);
      return made;
    },
  };
  return converted as unknown as NativeTokenGroup;
}

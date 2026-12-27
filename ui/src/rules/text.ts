// Plain TypeScript, no framework: how the author's text looks is a few variables on the window root.
import type { Font, TextSettings, Width } from '../engine/bindings';

const FONTS: Readonly<Record<Font, string>> = {
  literata: 'var(--vv-font-prose)',
  georgia: 'Georgia, serif',
  sans: 'var(--vv-font-ui)',
};

/** The size a part's text is drawn at, in points: the 100 % of the zoom. */
const DRAWN = 18;

/** How far the author can enlarge what she reads and writes, in percent. */
export const ZOOM = { min: 80, max: 200, step: 10 } as const;

/** The zoom a size stands for, on one of the slider's steps. */
export function zoomOf(size: number): number {
  const steps = Math.round((size * 100) / DRAWN / ZOOM.step) * ZOOM.step;
  return Math.min(ZOOM.max, Math.max(ZOOM.min, steps));
}

/** The size of a part's text at a zoom, in whole points. */
export function sizeAt(zoom: number): number {
  return Math.round((zoom * DRAWN) / 100);
}

/**
 * The width of the column, as CSS: the medium one is the measure PropEscribir draws, 640 points, for every tab of the panel; on a
 * small window it fills the pane, which keeps its own side margins. It grows with the text, so that a line keeps its words.
 */
const MEASURES: Readonly<Record<Width, (points: (drawn: number) => string) => string>> = {
  narrow: (points) => `min(100%, clamp(${points(520)}, 55%, ${points(640)}))`,
  medium: (points) => `min(100%, ${points(640)})`,
  wide: (points) => `min(100%, clamp(${points(680)}, 85%, ${points(1040)}))`,
};

/**
 * The variables the text reads: its typeface, its size, the width of its column, and the scale that what is drawn at another size
 * (a root, a note, a title, the pages of the tree) grows by.
 */
export function textVariables({ font, width, size }: TextSettings): Readonly<Record<string, string>> {
  const scale = size / DRAWN;
  return {
    '--vv-text-font': FONTS[font],
    '--vv-text-scale': String(scale),
    '--vv-prose-size': `${size}px`,
    '--vv-text-measure': MEASURES[width]((drawn) => `${Math.round(drawn * scale)}px`),
  };
}

export function applyText(root: HTMLElement, text: TextSettings): void {
  for (const [name, value] of Object.entries(textVariables(text))) root.style.setProperty(name, value);
}

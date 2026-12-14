// Plain TypeScript, no framework: how the author's text looks is three variables on the window root.
import type { Font, TextSettings, Width } from '../engine/bindings';

const FONTS: Readonly<Record<Font, string>> = {
  literata: 'var(--vv-font-prose)',
  georgia: 'Georgia, serif',
  sans: 'var(--vv-font-ui)',
};

/**
 * The width of the column, as CSS: the medium one is the measure PropEscribir draws, 640 points, for every tab of the panel; on a
 * small window it fills the pane, which keeps its own side margins.
 */
const MEASURES: Readonly<Record<Width, string>> = {
  narrow: 'clamp(520px, 55%, 640px)',
  medium: 'min(100%, 640px)',
  wide: 'clamp(680px, 85%, 1040px)',
};

/** The variables the editor's text reads: its typeface, its size and the width of its column. */
export function textVariables({ font, width, size }: TextSettings): Readonly<Record<string, string>> {
  return {
    '--vv-text-font': FONTS[font],
    '--vv-prose-size': `${size}px`,
    '--vv-text-measure': MEASURES[width],
  };
}

export function applyText(root: HTMLElement, text: TextSettings): void {
  for (const [name, value] of Object.entries(textVariables(text))) root.style.setProperty(name, value);
}

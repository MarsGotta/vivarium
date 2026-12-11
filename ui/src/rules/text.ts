// Plain TypeScript, no framework: how the author's text looks is three variables on the window root.
import type { Font, TextSettings, Width } from '../engine/bindings';

const FONTS: Readonly<Record<Font, string>> = {
  literata: 'var(--vv-font-prose)',
  georgia: 'Georgia, serif',
  sans: 'var(--vv-font-ui)',
};

const MEASURES: Readonly<Record<Width, number>> = { narrow: 560, medium: 640, wide: 760 };

/** The variables the editor's text reads: its typeface, its size and the width of its column. */
export function textVariables({ font, width, size }: TextSettings): Readonly<Record<string, string>> {
  return {
    '--vv-text-font': FONTS[font],
    '--vv-prose-size': `${size}px`,
    '--vv-text-measure': `${MEASURES[width]}px`,
  };
}

export function applyText(root: HTMLElement, text: TextSettings): void {
  for (const [name, value] of Object.entries(textVariables(text))) root.style.setProperty(name, value);
}

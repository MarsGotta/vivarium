// The two versions of a passage in the phone's page: the desktop's boxes (`ui/src/editor/two-versions-marks.ts`) with the page's
// own buttons and icons, since it registers no Kimen element. What she presses goes back to the screen, which answers.
import type { VersionChoice, VersionScreen } from '../../ui/src/editor/two-versions-marks';

export type { VersionChoice };

export interface VersionWords {
  readonly pick: string;
  readonly both: string | null;
  readonly later: string;
}

/** The outlines of Lucide, as the app's own icons draw them. */
const PATHS: Readonly<Record<string, readonly string[]>> = {
  laptop: ['M18 5a2 2 0 0 1 2 2v8.526a2 2 0 0 0 .212.897l1.068 2.127a1 1 0 0 1-.9 1.45H3.62a1 1 0 0 1-.9-1.45l1.068-2.127A2 2 0 0 0 4 15.526V7a2 2 0 0 1 2-2z', 'M20.054 15.987H3.946'],
  smartphone: ['M7 2h10a2 2 0 0 1 2 2v16a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2z', 'M12 18h.01'],
  tablet: ['M6 2h12a2 2 0 0 1 2 2v16a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2z', 'M12 18h.01'],
};

function icon(name: string): SVGElement {
  const namespace = 'http://www.w3.org/2000/svg';
  const svg = document.createElementNS(namespace, 'svg');
  for (const [key, value] of Object.entries({ viewBox: '0 0 24 24', fill: 'none', stroke: 'currentColor', 'stroke-width': '2', 'stroke-linecap': 'round', 'stroke-linejoin': 'round', 'aria-hidden': 'true' })) svg.setAttribute(key, value);
  for (const d of PATHS[name] ?? []) {
    const path = document.createElementNS(namespace, 'path');
    path.setAttribute('d', d);
    svg.append(path);
  }
  return svg;
}

export function versionScreen(words: VersionWords, choose: (choice: VersionChoice) => void): VersionScreen {
  return {
    ...words,
    icon,
    choose,
    button: (label, quiet, press) => {
      const button = document.createElement('button');
      button.type = 'button';
      button.className = quiet ? 'vv-versions-quiet' : 'vv-versions-pick';
      button.textContent = label;
      button.addEventListener('click', press);
      return button;
    },
  };
}

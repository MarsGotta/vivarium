import { isMaterial } from '../../rules/material/material';

/**
 * A link to a thing of the material that is no longer there stays in the file as it was written, and reads as its words:
 * one rule for every place that draws a link, over the things the work does keep.
 */
export function showGoneLinks(kept: readonly string[]): void {
  const id = 'vv-gone-links';
  const style = document.getElementById(id) ?? document.head.appendChild(Object.assign(document.createElement('style'), { id }));
  const others = kept.filter(isMaterial).map((path) => `:not([href*="${CSS.escape(path)}"])`).join('');
  style.textContent = `a[href*="material/"]${others} { color: inherit !important; text-decoration: none !important; cursor: text !important; }`;
}

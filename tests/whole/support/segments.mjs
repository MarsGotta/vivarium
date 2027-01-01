// A way of a segmented control whose words are wider than the room it leaves them is cut in the middle of a letter, and nothing
// that reads the words can tell. Their boxes can.

/**
 * Runs in the app, on the segmented controls under `within`: how wide each way is, those whose words (with their icon and padding)
 * do not fit in it, and the controls whose ways stick out of them.
 */
export function segmentWords(within) {
  const controls = [...document.querySelectorAll(`${within} ki-segmented-control`)].filter((control) => control.checkVisibility());
  const width = (el) => el.getBoundingClientRect().width;
  const needed = (way) => {
    const css = getComputedStyle(way.shadowRoot.querySelector('button'));
    const icon = way.querySelector('ki-icon');
    return width(way.querySelector('span')) + parseFloat(css.paddingLeft) + parseFloat(css.paddingRight)
      + (icon ? width(icon) + (parseFloat(css.columnGap) || 0) : 0);
  };
  const ways = controls.flatMap((control) => [...control.querySelectorAll('ki-segment')]);
  const end = (el) => el.getBoundingClientRect().right;
  return {
    widths: ways.map((way) => Math.round(width(way))),
    cut: ways.filter((way) => needed(way) > width(way) + 0.5).map((way) => way.textContent.trim()),
    out: controls.filter((control) => end(control.querySelector('ki-segment:last-of-type')) > end(control) + 0.5).map((control) => control.getAttribute('aria-label')),
  };
}

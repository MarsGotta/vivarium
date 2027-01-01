// What follows the pointer while a row of the lateral is dragged: the slip of EstadosNavegador.

/**
 * The slip as it is drawn (`.vv-dragging` number `drawn` of the board), or as the app hands it to the system when the handle
 * `handle` is dragged: its words, its box, its look and each icon in it. The system's own picture of a drag cannot be read.
 */
export function slipShown({ drawn, handle }) {
  const read = (slip) => {
    const css = getComputedStyle(slip);
    const icons = [...slip.querySelectorAll('ki-icon, svg')].filter((icon) => getComputedStyle(icon.parentElement).display !== 'none' && !icon.closest('[hidden]'));
    return [
      slip.textContent.trim(),
      [slip.offsetWidth, slip.offsetHeight, css.paddingLeft, css.paddingRight, css.borderRadius, css.columnGap],
      [css.backgroundColor, css.boxShadow, css.transform, css.color, css.fontSize],
      icons.map((icon) => [getComputedStyle(icon).width, getComputedStyle(icon).height, getComputedStyle(icon).color]),
    ];
  };
  if (handle === undefined) return read(document.querySelectorAll('.vv-dragging')[drawn]);
  const grip = document.querySelector(handle);
  const dataTransfer = new DataTransfer();
  let seen = null;
  dataTransfer.setDragImage = (image) => {
    seen = read(image.querySelector('.vv-dragging') ?? image);
  };
  grip.dispatchEvent(new DragEvent('dragstart', { bubbles: true, cancelable: true, dataTransfer }));
  grip.dispatchEvent(new DragEvent('dragend', { bubbles: true, dataTransfer }));
  return seen;
}

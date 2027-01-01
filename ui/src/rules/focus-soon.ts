/** Frames a piece is given to draw what takes the keys: Kimen's draw their own button after they reach the page. */
const FRAMES = 30;

/** Puts the keys in what `find` gives, as soon as it is on the page and can take them. */
export function focusSoon(find: () => HTMLElement | null | undefined, frames = FRAMES): void {
  const target = find();
  target?.focus();
  if (frames > 0 && (!target || document.activeElement !== target)) requestAnimationFrame(() => focusSoon(find, frames - 1));
}

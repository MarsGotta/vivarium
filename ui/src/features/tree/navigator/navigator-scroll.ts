// The lateral while it scrolls (PropEstados, «El lateral al desplazar»): the headings that stay on top are marked
// `data-stuck` while rows pass under them, so they draw the board's soft shadow, and the lateral is marked
// `data-scrolled` while its list is not at its top, so a line separates the modes (and the search) from the list.

/** The headings of the lateral that stay on top while their rows scroll. */
const STICKY = '.vv-side-h, .vv-group-h, .vv-row.top, .root-nav > ki-input';
/** How long the list must be still before a half-hidden row is brought out. */
const RESTING_MS = 160;
/** Less of a row than this at the foot of the list is a sliver, not a row. */
const SLIVER = 8;

function mark(nav: HTMLElement, list: HTMLElement): void {
  const scrolled = list.scrollTop > 0;
  nav.toggleAttribute('data-scrolled', scrolled);
  const top = list.getBoundingClientRect().top;
  const stuck: HTMLElement[] = [];
  for (const head of list.querySelectorAll<HTMLElement>(STICKY)) {
    const line = top + (Number.parseFloat(getComputedStyle(head).top) || 0);
    const stays = scrolled && Math.abs(head.getBoundingClientRect().top - line) < 1;
    // Written plain on each pass: toggled on, the «last» of the pass before would stay.
    if (stays) {
      head.setAttribute('data-stuck', '');
      stuck.push(head);
    } else head.removeAttribute('data-stuck');
  }
  // The lowest of the stack says so: in dark only it draws an edge (app.css).
  stuck.sort((one, other) => other.getBoundingClientRect().top - one.getBoundingClientRect().top)[0]?.setAttribute('data-stuck', 'last');
}

/** The rows that scroll under the headings: none may rest half hidden under them. */
const ROWS = '.vv-row:not([data-stuck]), .root-row, .root-more, .vv-group-h:not([data-stuck]), .vv-side-h:not([data-stuck])';

/**
 * A row half under the headings comes out whole by moving the list up, unless that would push the row that stands whole at the foot
 * (the one just scrolled to) out of sight: then the list moves the other way, as far as it can, and the half row goes under the headings.
 */
function comeOutOfHeadings(list: HTMLElement, at: { line: number; foot: number; under: DOMRect; rows: readonly DOMRect[] }): void {
  const up = Math.ceil(at.line - at.under.top);
  const room = list.scrollHeight - list.clientHeight - list.scrollTop;
  const down = Math.ceil(at.under.bottom - at.line);
  const footRow = at.rows.some((box) => box.top < at.foot && box.bottom <= at.foot + 0.5 && box.bottom + up > at.foot + 0.5);
  // At the very end of the list neither way fits both rows: the one at the foot, the one asked for, stays whole.
  if (footRow) list.scrollTop += Math.min(down, room);
  else list.scrollTop -= up;
}

/**
 * Once the list rests, a row left half under the headings that stay on top comes out whole (PropEstados: «Ninguna fila se
 * corta bajo otra»), wherever the scrolling stopped, even at the very end of the list, where no row lines up by itself.
 */
function settle(list: HTMLElement): void {
  const stuck = [...list.querySelectorAll<HTMLElement>('[data-stuck]')];
  const line = stuck.length ? Math.max(...stuck.map((head) => head.getBoundingClientRect().bottom)) : -Infinity;
  const foot = list.getBoundingClientRect().bottom;
  const rows = [...list.querySelectorAll<HTMLElement>(ROWS)].map((row) => row.getBoundingClientRect());
  const under = rows.find((box) => box.top < line - 0.5 && box.bottom > line + 0.5);
  // A sliver of a row at the foot reads as a stray line (T10): the list rests a few points up so it goes out of sight.
  const sliver = rows.find((box) => box.top < foot && box.bottom > foot && foot - box.top < SLIVER);
  if (under) comeOutOfHeadings(list, { line, foot, under, rows });
  else if (sliver) list.scrollTop -= Math.ceil(foot - sliver.top);
  else if (stuck.length === 0) clearTopEdge(list, rows);
}

/**
 * A row cut by the list's own top edge, above the headings that are not stuck yet, is no row either (U12): it goes out of sight
 * when most of it is already hidden and there is room to scroll on, and comes out whole otherwise.
 */
function clearTopEdge(list: HTMLElement, rows: readonly DOMRect[]): void {
  const top = list.getBoundingClientRect().top;
  const cut = rows.find((box) => box.top < top - 0.5 && box.bottom > top + 0.5);
  if (!cut) return;
  const hidden = top - cut.top;
  const room = list.scrollHeight - list.clientHeight - list.scrollTop;
  const visible = cut.bottom - top;
  if (visible <= cut.height / 2 && visible <= room) list.scrollTop += Math.ceil(visible);
  else list.scrollTop -= Math.ceil(hidden);
}

/** Follows the scrolling lists inside `host`, once a frame, and settles them when they rest; returns how to stop. */
export function watchLateralScroll(host: HTMLElement): () => void {
  let frame = 0;
  let rest: ReturnType<typeof setTimeout> | undefined;
  const listen = (event: Event): void => {
    const list = event.target;
    const nav = host.querySelector<HTMLElement>('nav');
    if (!(list instanceof HTMLElement) || !nav) return;
    clearTimeout(rest);
    rest = setTimeout(() => settle(list), RESTING_MS);
    if (frame) return;
    frame = requestAnimationFrame(() => {
      frame = 0;
      mark(nav, list);
    });
  };
  host.addEventListener('scroll', listen, { capture: true, passive: true });
  return () => {
    cancelAnimationFrame(frame);
    clearTimeout(rest);
    host.removeEventListener('scroll', listen, { capture: true });
  };
}

/** A new mode starts at the top of its list: nothing is stuck and nothing has scrolled. */
export function resetLateralScroll(host: HTMLElement): void {
  host.querySelector('nav')?.removeAttribute('data-scrolled');
}

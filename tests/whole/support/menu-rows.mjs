// The rows of an open ki-menu, as the boards draw theirs (`.vv-mi`).
import { eventually } from './ui.mjs';

/** Marks the row that says `words`, the one a board draws with the pointer on it, for the measure to find. A menu that opens is seen a moment later. */
export const markRow = (browser, words) => eventually(() => browser.execute((words) => {
  const row = [...document.querySelectorAll('ki-menu[open] ki-menu-item')].find((item) => item.checkVisibility() && item.textContent.includes(words));
  row?.setAttribute('data-pointed', '');
  return row !== undefined;
}, words), Boolean, { message: `the row «${words}» of the open menu` });

/**
 * The row under the pointer against the one the board draws chosen. The driver's pointer sets no `:hover`, so the app's side
 * is read from the colours its row takes there, which Kimen holds in tokens; the board's row is read as it is painted.
 */
export const pointedRow = {
  app: { row: 'ki-menu-item[data-pointed] >>> [part~=item]' },
  drawn: { row: '.vv-mi[data-active]' },
  read: ({ row }) => {
    const style = getComputedStyle(row);
    if (row.classList.contains('vv-mi')) {
      const icon = getComputedStyle(row.querySelector('ki-icon') ?? row).color;
      return { 'the row under the pointer': style.backgroundColor, 'its words': style.color, 'its icon': icon, 'under its shortcut': 'rgba(0, 0, 0, 0)' };
    }
    const colour = (token) => {
      const probe = document.createElement('i');
      probe.style.color = style.getPropertyValue(token);
      document.body.append(probe);
      const said = getComputedStyle(probe).color;
      probe.remove();
      return said;
    };
    return {
      'the row under the pointer': colour('--ki-menu-item-hover-bg'), 'its words': colour('--ki-menu-item-hover-fg'),
      'its icon': colour('--ki-menu-meta-hover-fg'), 'under its shortcut': colour('--ki-menu-meta-hover-bg'),
    };
  },
};

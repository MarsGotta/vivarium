/** What takes the keyboard for itself while it is on screen: a menu, a list to choose from or a question. */
const OVERLAYS = 'ki-menu[open], ki-popover[open], ki-dialog[open], dialog[open], .slash-menu, [role="menu"], [role="listbox"]';

/** Whether one of them is open: Escape is then its own. */
export function overlayOpen(): boolean {
  return [...document.querySelectorAll(OVERLAYS)].some((element) => element.matches('[open]') || element.checkVisibility()) || opening();
}

/** A menu that was just opened says it in its property before it says it in the page. */
function opening(): boolean {
  return [...document.querySelectorAll<HTMLElement & { open?: boolean }>('ki-menu, ki-popover, ki-dialog')].some((element) => element.open === true);
}

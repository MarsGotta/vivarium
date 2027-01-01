/**
 * Whether Escape was pressed with the keyboard nowhere while `screen` is on view. WebKit leaves it there after a press with
 * the pointer, and a screen that listens inside itself does not hear it.
 */
export function escapedFromNowhere(event: Event, screen: HTMLElement): boolean {
  return event.target === document.body && screen.closest('[hidden]') === null;
}

/** Whether a question or a form stands over the window, waiting for her: nothing moves under it. */
export function questionOpen(): boolean {
  return document.querySelector('dialog[open], ki-dialog[open]') !== null;
}

/** What has the keyboard, inside a Kimen element too. */
export function focusedField(): Element | null {
  let field: Element | null = document.activeElement;
  while (field?.shadowRoot?.activeElement) field = field.shadowRoot.activeElement;
  return field;
}

/**
 * Leaves the one-line field she is typing in, for the fields that save when she leaves them: a shortcut that takes her elsewhere, or
 * closing the app, does not move the keyboard by itself. The text of a document is not one of them: it has its own saving.
 */
export function leaveField(): void {
  const field = focusedField();
  if (field instanceof HTMLInputElement || field instanceof HTMLTextAreaElement) field.blur();
}

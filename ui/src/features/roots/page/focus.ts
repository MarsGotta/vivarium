const TRIES = 40;

/** Puts the cursor at the end of the field inside a Kimen element, which draws it a little after the element itself. */
export function focusInside(host: () => HTMLElement | undefined, selector: 'input' | 'textarea', tries = TRIES): void {
  const field = host()?.shadowRoot?.querySelector<HTMLInputElement | HTMLTextAreaElement>(selector);
  if (field) {
    field.focus();
    field.setSelectionRange(field.value.length, field.value.length);
  } else if (tries > 0) {
    setTimeout(() => focusInside(host, selector, tries - 1), 16);
  }
}

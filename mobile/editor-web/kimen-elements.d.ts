// The desktop editor's media blocks draw Kimen web components (`ki-icon`, `ki-dialog`…), which the desktop's own build declares from
// `@kimen/elements`. The phone's page does not register those elements (a part holds no media), so only their names are declared,
// for the type checker, and nothing is added to the bundle.
export {};

declare global {
  interface HTMLElementTagNameMap {
    'ki-icon': HTMLElement;
    'ki-icon-button': HTMLElement;
    'ki-dialog': HTMLElement;
    'ki-button': HTMLElement;
  }
}

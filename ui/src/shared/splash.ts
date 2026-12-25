/** The picture of the start, drawn by index.html before the app exists: it leaves when the first screen is up. */
export function dropSplash(document: Document): void {
  document.getElementById('vv-splash')?.remove();
}

import { DestroyRef, DOCUMENT, inject, Injectable } from '@angular/core';

/**
 * The last press on a root of the map. A press draws the map again, and may load another one first: what is under the pointer
 * afterwards is not what the author pressed. The map keeps this, not its drawing, which a load takes away.
 */
@Injectable()
export class Press {
  /** What a double click on a root does. */
  opens: (root: string) => void = () => undefined;
  /** After a press the drawing changes under a pointer that has not moved: what is there now is not what the author points at. */
  settling = false;
  /** The root last pressed, while the next press may still be the second of a double click. */
  private root: string | null = null;

  constructor() {
    const page = inject(DOCUMENT);
    const click = (event: MouseEvent): void => { this.beforeClick(event); };
    const twice = (event: MouseEvent): void => { this.beforeDoubleClick(event); };
    page.addEventListener('click', click, true);
    page.addEventListener('dblclick', twice, true);
    inject(DestroyRef).onDestroy(() => {
      page.removeEventListener('click', click, true);
      page.removeEventListener('dblclick', twice, true);
    });
  }

  on(root: string): void {
    this.root = root;
    this.settling = true;
  }

  /** The second click of a double click belongs to the root of the first, whatever is under the pointer by then. */
  private beforeClick(event: MouseEvent): void {
    if (event.detail < 2) this.root = null;
    else if (this.root) event.stopPropagation();
  }

  private beforeDoubleClick(event: MouseEvent): void {
    const root = this.root;
    if (!root) return;
    this.root = null;
    event.preventDefault();
    event.stopPropagation();
    this.opens(root);
  }
}

import { Directive, ElementRef, effect, inject, input } from '@angular/core';
import { carriesCover } from '../../../rules/writing/cover';
import { CoverStore } from '../../../state/writing/cover.store';
import { EditorSessionStore } from '../../../state/writing/editor-session.store';

/**
 * The area above a part's text takes a picture dragged over it as the part's header image, the title included. A drop on the text
 * itself is the editor's (which says why a part takes no media), and a document or a note has no header. A published part lets
 * the drop go by, so that the window never opens the file.
 */
@Directive({ selector: '[vvCoverDrop]' })
export class CoverDrop {
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef).nativeElement;
  private readonly session = inject(EditorSessionStore);
  private readonly covers = inject(CoverStore);
  /** Off in focus mode, which shows no header. */
  readonly on = input(true, { alias: 'vvCoverDrop' });

  constructor() {
    this.host.addEventListener('dragover', (event) => {
      const over = this.ours(event);
      if (over) event.preventDefault();
      this.covers.over.set(over && this.covers.takes());
    });
    this.host.addEventListener('dragleave', (event) => {
      if (!this.host.contains(event.relatedTarget as Node | null)) this.covers.over.set(false);
    });
    this.host.addEventListener('drop', (event) => {
      this.covers.over.set(false);
      const file = event.dataTransfer?.files[0];
      if (!this.ours(event) || !file) return;
      event.preventDefault();
      void this.covers.take(file);
    });
    // The drop zone follows the part that is open: nothing to hold between parts.
    effect(() => {
      this.session.loaded();
      this.covers.over.set(false);
    });
  }

  private ours(event: DragEvent): boolean {
    const inText = event.target instanceof HTMLElement && event.target.closest('.prose-host') !== null;
    const files = event.dataTransfer?.types.includes('Files') === true;
    return files && !inText && this.on() && carriesCover(this.session.current()) && !this.session.reading();
  }
}

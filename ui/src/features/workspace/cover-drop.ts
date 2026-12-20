import { Directive, ElementRef, effect, inject } from '@angular/core';
import { WorkStore } from '../../state/work.store';
import { applyCover, carriesCover } from './cover-actions';

/**
 * The area above a part's text takes a picture dropped on it as the part's header image. A drop on the text itself is the editor's
 * (which says why a part takes no media), and a document or a note has no header: this is only for the parts, chapters and episodes of the work.
 */
@Directive({ selector: '[vvCoverDrop]' })
export class CoverDrop {
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef).nativeElement;
  private readonly store = inject(WorkStore);

  constructor() {
    const over = (event: DragEvent): boolean => this.takes(event) && event.dataTransfer?.types.includes('Files') === true;
    this.host.addEventListener('dragover', (event) => {
      if (!over(event)) return this.host.classList.remove('cover-over');
      event.preventDefault();
      this.host.classList.add('cover-over');
    });
    this.host.addEventListener('dragleave', (event) => {
      if (!this.host.contains(event.relatedTarget as Node | null)) this.host.classList.remove('cover-over');
    });
    this.host.addEventListener('drop', (event) => {
      this.host.classList.remove('cover-over');
      const file = event.dataTransfer?.files[0];
      if (!over(event) || !file) return;
      event.preventDefault();
      void applyCover(this.store, file);
    });
    // The drop zone follows the part that is open: nothing to hold between parts.
    effect(() => {
      this.store.loaded();
      this.host.classList.remove('cover-over');
    });
  }

  private takes(event: Event): boolean {
    const inText = event.target instanceof HTMLElement && event.target.closest('.prose-host') !== null;
    return !inText && carriesCover(this.store.current()) && !this.store.reading();
  }
}

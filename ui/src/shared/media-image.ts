import { ChangeDetectionStrategy, Component, booleanAttribute, computed, inject, input, linkedSignal } from '@angular/core';
import { mediaUrl } from '../engine/media';
import { WorkStore } from '../state/work.store';

/**
 * A picture of the author's space, shown by its link in a document: it fills its box, loads when it comes near the
 * screen, and shows what is inside it (an initial, an icon) when there is no picture to show or the file is missing.
 * A `bare` one takes no room of its own while it shows what is inside it, so that a place that had an icon keeps its
 * look until a picture comes (the host then carries `pictured`).
 */
@Component({
  selector: 'vv-media-image',
  changeDetection: ChangeDetectionStrategy.OnPush,
  host: { '[class.pictured]': 'shown()', '[class.bare]': 'bare()' },
  template: `@if (shown()) {
    <img [src]="address()" [alt]="alt()" loading="lazy" decoding="async" draggable="false" (error)="failed.set(true)" />
  } @else {
    <ng-content />
  }`,
  styles: `
    :host {
      display: block;
      overflow: hidden;
    }
    :host(.bare:not(.pictured)) {
      display: contents;
    }
    img {
      display: block;
      width: 100%;
      height: 100%;
      object-fit: cover;
    }
  `,
})
export class MediaImage {
  private readonly work = inject(WorkStore);
  /** The document that holds the link: a root's id. */
  readonly owner = input.required<string>();
  /** The link as the header writes it, relative to the document. */
  readonly path = input<string | null>(null);
  readonly alt = input('');
  /** The longest side the picture is needed at: the engine sends a small copy from its cache. None sends the file itself. */
  readonly thumb = input<number | null>(null);
  readonly bare = input(false, { transform: booleanAttribute });
  protected readonly address = computed(() => {
    const id = this.work.work()?.id;
    const path = this.path();
    return id && path ? mediaUrl(id, this.owner(), path, this.thumb() ?? undefined) : null;
  });
  protected readonly failed = linkedSignal<string | null, boolean>({ source: this.address, computation: () => false });
  protected readonly shown = computed(() => Boolean(this.address()) && !this.failed());
}

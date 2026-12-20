import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { es } from '../../copy/es';
import { fileNameOf, mediaUrl } from '../../engine/media';
import { WorkStore } from '../../state/work.store';
import { sayQuietly } from '../../editor/media-files';
import { carriesCover, chooseCover } from './cover-actions';

/**
 * The header image of a part, a chapter or an episode, above its text and its title: calm, as wide as the text column allows, in its own shape with a height that
 * never pushes the text far down. «Cambiar imagen», «Describir» and «Quitar» appear when the pointer or the keyboard is on it. It is no part
 * of the text: the part's prose stays prose only.
 */
@Component({
  selector: 'vv-part-cover',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    @if (shown(); as shown) {
      <figure class="vv-part-cover">
        <div class="frame">
          @if (src() && !broken()) {
            <img [src]="src()" [alt]="shown.alt ?? ''" draggable="false" (error)="failed.set(src())" />
          } @else {
            <div class="vv-media-missing"><span>{{ name() }}</span></div>
          }
          <div class="acts" role="group" [attr.aria-label]="copy.actions">
            <button type="button" (click)="change()">{{ copy.change }}</button>
            <button type="button" (click)="describing.set(true)">{{ copy.describe }}</button>
            <button type="button" (click)="remove()">{{ copy.remove }}</button>
          </div>
        </div>
        @if (describing() || shown.alt) {
          <figcaption>
            <input
              type="text"
              class="vv-media-caption"
              [value]="shown.alt ?? ''"
              [attr.aria-label]="copy.describeLabel"
              [placeholder]="copy.placeholder"
              autocomplete="off"
              spellcheck="false"
              (input)="typed()"
              (change)="describe($event)"
              (blur)="describing.set(false)"
              (keydown.escape)="describing.set(false)"
            />
          </figcaption>
        }
      </figure>
    }
  `,
  host: { class: 'vv-part-cover-host' },
})
export class PartCover {
  private readonly store = inject(WorkStore);
  protected readonly copy = es.cover;
  protected readonly cover = this.store.cover;
  /** The header image, only on a part, a chapter or an episode: a document or a note has none. */
  protected readonly shown = computed(() => (carriesCover(this.store.current()) ? this.cover() : null));
  protected readonly describing = signal(false);
  /** The address that did not load: the file is not there. */
  protected readonly failed = signal<string | null>(null);
  protected readonly src = computed(() => {
    const cover = this.cover();
    const part = this.store.current();
    return cover && part ? mediaUrl(this.store.work()?.id ?? null, part.id, cover.path) : null;
  });
  protected readonly broken = computed(() => this.failed() !== null && this.failed() === this.src());
  protected readonly name = computed(() => fileNameOf(this.cover()?.path ?? ''));

  protected change(): void {
    chooseCover(this.store);
  }

  protected remove(): void {
    void this.store.setCover(null).then((result) => {
      if (result === 'nothing') sayQuietly(es.media.coverNotSaved);
    });
  }

  /** The part the words in the field were typed for. */
  private typedFor: string | null = null;

  protected typed(): void {
    this.typedFor = this.store.current()?.id ?? null;
  }

  protected describe(event: Event): void {
    const field = event.currentTarget as HTMLInputElement;
    // Words typed for another part (the part changed while the field kept its focus) are not this part's description.
    const typedFor = this.typedFor;
    this.typedFor = null;
    if (typedFor !== null && typedFor !== (this.store.current()?.id ?? null)) {
      field.value = this.cover()?.alt ?? '';
      return;
    }
    void this.store.describeCover(field.value).then((done) => {
      if (!done) sayQuietly(es.media.coverNotSaved);
    });
  }
}

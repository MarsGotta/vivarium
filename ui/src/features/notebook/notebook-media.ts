import { ChangeDetectionStrategy, Component, ElementRef, effect, inject, input, output } from '@angular/core';
import { es, fill } from '../../copy/es';
import { type Kind, mediaPlayer, missingBox } from '../../editor/media-block';
import type { EntryMedia } from '../../engine/bindings';
import { fileNameOf, mediaUrl } from '../../engine/media';

/**
 * The pictures, sounds and films of an entry, under its text, drawn as they are in a document: the file with its description under it,
 * which is edited there, and a quiet «Quitar». They are shown as soon as they are added; the lines that write them in the file are made
 * when the entry is saved.
 */
@Component({
  selector: 'vv-notebook-media',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: '',
  host: { class: 'entry-media', '[attr.aria-label]': 'label' },
})
export class NotebookMedia {
  readonly workId = input.required<string | null>();
  readonly entryId = input.required<string>();
  readonly media = input.required<readonly EntryMedia[]>();
  /** The description of the file at this place of the list changed. */
  readonly described = output<{ index: number; text: string }>();
  /** The file at this place of the list was taken away. */
  readonly removed = output<number>();
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef);
  private shown = '';
  protected readonly label = es.media.entryLabel;

  constructor() {
    effect(() => {
      const work = this.workId();
      const owner = this.entryId();
      const items = this.media();
      const key = JSON.stringify([work, owner, items.map((item) => [item.fileKind, item.path])]);
      if (key === this.shown) return this.sync(items);
      this.shown = key;
      this.host.nativeElement.replaceChildren(...items.map((item, index) => this.figure(item, index, mediaUrl(work, owner, item.path))));
    });
  }

  /** The list is the same files: only the descriptions are looked at, and the one being typed in is left alone. */
  private sync(items: readonly EntryMedia[]): void {
    const inputs = this.host.nativeElement.querySelectorAll<HTMLInputElement>('.vv-media-caption');
    inputs.forEach((field, index) => {
      const text = items[index]?.text ?? '';
      if (field.value !== text && document.activeElement !== field) field.value = text;
    });
  }

  private figure(item: EntryMedia, index: number, src: string | null): HTMLElement {
    const kind: Kind = item.fileKind;
    const figure = document.createElement('figure');
    figure.className = 'vv-media';
    figure.dataset['kind'] = kind;
    const stage = document.createElement('div');
    stage.className = 'vv-media-stage';
    stage.append(src ? mediaPlayer(kind, src, item.path, () => this.media()[index]?.text ?? '') : missingBox(kind, item.path));
    const line = document.createElement('figcaption');
    line.className = 'entry-media-line';
    const caption = document.createElement('input');
    caption.type = 'text';
    caption.className = 'vv-media-caption';
    caption.value = item.text;
    caption.autocomplete = 'off';
    caption.spellcheck = false;
    caption.placeholder = kind === 'image' ? es.media.imageCaption : es.media.soundCaption;
    caption.setAttribute('aria-label', es.media.captionLabel);
    caption.addEventListener('input', () => this.described.emit({ index, text: caption.value }));
    const remove = document.createElement('button');
    remove.type = 'button';
    remove.className = 'vv-media-remove';
    remove.title = es.media.removeFromEntry;
    remove.setAttribute('aria-label', fill(es.media.removeLabel, { name: fileNameOf(item.path) }));
    const icon = document.createElement('ki-icon');
    icon.setAttribute('name', 'x');
    icon.setAttribute('aria-hidden', 'true');
    remove.append(icon);
    remove.addEventListener('click', () => this.removed.emit(index));
    line.append(caption);
    figure.append(stage, line, remove);
    return figure;
  }
}

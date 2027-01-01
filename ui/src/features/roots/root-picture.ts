import { ChangeDetectionStrategy, Component, ElementRef, computed, inject, input, signal, viewChild } from '@angular/core';
import { KiButton, KiDialog, KiDivider, KiIcon, KiInput, KiMenu, KiMenuItem } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { dragsFiles, filesOf } from '../../rules/roots/root-media';
import { MediaImage } from '../../shared/media-image';
import { RootStore } from '../../state/roots/root.store';
import { RootMediaStore } from '../../state/roots/root-media.store';

/**
 * The picture of a root, beside its title: a rounded picture the size of Notion's page icon, with its menu («Cambiar imagen»,
 * «Describir la imagen», «Quitar imagen», the cover) and a drop target. With no picture it is the initials the page always had,
 * and it takes a drop too.
 */
@Component({
  selector: 'vv-root-picture',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiDialog, KiDivider, KiIcon, KiInput, KiMenu, KiMenuItem, MediaImage],
  templateUrl: './root-picture.html',
  styleUrl: './root-picture.css',
})
export class RootPicture {
  private readonly roots = inject(RootStore);
  private readonly media = inject(RootMediaStore);
  readonly rootId = input.required<string>();
  readonly name = input.required<string>();
  readonly initials = input('');
  /** The icon the kind of root asks for, when it has no picture (a secret's key). */
  readonly icon = input<string | null>(null);
  protected readonly copy = es.rootMedia;
  private readonly pictureFile = viewChild.required<ElementRef<HTMLInputElement>>('pictureFile');
  private readonly galleryFile = viewChild.required<ElementRef<HTMLInputElement>>('galleryFile');
  private readonly coverFile = viewChild.required<ElementRef<HTMLInputElement>>('coverFile');
  protected readonly over = signal(false);
  protected readonly describing = signal(false);
  protected readonly words = signal('');
  protected readonly picture = computed(() => this.roots.view()?.summary.picture ?? null);
  protected readonly cover = computed(() => this.roots.view()?.media.cover ?? null);
  protected readonly alt = computed(() => this.roots.view()?.media.pictureAlt ?? fill(this.copy.pictureFor, { name: this.name() }));
  protected readonly label = computed(() => (this.picture() ? this.copy.changePicture : this.copy.addPicture));
  protected readonly describeTitle = computed(() => fill(this.copy.describeTitle, { name: this.name() }));

  protected hover(event: DragEvent): void {
    if (!dragsFiles(event.dataTransfer)) return;
    event.preventDefault();
    this.over.set(true);
  }

  protected drop(event: DragEvent): void {
    const [file] = filesOf(event.dataTransfer);
    this.over.set(false);
    if (!file) return;
    event.preventDefault();
    event.stopPropagation();
    void this.media.takeImage(file, 'picture');
  }

  protected picked(event: Event, as: 'picture' | 'cover'): void {
    const input = event.target as HTMLInputElement;
    const [file] = filesOf(input);
    input.value = '';
    if (file) void this.media.takeImage(file, as);
  }

  protected pickedMany(event: Event): void {
    const input = event.target as HTMLInputElement;
    const files = filesOf(input);
    input.value = '';
    if (files.length) void this.media.addToGallery(files);
  }

  protected chose(event: Event): void {
    const value = (event as CustomEvent<{ value: string }>).detail.value;
    if (value === 'picture') this.pictureFile().nativeElement.click();
    else if (value === 'gallery') this.galleryFile().nativeElement.click();
    else if (value === 'cover') this.coverFile().nativeElement.click();
    else if (value === 'remove') void this.media.editMedia({ kind: 'clearPicture' });
    else if (value === 'removeCover') void this.media.editMedia({ kind: 'clearCover' });
    else if (value === 'describe') {
      this.words.set(this.roots.view()?.media.pictureAlt ?? '');
      this.describing.set(true);
    }
  }

  protected removePicture(): void {
    void this.media.editMedia({ kind: 'clearPicture' });
  }

  protected typed(event: Event): void {
    const field = event.target;
    if (field instanceof HTMLElement && 'value' in field && typeof field.value === 'string') this.words.set(field.value);
  }

  protected async saveWords(): Promise<void> {
    if (await this.media.editMedia({ kind: 'setPictureAlt', alt: this.words() })) this.describing.set(false);
  }
}

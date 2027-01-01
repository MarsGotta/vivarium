import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { dragsFiles, filesOf } from '../../rules/roots/root-media';
import { MediaImage } from '../../shared/media-image';
import { RootStore } from '../../state/roots/root.store';
import { RootMediaStore } from '../../state/roots/root-media.store';

/** The cover of a root: a calm banner above its title, not full-bleed. It is set from the picture's menu («Añadir portada»). */
@Component({
  selector: 'vv-root-cover',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, MediaImage],
  templateUrl: './root-cover.html',
  styleUrl: './root-cover.css',
})
export class RootCover {
  private readonly roots = inject(RootStore);
  private readonly media = inject(RootMediaStore);
  protected readonly rootId = computed(() => this.roots.view()?.summary.id ?? '');
  private readonly name = computed(() => this.roots.view()?.summary.name ?? '');
  protected readonly copy = es.rootMedia;
  protected readonly over = signal(false);
  protected readonly cover = computed(() => this.roots.view()?.media.cover ?? null);
  protected readonly label = computed(() => fill(this.copy.cover, { name: this.name() }));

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
    void this.media.takeImage(file, 'cover');
  }

  protected picked(event: Event): void {
    const input = event.target as HTMLInputElement;
    const [file] = filesOf(input);
    input.value = '';
    if (file) void this.media.takeImage(file, 'cover');
  }

  protected remove(): void {
    void this.media.editMedia({ kind: 'clearCover' });
  }
}

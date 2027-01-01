import { openMediaViewer } from '../../editor/media-viewer';
import { mediaUrl } from '../../engine/media';
import { OpenWorkStore } from '../../state/tree/open-work.store';
import { NgTemplateOutlet } from '@angular/common';
import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { KiButton, KiIcon, KiIconButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { RootMediaItem } from '../../engine/bindings';
import { dragsFiles, fileName, filesOf, landing } from '../../rules/roots/root-media';
import { RootStore } from '../../state/roots/root.store';
import { RootMediaStore } from '../../state/roots/root-media.store';
import { RootGalleryBody } from './root-gallery-body';
import { QuestionDialog } from '../../shared/question-dialog';

/** The type that a gallery tile carries while it is dragged, so that a file from outside is told from one of the tiles. */
const TILE = 'application/x-vivarium-gallery';

/**
 * A root's gallery: tiles under its text (pictures as thumbnails, sounds as a play row with their caption, films as a poster
 * with a play mark). Files are added by drop or «Añadir», tiles are reordered by drag (or Alt and the arrows), a caption is
 * written under each, and one leaves with a confirmation that says its file stays in the folder.
 */
@Component({
  selector: 'vv-root-gallery',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiIconButton, NgTemplateOutlet, RootGalleryBody, QuestionDialog],
  templateUrl: './root-gallery.html',
  styleUrl: './root-gallery.css',
})
export class RootGallery {
  private readonly roots = inject(RootStore);
  private readonly media = inject(RootMediaStore);
  private readonly openWork = inject(OpenWorkStore);
  protected readonly rootId = computed(() => this.roots.view()?.summary.id ?? '');
  private readonly name = computed(() => this.roots.view()?.summary.name ?? '');
  protected readonly copy = es.rootMedia;
  protected readonly items = computed(() => this.roots.view()?.media.items ?? []);
  /** The section is there once the root has a first file: until then drops and the picture's menu add it. */
  protected readonly shown = computed(() => !this.roots.draft() && !this.roots.view()?.summary.malformed && this.items().length > 0);
  protected readonly label = computed(() => fill(this.copy.galleryLabel, { name: this.name() }));
  protected readonly over = signal(false);
  protected readonly from = signal<number | null>(null);
  protected readonly target = signal<{ at: number; after: boolean } | null>(null);
  protected readonly removing = signal<number | null>(null);
  /** The tile whose caption is being written: it is not dragged then, so that its words can be selected with the pointer. */
  protected readonly typingAt = signal<number | null>(null);
  private readonly words = new Map<number, string>();

  protected captionLabel(item: RootMediaItem): string {
    return fill(this.copy.caption, { file: fileName(item.file) });
  }

  protected removeTitle(item: RootMediaItem): string {
    return fill(this.copy.removeTitle, { file: item.caption || fileName(item.file) });
  }

  /** The pictures of the gallery go to the shared viewer, which opens on the one that was clicked. */
  protected view(at: number, event?: Event): void {
    const id = this.openWork.id();
    const shown = this.items().flatMap((item, index) => {
      const src = id && item.kind === 'image' ? mediaUrl(id, this.rootId(), item.file) : null;
      return src ? [{ index, src, name: item.caption || fileName(item.file) }] : [];
    });
    const start = Math.max(0, shown.findIndex((entry) => entry.index === at));
    openMediaViewer(shown, start, event?.currentTarget instanceof HTMLElement ? event.currentTarget : undefined);
  }

  protected hover(event: DragEvent): void {
    if (this.from() !== null || !dragsFiles(event.dataTransfer)) return;
    event.preventDefault();
    this.over.set(true);
  }

  protected leave(event: DragEvent): void {
    const next = event.relatedTarget;
    if (!(next instanceof Node) || !(event.currentTarget as HTMLElement).contains(next)) this.over.set(false);
  }

  /** Files dropped on the section go to the end of the gallery; a tile dropped on the section is handled by the tile. */
  protected drop(event: DragEvent): void {
    this.over.set(false);
    const files = filesOf(event.dataTransfer);
    if (!files.length || this.from() !== null) return;
    event.preventDefault();
    event.stopPropagation();
    void this.media.addToGallery(files);
  }

  protected picked(event: Event): void {
    const input = event.target as HTMLInputElement;
    const files = filesOf(input);
    input.value = '';
    if (files.length) void this.media.addToGallery(files);
  }

  protected start(event: DragEvent, at: number): void {
    event.dataTransfer?.setData(TILE, String(at));
    if (event.dataTransfer) event.dataTransfer.effectAllowed = 'move';
    this.from.set(at);
  }

  protected end(): void {
    this.from.set(null);
    this.target.set(null);
  }

  /** A tile dragged over another says, with a line, whether it would land before or after it. */
  protected overTile(event: DragEvent, at: number): void {
    if (this.from() === null) return;
    event.preventDefault();
    const box = (event.currentTarget as HTMLElement).getBoundingClientRect();
    this.target.set({ at, after: event.clientX > box.left + box.width / 2 });
  }

  protected dropOn(event: DragEvent, at: number): void {
    const from = this.from();
    const target = this.target();
    if (from === null || !target || this.media.mediaPending() > 0) return;
    event.preventDefault();
    event.stopPropagation();
    this.end();
    const to = landing(from, at, target.after);
    if (to !== from) void this.media.editMedia({ kind: 'moveMedia', from, to });
  }

  /** Alt and an arrow move the tile that has the focus one place, for whoever does not drag. */
  protected key(event: KeyboardEvent, at: number): void {
    if (this.media.mediaPending() > 0 || !event.altKey || !['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown'].includes(event.key)) return;
    event.preventDefault();
    const to = at + (event.key === 'ArrowLeft' || event.key === 'ArrowUp' ? -1 : 1);
    if (to >= 0 && to < this.items().length) void this.media.editMedia({ kind: 'moveMedia', from: at, to });
  }

  protected typing(event: Event, at: number): void {
    const field = event.target;
    if (field instanceof HTMLElement && 'value' in field && typeof field.value === 'string') this.words.set(at, field.value);
  }

  /** The caption is saved when the author leaves the field or presses Enter, and only when she changed it. */
  protected commit(at: number): void {
    const text = this.words.get(at);
    this.words.delete(at);
    const item = this.items()[at];
    if (text === undefined || !item || text.trim() === item.caption) return;
    void this.media.editMedia({ kind: 'captionMedia', row: at, caption: text });
  }

  protected usePicture(file: string): void {
    void this.media.editMedia({ kind: 'setPicture', file });
  }

  protected async confirmRemove(at: number): Promise<void> {
    this.removing.set(null);
    await this.media.editMedia({ kind: 'removeMedia', row: at });
  }

}

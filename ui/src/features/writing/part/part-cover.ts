import { ChangeDetectionStrategy, Component, DestroyRef, ElementRef, afterRenderEffect, computed, inject, signal, viewChild } from '@angular/core';
import { KiButton, KiIcon, KiIconButton, KiSpinner } from '@kimen/angular';
import { es } from '../../../copy/es';
import { choosePicture } from '../../../editor/media-files';
import { Engine } from '../../../engine/engine.service';
import { askedAnew, mediaUrl } from '../../../engine/media';
import { carriesCover } from '../../../rules/writing/cover';
import { type CoverFailure, CoverStore } from '../../../state/writing/cover.store';
import { EditorSessionStore } from '../../../state/writing/editor-session.store';
import { OpenWorkStore } from '../../../state/tree/open-work.store';
import { CoverDescription } from './cover-description';

/**
 * The header image of a part, a chapter or an episode, above its title: whole, never cropped, as Cabecera.dc.html and
 * EstadosCabecera.dc.html draw it. Without one, the way to add it shows over the title; its actions show over the image. It is
 * no part of the text: the part's prose stays prose only.
 */
@Component({
  selector: 'vv-part-cover',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiIconButton, KiSpinner, CoverDescription],
  templateUrl: './part-cover.html',
  host: { class: 'vv-part-cover-host', '(document:keydown.escape)': 'escape($event)' },
})
export class PartCover {
  private readonly session = inject(EditorSessionStore);
  private readonly openWork = inject(OpenWorkStore);
  protected readonly covers = inject(CoverStore);
  private readonly engine = inject(Engine);
  protected readonly copy = es.cover;
  protected readonly tooBig = es.media.tooBig;
  protected readonly holds = computed(() => carriesCover(this.session.current()));
  protected readonly cover = computed(() => (this.holds() ? this.session.cover() : null));
  protected readonly src = computed(() => {
    // Every reading of the part asks for its picture again: it may have been deleted outside since.
    this.session.loaded();
    const cover = this.cover();
    const part = this.session.current();
    return cover && part ? askedAnew(mediaUrl(this.openWork.id() ?? null, part.id, cover.path)) : null;
  });
  /** The image as the part names it now, when it did not load: the file is not there. Another write makes another object. */
  private readonly lost = signal<object | null>(null);
  protected readonly missing = computed(() => this.cover() !== null && (this.src() === null || this.lost() === this.cover()));
  protected readonly box = computed(() => this.covers.boxOpen() || (this.covers.over() && !this.cover()));
  private readonly chooser = viewChild('chooser', { read: ElementRef<HTMLElement> });
  private readonly describeButton = viewChild('describe', { read: ElementRef<HTMLElement> });

  constructor() {
    const paste = (event: ClipboardEvent): void => this.paste(event);
    // Before the text: while the box is open, a pasted picture is the header's.
    document.addEventListener('paste', paste, true);
    inject(DestroyRef).onDestroy(() => document.removeEventListener('paste', paste, true));
    afterRenderEffect(() => {
      const chooser = this.covers.boxOpen() ? this.chooser()?.nativeElement : undefined;
      chooser?.scrollIntoView({ block: 'nearest' });
      chooser?.focus({ preventScroll: true });
    });
  }

  protected broken(): void {
    this.lost.set(this.cover());
  }

  protected choose(): void {
    choosePicture((file) => void this.covers.take(file));
  }

  protected mend(failure: CoverFailure): void {
    if (failure.again) failure.again();
    else this.choose();
  }

  protected words(failure: CoverFailure): string {
    if (failure.kind === 'tooBig') return this.tooBig;
    return failure.kind === 'notImage' ? this.copy.notImage : this.copy.saveFailed;
  }

  protected reveal(): void {
    const workId = this.openWork.id();
    const branchId = this.session.current()?.id;
    if (workId && branchId) void this.engine.revealInFinder({ kind: 'partCover', workId, branchId }).catch(() => undefined);
  }

  protected escape(event: Event): void {
    if (!this.covers.boxOpen()) return;
    event.preventDefault();
    this.covers.boxOpen.set(false);
  }

  protected closeDescription(): void {
    this.covers.describing.set(false);
    this.describeButton()?.nativeElement.focus();
  }

  private paste(event: ClipboardEvent): void {
    const file = this.covers.boxOpen() ? event.clipboardData?.files[0] : undefined;
    if (!file) return;
    event.preventDefault();
    event.stopPropagation();
    void this.covers.take(file);
  }
}
